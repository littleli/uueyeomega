//! Opt-in local diagnostics and offline native integration fixture.
//! Diagnostics do not alter activity policy; the fixture never enables bulb transport.
//! A separate bundle sets UUEYEOMEGA_NATIVE_TEST_DIR to isolate all persistence.
use crate::state::State;
use std::{io::Write, path::PathBuf, sync::mpsc};
pub fn configure(s: &mut State) {
    if let Some(path) = std::env::var_os("UUEYEOMEGA_DIAGNOSTICS")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        attach_log(s, path);
    }
    let Some(path) = std::env::var_os("UUEYEOMEGA_NATIVE_TEST_DIR").map(PathBuf::from) else {
        return;
    };
    if !path.is_absolute() {
        return;
    }
    s.config = path.clone();
    s.sandbox = true;
    let (tx, rx) = mpsc::channel::<serde_json::Value>();
    s.trace = Some(tx);
    std::thread::spawn(move || {
        let _ = std::fs::create_dir_all(&path);
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path.join("native-events.jsonl"))
        {
            while let Ok(event) = rx.recv() {
                let line = format!("{event}\n");
                let _ = file.write_all(line.as_bytes());
                let _ = file.flush();
            }
        }
    });
    crate::demo(s);
    s.trace("started");
}

fn attach_log(s: &mut State, path: PathBuf) {
    let (tx, rx) = mpsc::channel::<serde_json::Value>();
    s.trace = Some(tx);
    std::thread::spawn(move || {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            while let Ok(mut event) = rx.recv() {
                event["unix_ms"] = serde_json::json!(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis()
                );
                let line = format!("{event}\n");
                let _ = file.write_all(line.as_bytes());
                let _ = file.flush();
            }
        }
    });
}
