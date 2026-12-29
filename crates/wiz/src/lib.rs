mod refresh;
mod transport;
pub use refresh::RefreshSample;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    net::{Ipv4Addr, SocketAddrV4, UdpSocket},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
pub use transport::ReadSample;
use uueyeomega_core::{UDP_TIMEOUT, WIZ_PORT, model::*, write_policy};
#[derive(Clone)]
pub struct Client {
    pub active: Arc<AtomicBool>,
    pub epoch: Arc<AtomicU64>,
    pub port: u16,
    pub timeout: Duration,
}
impl Default for Client {
    fn default() -> Self {
        Self {
            active: Arc::new(AtomicBool::new(false)),
            epoch: Default::default(),
            port: WIZ_PORT,
            timeout: UDP_TIMEOUT,
        }
    }
}
impl Client {
    pub fn permitted(&self) -> Result<()> {
        if self.active.load(Ordering::Acquire) {
            Ok(())
        } else {
            Err("Network paused while window is inactive".into())
        }
    }
    pub fn control(&self, ip: Ipv4Addr, cmd: &Command) -> Result<WriteOutcome> {
        let mut p = cmd.params()?;
        let current = if cmd.power.is_none() {
            self.pilot(ip)?.state
        } else {
            None
        };
        let policy = write_policy(cmd.power, current).map_err(str::to_owned)?;
        p["state"] = json!(policy.state);
        self.request(ip, policy.method, p)?;
        Ok(match self.pilot(ip) {
            Ok(p) => WriteOutcome::Verified(p),
            Err(verification_error) => WriteOutcome::Acknowledged { verification_error },
        })
    }
    pub fn discover(&self, network: Option<&str>) -> Result<Discovery> {
        self.permitted()?;
        let networks = if let Some(cidr) = network.filter(|s| !s.trim().is_empty()) {
            vec![Subnet::parse(cidr)?]
        } else {
            local_subnets()?
        };
        let mut output = Discovery::default();
        match self.broadcast() {
            Ok(lights) => output.lights = lights,
            Err(e) => output.warnings.push(e),
        }
        let jobs: Vec<_> = networks.iter().flat_map(Subnet::hosts).collect();
        let index = AtomicUsize::new(0);
        let found = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..64.min(jobs.len()) {
                let jobs = &jobs;
                let index = &index;
                let found = &found;
                scope.spawn(move || {
                    while self.permitted().is_ok() {
                        let i = index.fetch_add(1, Ordering::Relaxed);
                        let Some(&ip) = jobs.get(i) else { break };
                        if let Ok(pilot) = self.pilot(ip)
                            && uueyeomega_core::canonical_mac(&pilot.mac).is_ok()
                        {
                            found.lock().unwrap().push(Light {
                                ip,
                                pilot,
                                room_id: None,
                                capabilities: Default::default(),
                                online: true,
                            })
                        }
                    }
                });
            }
        });
        self.permitted()?;
        output
            .lights
            .extend(found.into_inner().map_err(|e| e.to_string())?);
        let mut unique = BTreeMap::new();
        for l in output.lights {
            if let Ok(id) = l.id() {
                unique.insert(id, l);
            }
        }
        output.lights = unique.into_values().collect();
        output.lights.sort_by_key(|l| u32::from(l.ip));
        for l in &mut output.lights {
            self.permitted()?;
            match self.request(l.ip, "getSystemConfig", json!({})) {
                Ok(v) => {
                    l.room_id = v["roomId"].as_u64();
                    let model = self
                        .request(l.ip, "getModelConfig", json!({}))
                        .unwrap_or(Value::Null);
                    l.capabilities = uueyeomega_core::capabilities::Capabilities::detect(
                        v["moduleName"].as_str().unwrap_or(""),
                        &model,
                        &l.pilot,
                    );
                }
                Err(e) => output.warnings.push(format!("{} room lookup: {e}", l.ip)),
            }
        }
        if networks.is_empty() {
            output.warnings.push(
                "No private IPv4 subnet /22 or narrower detected; enter a subnet override".into(),
            )
        }
        Ok(output)
    }
    fn broadcast(&self) -> Result<Vec<Light>> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(|e| e.to_string())?;
        socket.set_broadcast(true).map_err(|e| e.to_string())?;
        self.permitted()?;
        socket
            .send_to(
                br#"{"method":"getPilot","params":{}}"#,
                (Ipv4Addr::BROADCAST, self.port),
            )
            .map_err(|e| e.to_string())?;
        let end = Instant::now() + self.timeout;
        let mut lights = Vec::new();
        let mut buf = [0; 65535];
        while Instant::now() < end {
            self.permitted()?;
            socket
                .set_read_timeout(Some(
                    end.saturating_duration_since(Instant::now())
                        .max(Duration::from_millis(1)),
                ))
                .map_err(|e| e.to_string())?;
            match socket.recv_from(&mut buf) {
                Ok((n, addr)) => {
                    if let std::net::IpAddr::V4(ip) = addr.ip()
                        && let Ok(v) = serde_json::from_slice::<Value>(&buf[..n])
                        && v["method"] == "getPilot"
                        && let Ok(v) = result(v)
                        && let Ok(pilot) = serde_json::from_value::<Pilot>(v)
                    {
                        lights.push(Light {
                            ip,
                            pilot,
                            room_id: None,
                            capabilities: Default::default(),
                            online: true,
                        })
                    }
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                    ) =>
                {
                    break;
                }
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(lights)
    }
}
fn result(reply: Value) -> Result<Value> {
    if let Some(e) = reply.get("error") {
        return Err(format!("WiZ error: {e}"));
    }
    let value = reply
        .get("result")
        .filter(|v| v.is_object())
        .ok_or("invalid WiZ result")?;
    if value["success"] == false {
        return Err("light rejected command".into());
    }
    Ok(value.clone())
}
#[derive(Default, Debug)]
pub struct Discovery {
    pub lights: Vec<Light>,
    pub warnings: Vec<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Subnet {
    base: u32,
    prefix: u8,
}
impl Subnet {
    pub fn parse(cidr: &str) -> Result<Self> {
        let (ip, bits) = cidr.trim().split_once('/').ok_or("expected IPv4 CIDR")?;
        let ip = ip.parse::<Ipv4Addr>().map_err(|e| e.to_string())?;
        let prefix = bits.parse::<u8>().map_err(|e| e.to_string())?;
        if !(22..=32).contains(&prefix) {
            return Err("IPv4 subnet must be /22 or narrower".into());
        }
        let mask = u32::MAX << (32 - prefix);
        Ok(Self {
            base: u32::from(ip) & mask,
            prefix,
        })
    }
    pub fn hosts(&self) -> Vec<Ipv4Addr> {
        let size = 1u32 << (32 - self.prefix);
        let range = if self.prefix < 31 {
            1..size - 1
        } else {
            0..size
        };
        range.map(|v| Ipv4Addr::from(self.base + v)).collect()
    }
}
pub fn local_subnets() -> Result<Vec<Subnet>> {
    let mut subnets = Vec::new();
    for iface in if_addrs::get_if_addrs().map_err(|e| e.to_string())? {
        if !iface.is_oper_up() || iface.is_p2p() {
            continue;
        }
        if let if_addrs::IfAddr::V4(v) = iface.addr {
            if !v.ip.is_private() || v.ip.is_loopback() {
                continue;
            }
            let prefix = u32::from(v.netmask).leading_ones();
            if prefix >= 22 {
                let subnet = Subnet::parse(&format!("{}/{}", v.ip, prefix))?;
                if !subnets.contains(&subnet) {
                    subnets.push(subnet)
                }
            }
        }
    }
    Ok(subnets)
}
#[cfg(test)]
mod tests;
