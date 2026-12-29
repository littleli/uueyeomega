//! Read-only, ten-second-cadence stability runner; never issues setPilot/setState.
use serde_json::json;
use std::{
    io::Write,
    net::Ipv4Addr,
    sync::atomic::Ordering,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
fn main() {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let refresh = args.iter().any(|a| a == "--refresh");
    args.retain(|a| a != "--refresh");
    assert!(args.len() >= 3, "usage: soak OUTPUT CYCLES IP...");
    let mut file = std::fs::File::create(&args[0]).expect("output");
    let cycles: usize = args[1].parse().expect("cycles");
    let ips: Vec<Ipv4Addr> = args[2..].iter().map(|s| s.parse().expect("IPv4")).collect();
    let client = uueyeomega_wiz::Client::default();
    client.active.store(true, Ordering::Release);
    let start = Instant::now();
    let mut ok = 0;
    let mut failed = 0;
    for cycle in 0..cycles {
        let due = start + Duration::from_secs(cycle as u64 * 10);
        if due > Instant::now() {
            std::thread::sleep(due - Instant::now())
        }
        for &ip in &ips {
            let at = Instant::now();
            let (details, result) = if refresh {
                let sample = client.refresh_observed(ip);
                (sample.json(), sample.result)
            } else {
                let sample = client.observed_pilot(ip);
                (sample.json(), sample.result)
            };
            let elapsed = at.elapsed().as_secs_f64() * 1000.;
            let success = result.is_ok();
            if success {
                ok += 1
            } else {
                failed += 1
            }
            let record = json!({"cycle":cycle,"ip":ip,"unix_ms":SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis(),"elapsed_ms":elapsed,"ok":success,"error":result.err(),"read_method":"getPilot","policy":if refresh{"bounded-refresh"}else{"single-attempt"},"sample":details});
            writeln!(file, "{record}").unwrap();
        }
        file.flush().unwrap();
        println!(
            "cycle {}/{}: {ok} successful, {failed} failed",
            cycle + 1,
            cycles
        );
    }
    println!("finished after {:.1}s", start.elapsed().as_secs_f64());
}
