use super::*;
#[test]
fn bounds_and_31_32() {
    assert!(Subnet::parse("192.168.0.0/21").is_err());
    assert_eq!(Subnet::parse("192.168.0.0/24").unwrap().hosts().len(), 254);
    assert_eq!(Subnet::parse("10.0.0.2/31").unwrap().hosts().len(), 2);
    assert_eq!(
        Subnet::parse("10.0.0.2/32").unwrap().hosts(),
        vec![Ipv4Addr::new(10, 0, 0, 2)]
    );
}
#[test]
fn inactive_never_sends() {
    let c = Client::default();
    assert!(c.pilot(Ipv4Addr::LOCALHOST).is_err());
}
fn responder(
    count: usize,
    f: impl Fn(usize, Value) -> Value + Send + 'static,
) -> (Client, std::thread::JoinHandle<()>) {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let port = socket.local_addr().unwrap().port();
    let worker = std::thread::spawn(move || {
        let mut buf = [0; 4096];
        for i in 0..count {
            let (n, addr) = socket.recv_from(&mut buf).unwrap();
            let v = serde_json::from_slice(&buf[..n]).unwrap();
            let reply = f(i, v);
            socket
                .send_to(&serde_json::to_vec(&reply).unwrap(), addr)
                .unwrap();
        }
    });
    (
        Client {
            epoch: Default::default(),
            active: Arc::new(AtomicBool::new(true)),
            port,
            timeout: Duration::from_millis(100),
        },
        worker,
    )
}
#[test]
fn setting_preserves_off_power_and_reads_back() {
    let (c, worker) = responder(3, |i, v| {
        let method = v["method"].as_str().unwrap();
        if i == 1 {
            assert_eq!(method, "setState");
            assert_eq!(v["params"]["state"], false);
            json!({"method":method,"result":{"success":true}})
        } else {
            assert_eq!(method, "getPilot");
            json!({"method":method,"result":{"mac":"aabbccddeeff","state":false,"dimming":42}})
        }
    });
    assert!(matches!(
        c.control(
            Ipv4Addr::LOCALHOST,
            &Command {
                brightness: Some(42),
                ..Default::default()
            }
        )
        .unwrap(),
        WriteOutcome::Verified(Pilot {
            state: Some(false),
            ..
        })
    ));
    worker.join().unwrap();
}
#[test]
fn missing_power_refuses_write() {
    let (c, worker) = responder(
        1,
        |_, _| json!({"method":"getPilot","result":{"mac":"aabbccddeeff"}}),
    );
    assert!(
        c.control(
            Ipv4Addr::LOCALHOST,
            &Command {
                brightness: Some(42),
                ..Default::default()
            }
        )
        .is_err()
    );
    worker.join().unwrap();
}
#[test]
fn ack_is_not_lost_when_verification_fails() {
    let (c, worker) = responder(
        1,
        |_, v| json!({"method":v["method"],"result":{"success":true}}),
    );
    assert!(matches!(
        c.control(
            Ipv4Addr::LOCALHOST,
            &Command {
                power: Some(true),
                ..Default::default()
            }
        )
        .unwrap(),
        WriteOutcome::Acknowledged { .. }
    ));
    worker.join().unwrap();
}
#[test]
fn rejected_write_is_an_error() {
    let (c, worker) = responder(
        1,
        |_, v| json!({"method":v["method"],"result":{"success":false}}),
    );
    assert!(
        c.control(
            Ipv4Addr::LOCALHOST,
            &Command {
                power: Some(true),
                ..Default::default()
            }
        )
        .is_err()
    );
    worker.join().unwrap();
}
#[test]
fn malformed_and_wrong_method_packets_are_ignored() {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let worker = std::thread::spawn(move || {
        let mut buf = [0; 4096];
        let (_, addr) = socket.recv_from(&mut buf).unwrap();
        for packet in [
            b"not json".as_slice(),
            br#"{"method":"other","result":{}}"#.as_slice(),
            br#"{"method":"getPilot","result":{"mac":"aabbccddeeff","state":true}}"#.as_slice(),
        ] {
            socket.send_to(packet, addr).unwrap();
        }
    });
    let c = Client {
        epoch: Default::default(),
        active: Arc::new(AtomicBool::new(true)),
        port,
        timeout: Duration::from_secs(1),
    };
    assert_eq!(c.pilot(Ipv4Addr::LOCALHOST).unwrap().state, Some(true));
    worker.join().unwrap();
}
#[test]
fn timed_out_read_exposes_os_failure_and_phase() {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let c = Client {
        epoch: Default::default(),
        active: Arc::new(AtomicBool::new(true)),
        port: socket.local_addr().unwrap().port(),
        timeout: Duration::from_millis(30),
    };
    let sample = c.observed_pilot(Ipv4Addr::LOCALHOST);
    assert!(sample.result.is_err());
    assert!(sample.local_port.is_some());
    assert!(matches!(sample.stage, "receive" | "deadline"));
    assert!(matches!(
        sample.io_kind.as_deref(),
        Some("WouldBlock" | "TimedOut")
    ));
}
#[test]
fn activity_cancellation_is_distinct_from_device_failure() {
    let c = Client::default();
    let sample = c.observed_pilot(Ipv4Addr::LOCALHOST);
    assert_eq!(sample.stage, "activity-gate");
    assert!(sample.local_port.is_none());
    assert!(sample.os_error.is_none());
}
#[test]
fn refresh_recovers_one_dropped_reply() {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let port = socket.local_addr().unwrap().port();
    let worker = std::thread::spawn(move || {
        let mut buf = [0; 4096];
        let (_, first) = socket.recv_from(&mut buf).unwrap();
        let (n, second) = socket.recv_from(&mut buf).unwrap();
        let request: Value = serde_json::from_slice(&buf[..n]).unwrap();
        assert_eq!(request["method"], "getPilot");
        assert_ne!(first.port(), second.port());
        socket
            .send_to(
                br#"{"method":"getPilot","result":{"mac":"aabbccddeeff","state":false}}"#,
                second,
            )
            .unwrap();
    });
    let c = Client {
        epoch: Default::default(),
        active: Arc::new(AtomicBool::new(true)),
        port,
        timeout: Duration::from_millis(30),
    };
    let sample = c.refresh_observed(Ipv4Addr::LOCALHOST);
    assert!(!sample.cancelled);
    assert_eq!(sample.attempts.len(), 2);
    assert!(sample.attempts[0].retryable_timeout());
    assert_eq!(sample.result.unwrap().state, Some(false));
    worker.join().unwrap();
}
#[test]
fn refresh_stops_after_two_timeouts() {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let c = Client {
        epoch: Default::default(),
        active: Arc::new(AtomicBool::new(true)),
        port: socket.local_addr().unwrap().port(),
        timeout: Duration::from_millis(20),
    };
    let sample = c.refresh_observed(Ipv4Addr::LOCALHOST);
    assert_eq!(sample.attempts.len(), 2);
    assert!(sample.result.is_err());
    assert!(!sample.cancelled);
    assert!(sample.elapsed_ms < 1000.);
}
#[test]
fn refresh_does_not_retry_device_rejection_or_invalid_pilot() {
    for reply in [
        json!({"method":"getPilot","result":{"success":false}}),
        json!({"method":"getPilot","result":{"mac":"aabbccddeeff","dimming":-1}}),
    ] {
        let (c, worker) = responder(1, move |_, _| reply.clone());
        let sample = c.refresh_observed(Ipv4Addr::LOCALHOST);
        assert_eq!(sample.attempts.len(), 1);
        assert!(sample.result.is_err());
        worker.join().unwrap();
    }
}
#[test]
fn reactivation_cannot_revive_a_cancelled_refresh() {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = socket.local_addr().unwrap().port();
    let (tx, rx) = std::sync::mpsc::channel();
    let server = std::thread::spawn(move || {
        let mut b = [0; 4096];
        socket.recv_from(&mut b).unwrap();
        tx.send(()).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_millis(250)))
            .unwrap();
        assert!(socket.recv_from(&mut b).is_err());
    });
    let c = Client {
        epoch: Default::default(),
        active: Arc::new(AtomicBool::new(true)),
        port,
        timeout: Duration::from_millis(30),
    };
    let read = c.clone();
    let task = std::thread::spawn(move || read.refresh_observed(Ipv4Addr::LOCALHOST));
    rx.recv_timeout(Duration::from_secs(2)).unwrap();
    c.set_active(false);
    c.set_active(true);
    let sample = task.join().unwrap();
    assert!(sample.cancelled);
    assert_eq!(sample.attempts.len(), 1);
    server.join().unwrap();
}
#[test]
fn write_timeout_never_resends_set_pilot() {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let c = Client {
        epoch: Default::default(),
        active: Arc::new(AtomicBool::new(true)),
        port: socket.local_addr().unwrap().port(),
        timeout: Duration::from_millis(25),
    };
    assert!(
        c.control(
            Ipv4Addr::LOCALHOST,
            &Command {
                power: Some(true),
                ..Default::default()
            }
        )
        .is_err()
    );
    socket.set_nonblocking(true).unwrap();
    let mut b = [0; 4096];
    let (n, _) = socket.recv_from(&mut b).unwrap();
    let v: Value = serde_json::from_slice(&b[..n]).unwrap();
    assert_eq!(v["method"], "setPilot");
    assert!(socket.recv_from(&mut b).is_err());
}
#[test]
fn stale_activity_epoch_does_not_send_a_packet() {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket.set_nonblocking(true).unwrap();
    let c = Client {
        epoch: Default::default(),
        active: Arc::new(AtomicBool::new(true)),
        port: socket.local_addr().unwrap().port(),
        timeout: Duration::from_millis(20),
    };
    let old = c.epoch.load(Ordering::Acquire);
    c.set_active(false);
    c.set_active(true);
    let sample = c.observed_pilot_in_epoch(Ipv4Addr::LOCALHOST, old);
    assert!(sample.result.is_err());
    assert!(sample.local_port.is_none());
    let mut b = [0; 512];
    assert!(socket.recv_from(&mut b).is_err());
}
