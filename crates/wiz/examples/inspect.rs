//! Read-only capability inspection.
fn main() {
    let c = uueyeomega_wiz::Client::default();
    c.set_active(true);
    for ip in std::env::args().skip(1) {
        let addr = ip.parse().expect("IPv4");
        let mut out = serde_json::json!({"ip":ip});
        for method in ["getSystemConfig", "getModelConfig", "getPilot"] {
            out[method] = match c.request(addr, method, serde_json::json!({})) {
                Ok(v) => v,
                Err(e) => serde_json::json!({"error":e}),
            };
        }
        println!("{out}");
    }
}
