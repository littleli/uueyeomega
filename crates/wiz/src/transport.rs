use super::*;
#[derive(Debug, Clone)]
pub struct ReadSample {
    pub ip: Ipv4Addr,
    pub elapsed_ms: f64,
    pub stage: &'static str,
    pub local_port: Option<u16>,
    pub os_error: Option<i32>,
    pub io_kind: Option<String>,
    pub result: Result<Pilot>,
}
impl ReadSample {
    pub fn json(&self) -> Value {
        json!({"ip":self.ip,"method":"getPilot","elapsed_ms":self.elapsed_ms,"stage":self.stage,"local_port":self.local_port,"os_error":self.os_error,"io_kind":self.io_kind,"ok":self.result.is_ok(),"error":self.result.as_ref().err()})
    }
}
#[derive(Default)]
struct Metrics {
    stage: &'static str,
    local_port: Option<u16>,
    os_error: Option<i32>,
    io_kind: Option<String>,
}
impl Metrics {
    fn io(&mut self, phase: &'static str, e: std::io::Error) -> String {
        self.stage = phase;
        self.os_error = e.raw_os_error();
        self.io_kind = Some(format!("{:?}", e.kind()));
        format!("{phase}: {e}")
    }
}
impl Client {
    pub fn request(&self, ip: Ipv4Addr, method: &str, params: Value) -> Result<Value> {
        self.exchange(ip, method, params, &mut Metrics::default(), None)
    }
    pub fn pilot(&self, ip: Ipv4Addr) -> Result<Pilot> {
        self.observed_pilot(ip).result
    }
    pub fn observed_pilot(&self, ip: Ipv4Addr) -> ReadSample {
        self.observed_pilot_in_epoch(ip, self.epoch.load(Ordering::Acquire))
    }
    pub(crate) fn observed_pilot_in_epoch(&self, ip: Ipv4Addr, epoch: u64) -> ReadSample {
        let start = Instant::now();
        let mut metrics = Metrics::default();
        let result = self
            .exchange(ip, "getPilot", json!({}), &mut metrics, Some(epoch))
            .and_then(|v| {
                metrics.stage = "decode-pilot";
                serde_json::from_value(v).map_err(|e| e.to_string())
            });
        if result.is_ok() {
            metrics.stage = "complete"
        }
        ReadSample {
            ip,
            elapsed_ms: start.elapsed().as_secs_f64() * 1000.,
            stage: metrics.stage,
            local_port: metrics.local_port,
            os_error: metrics.os_error,
            io_kind: metrics.io_kind,
            result,
        }
    }
    fn exchange(
        &self,
        ip: Ipv4Addr,
        method: &str,
        params: Value,
        m: &mut Metrics,
        epoch: Option<u64>,
    ) -> Result<Value> {
        m.stage = "activity-gate";
        self.permitted()?;
        if epoch.is_some_and(|e| self.epoch.load(Ordering::Acquire) != e) {
            return Err("Read cancelled after window activity changed".into());
        }
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(|e| m.io("bind", e))?;
        m.local_port = socket.local_addr().ok().map(|a| a.port());
        socket
            .connect(SocketAddrV4::new(ip, self.port))
            .map_err(|e| m.io("connect", e))?;
        socket
            .set_write_timeout(Some(self.timeout))
            .map_err(|e| m.io("write-timeout", e))?;
        let packet = serde_json::to_vec(&json!({"method":method,"params":params}))
            .map_err(|e| e.to_string())?;
        m.stage = "activity-gate";
        self.permitted()?;
        if epoch.is_some_and(|e| self.epoch.load(Ordering::Acquire) != e) {
            return Err("Read cancelled after window activity changed".into());
        }
        socket.send(&packet).map_err(|e| m.io("send", e))?;
        let end = Instant::now() + self.timeout;
        let mut buf = [0; 65535];
        loop {
            let remaining = end.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                m.stage = "deadline";
                m.io_kind = Some("TimedOut".into());
                return Err("WiZ response timed out".into());
            }
            socket
                .set_read_timeout(Some(remaining))
                .map_err(|e| m.io("read-timeout", e))?;
            let n = socket.recv(&mut buf).map_err(|e| m.io("receive", e))?;
            let Ok(reply) = serde_json::from_slice::<Value>(&buf[..n]) else {
                continue;
            };
            if reply["method"] != method {
                continue;
            }
            m.stage = "device-result";
            return result(reply);
        }
    }
}
