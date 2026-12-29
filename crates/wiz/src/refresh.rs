//! Bounded refresh-only recovery. Never retries a command or safe-power read.
use super::*;
const BACKOFF: Duration = Duration::from_millis(150);
#[derive(Debug)]
pub struct RefreshSample {
    pub ip: Ipv4Addr,
    pub attempts: Vec<ReadSample>,
    pub elapsed_ms: f64,
    pub cancelled: bool,
    pub result: Result<Pilot>,
}
impl RefreshSample {
    pub fn json(&self) -> Value {
        json!({"ip":self.ip,"method":"getPilot","ok":self.result.is_ok(),"error":self.result.as_ref().err(),"elapsed_ms":self.elapsed_ms,"cancelled":self.cancelled,"attempts":self.attempts.iter().map(ReadSample::json).collect::<Vec<_>>()})
    }
}
impl ReadSample {
    pub fn retryable_timeout(&self) -> bool {
        matches!(self.stage, "receive" | "deadline")
            && matches!(self.io_kind.as_deref(), Some("WouldBlock" | "TimedOut"))
    }
}
impl Client {
    pub fn refresh_observed(&self, ip: Ipv4Addr) -> RefreshSample {
        let start = Instant::now();
        let epoch = self.epoch.load(Ordering::Acquire);
        let first = self.observed_pilot_in_epoch(ip, epoch);
        let retry = first.retryable_timeout();
        let mut result = first.result.clone();
        let mut attempts = vec![first];
        let current =
            || self.active.load(Ordering::Acquire) && self.epoch.load(Ordering::Acquire) == epoch;
        if retry && current() {
            let due = Instant::now() + BACKOFF;
            while current() && Instant::now() < due {
                std::thread::sleep(
                    due.saturating_duration_since(Instant::now())
                        .min(Duration::from_millis(10)),
                );
            }
            if current() {
                let second = self.observed_pilot_in_epoch(ip, epoch);
                result = second.result.clone();
                attempts.push(second);
            }
        }
        let cancelled = !current();
        if cancelled {
            result = Err("Refresh cancelled after window activity changed".into());
        }
        RefreshSample {
            ip,
            attempts,
            elapsed_ms: start.elapsed().as_secs_f64() * 1000.,
            cancelled,
            result,
        }
    }
    pub fn set_active(&self, active: bool) {
        self.epoch.fetch_add(1, Ordering::AcqRel);
        self.active.store(active, Ordering::Release);
    }
}
