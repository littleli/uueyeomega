//! Read-only diagnostic. Explicit invocation enables LAN requests for this scan.
use std::sync::atomic::Ordering;
fn main() {
    let c = uueyeomega_wiz::Client::default();
    c.active.store(true, Ordering::Release);
    let network = std::env::args().nth(1);
    match c.discover(network.as_deref()) {
        Ok(result) => {
            for l in result.lights {
                println!(
                    "{}  {}  room {:?}  RGB={} temperature={} range={}–{}K module={}",
                    l.ip,
                    l.pilot.mac,
                    l.room_id,
                    l.capabilities.rgb,
                    l.capabilities.temperature,
                    l.capabilities.kelvin_min,
                    l.capabilities.kelvin_max,
                    l.capabilities.module
                )
            }
            for w in result.warnings {
                eprintln!("Warning: {w}")
            }
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}
