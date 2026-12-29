use rune::{TextEdit, Tx, Waker};
use std::{
    path::PathBuf,
    sync::{atomic::Ordering, mpsc},
};
use uueyeomega_core::{Activity, Theme, model::*, storage};
use uueyeomega_wiz::{Client, Discovery};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Discover,
    Refresh,
    Write,
    Storage,
}
pub enum Event {
    ThemeError(String),
    Discovered(Result<Discovery>),
    Read(u64, Vec<(String, Result<Pilot>)>),
    Wrote(String, Result<WriteOutcome>),
    Library(Result<Library>),
    Saved(Result<String>),
    Loaded(Result<(Library, String)>),
}
/// Room identity is independent of its editable display label.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RoomKey {
    All,
    Id(u64),
    Legacy(String),
}
impl RoomKey {
    pub fn for_light(light: &Light, library: &Library) -> Self {
        light
            .room_id
            .map(Self::Id)
            .unwrap_or_else(|| Self::Legacy(library.metadata(light).room))
    }
    pub fn key(&self) -> String {
        match self {
            Self::All => "all-lights".into(),
            Self::Id(id) => format!("room-id-{id}"),
            Self::Legacy(name) => format!("room-legacy-{name}"),
        }
    }
}
pub struct State {
    pub client: Client,
    pub activity: Activity,
    pub lights: Vec<Light>,
    pub library: Library,
    pub selected: Option<String>,
    pub room: RoomKey,
    pub operation: Option<Operation>,
    pub settings: bool,
    pub file_dialog_pending: bool,
    pub message: String,
    pub error: String,
    pub theme: Theme,
    pub theme_picker: rune_kit::SelectState,
    pub name: TextEdit,
    pub room_name: TextEdit,
    pub network: TextEdit,
    pub values: [f32; 8],
    pub tx: mpsc::Sender<Event>,
    pub rx: mpsc::Receiver<Event>,
    pub wake: Option<Waker>,
    pub next_poll: f64,
    pub palette: serde_json::Value,
    pub config: PathBuf,
    pub icon: rune::Pixels,
    pub grid: rune::Pixels,
    pub preview: bool,
    pub sandbox: bool,
    pub trace: Option<mpsc::Sender<serde_json::Value>>,
    pub detail_focused: bool,
    pub tray_available: bool,
    pub closed_to_tray: bool,
    pub theme_io: std::sync::Arc<std::sync::Mutex<()>>,
    pub theme_version: std::sync::Arc<std::sync::atomic::AtomicU64>,
    pub scene: rune_kit::NumberFieldState,
    pub scene_dirty: bool,
    pub effects_open: bool,
    pub color_inputs: rune_kit::ColorInputState,
    pub pending: Option<Command>,
}
impl Default for State {
    fn default() -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            icon: {
                let (w, h, bytes) = rune::image::png_rgba_bytes(include_bytes!(
                    "../../../assets/icons/appicon-small.png"
                ))
                .expect("icon PNG");
                rune::Pixels::from_rgba(w, h, bytes)
            },
            grid: {
                let mut rgba = vec![0; 32 * 32 * 4];
                for y in 0..32 {
                    for x in 0..32 {
                        if x == 0 || y == 0 {
                            let i = (y * 32 + x) * 4;
                            rgba[i..i + 4].copy_from_slice(&[196, 121, 255, 8]);
                        }
                    }
                }
                rune::Pixels::from_rgba(32, 32, rgba)
            },
            pending: None,
            preview: false,
            sandbox: false,
            trace: None,
            detail_focused: false,
            tray_available: false,
            closed_to_tray: false,
            theme_io: Default::default(),
            theme_version: Default::default(),
            scene: rune_kit::NumberFieldState::new(Some(1.)),
            scene_dirty: false,
            effects_open: false,
            color_inputs: rune_kit::ColorInputState::new(rune_kit::Hsv::from_srgb8([
                255, 220, 160,
            ])),
            client: Client::default(),
            activity: Activity::default(),
            lights: vec![],
            library: Library::default(),
            selected: None,
            room: RoomKey::All,
            operation: None,
            settings: false,
            file_dialog_pending: false,
            message: String::new(),
            error: String::new(),
            theme: Theme::PastelDark,
            theme_picker: Default::default(),
            name: TextEdit::new(""),
            room_name: TextEdit::new(""),
            network: TextEdit::new(""),
            values: [100., 2700., 255., 220., 160., 1., 100., 0.],
            tx,
            rx,
            wake: None,
            next_poll: 10.,
            palette: serde_json::from_str(include_str!("../../../assets/themes/palettes.json"))
                .expect("embedded themes"),
            config: dirs::config_dir()
                .unwrap_or_else(std::env::temp_dir)
                .join("UuEyeOmega-rust"),
        }
    }
}
impl State {
    pub fn busy(&self) -> bool {
        matches!(
            self.operation,
            Some(Operation::Discover | Operation::Write | Operation::Storage)
        )
    }
    pub fn launch(
        &mut self,
        operation: Operation,
        job: impl FnOnce(Client) -> Event + Send + 'static,
    ) {
        if self.operation.is_some() {
            return;
        }
        self.operation = Some(operation);
        self.error.clear();
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        let client = self.client.clone();
        std::thread::spawn(move || {
            let event = job(client);
            let _ = tx.send(event);
            if let Some(w) = wake {
                w()
            }
        });
    }
    pub fn load(&mut self) {
        if self.preview && !self.sandbox {
            return;
        }
        let dir = self.config.clone();
        self.launch(Operation::Storage, move |_| {
            Event::Loaded((|| {
                let l = storage::load(&dir.join("library.json"))?;
                let theme =
                    std::fs::read_to_string(dir.join("theme.txt")).unwrap_or("pastel-dark".into());
                Ok((l, theme))
            })())
        });
    }
    pub fn trace(&self, event: &str) {
        if let Some(trace) = &self.trace {
            let _=trace.send(serde_json::json!({"file_dialog_pending":self.file_dialog_pending,"event":event,"focused":self.activity.focused,"visible":self.activity.visible,"network_allowed":self.client.active.load(Ordering::Acquire),"tray_available":self.tray_available,"theme":self.theme.id(),"selection":self.selected}));
        }
    }
    fn update_gate(&mut self) {
        self.activity.invalidate();
        self.client.set_active(
            self.activity.network_allowed() && !self.preview && !self.file_dialog_pending,
        );
        if !self.activity.network_allowed() || self.file_dialog_pending {
            self.pending = None;
            self.activity.editing = false;
        }
    }
    /// Reopen a hidden app if its last visible entry point disappears.
    pub fn tray_host_changed(&mut self, shown: bool) -> bool {
        let reopen = self.tray_available && !shown && self.closed_to_tray;
        self.tray_available = shown;
        self.trace(if shown {
            "tray-host-shown"
        } else {
            "tray-host-missing"
        });
        reopen
    }
    pub fn file_dialog_pending(&mut self, pending: bool) {
        self.file_dialog_pending = pending;
        self.update_gate();
    }
    pub fn foreground(&mut self, focused: bool) {
        self.activity.focused = focused;
        self.update_gate();
        self.trace(if focused { "focus" } else { "blur" });
    }
    pub fn visibility(&mut self, visible: bool) {
        if visible {
            self.closed_to_tray = false;
        }
        self.activity.visible = visible;
        self.update_gate();
        self.trace(if visible { "visible" } else { "hidden" });
    }
    pub fn current(&self) -> Option<&Light> {
        self.selected
            .as_ref()
            .and_then(|id| self.lights.iter().find(|l| l.id().as_ref() == Ok(id)))
    }
    pub fn choose(&mut self, id: String) {
        self.scene_dirty = false;
        self.detail_focused = false;
        self.activity.editing = false;
        self.pending = None;
        self.selected = Some(id);
        self.activity.invalidate();
        self.sync_draft();
    }
    pub fn sync_draft(&mut self) {
        self.sync_controls();
        self.sync_metadata_draft();
    }
    pub fn sync_controls(&mut self) {
        if let Some(l) = self.current() {
            let p = &l.pilot;
            self.values = [
                p.dimming.unwrap_or(100) as f32,
                p.temp.unwrap_or(2700) as f32,
                p.r.unwrap_or(255) as f32,
                p.g.unwrap_or(220) as f32,
                p.b.unwrap_or(160) as f32,
                p.scene_id.unwrap_or(1).max(1) as f32,
                p.speed.unwrap_or(100) as f32,
                0.,
            ];
            self.color_inputs.sync(rune_kit::Hsv::from_srgb8([
                self.values[2] as u8,
                self.values[3] as u8,
                self.values[4] as u8,
            ]));
            if !self.scene_dirty {
                self.scene = rune_kit::NumberFieldState::new(Some(self.values[5] as f64));
            }
        }
    }
    pub fn sync_metadata_draft(&mut self) {
        if let Some(l) = self.current() {
            let m = self.library.metadata(l);
            self.name = TextEdit::new(m.name);
            self.room_name = TextEdit::new(m.room);
        }
    }
    pub fn room_matches(&self, light: &Light) -> bool {
        self.room == RoomKey::All || self.room == RoomKey::for_light(light, &self.library)
    }
    pub fn room_label(&self) -> String {
        match &self.room {
            RoomKey::All => "All lights".into(),
            RoomKey::Legacy(name) => name.clone(),
            RoomKey::Id(id) => self
                .lights
                .iter()
                .find(|l| l.room_id == Some(*id))
                .map(|l| self.library.metadata(l).room)
                .unwrap_or_else(|| format!("Room {id}")),
        }
    }
    pub fn reconcile_room(&mut self) {
        if !self.lights.iter().any(|l| self.room_matches(l)) {
            self.room = RoomKey::All;
        }
    }
    fn simulate(&mut self, cmd: Command) {
        if let Err(e) = cmd.params() {
            self.error = e;
            return;
        }
        let Some(id) = self.selected.clone() else {
            return;
        };
        if let Some(l) = self.lights.iter_mut().find(|l| l.id().as_ref() == Ok(&id)) {
            let p = &mut l.pilot;
            if let Some(v) = cmd.power {
                p.state = Some(v)
            }
            if let Some(v) = cmd.brightness {
                p.dimming = Some(v)
            }
            if let Some(v) = cmd.speed {
                p.speed = Some(v)
            }
            match cmd.color {
                Some(ColorMode::Temperature(v)) => p.temp = Some(v),
                Some(ColorMode::Scene(v)) => p.scene_id = Some(v),
                Some(ColorMode::Rgb([r, g, b])) => {
                    p.r = Some(r);
                    p.g = Some(g);
                    p.b = Some(b)
                }
                None => {}
            }
        }
        self.sync_controls();

        self.trace("simulated-write");
    }
    pub fn discover(&mut self) {
        if self.preview {
            return;
        }
        if !self.activity.network_allowed() || self.file_dialog_pending {
            return;
        }
        let network = self.network.text.to_owned();
        self.activity.invalidate();
        self.launch(Operation::Discover, move |c| {
            Event::Discovered(c.discover(Some(&network)))
        });
    }
    pub fn refresh(&mut self) {
        if self.preview {
            return;
        }
        if !self.activity.poll_allowed() || self.operation.is_some() {
            return;
        }
        let ticket = self.activity.ticket();
        let lights = self.lights.clone();
        if lights.is_empty() {
            return;
        }
        let diagnostics = self.trace.clone();
        let focused = self.activity.focused;
        let visible = self.activity.visible;
        self.trace("refresh-start");
        let epoch = self.client.epoch.load(Ordering::Acquire);
        self.launch(Operation::Refresh, move |c| {
            let mut result = vec![];
            for l in lights {
                if c.permitted().is_err()||c.epoch.load(Ordering::Acquire)!=epoch {break;}
                if let Ok(id) = l.id() {
                    let sample=c.refresh_observed(l.ip);
                    if let Some(log)=&diagnostics {let _=log.send(serde_json::json!({"event":"refresh-read","ticket":ticket,"focused_at_start":focused,"visible_at_start":visible,"network_allowed":c.active.load(Ordering::Acquire),"sample":sample.json()}));}
                    if sample.cancelled {break;}result.push((id, sample.result))
                }
            }
            Event::Read(ticket, result)
        });
    }
    pub fn write(&mut self, cmd: Command) {
        if let Some(light) = self.current()
            && let Err(e) = light.capabilities.validate(&cmd)
        {
            self.error = e;
            return;
        }
        if self.preview {
            self.simulate(cmd);
            return;
        }
        if !self.activity.network_allowed() || self.file_dialog_pending {
            return;
        }
        if self.operation == Some(Operation::Refresh) {
            self.activity.invalidate();
            self.pending = Some(cmd);
            return;
        }
        if self.operation.is_some() {
            return;
        }
        let Some(l) = self.current().cloned() else {
            return;
        };
        let Ok(id) = l.id() else { return };
        self.activity.invalidate();
        self.activity.writing = true;
        self.launch(Operation::Write, move |c| {
            Event::Wrote(id, c.control(l.ip, &cmd))
        });
    }
    pub fn slider(&mut self, index: usize, value: f32, done: bool) {
        self.activity.invalidate();
        self.activity.editing = !done;
        self.values[index] = value.round();
        if !done {
            return;
        }
        let mut cmd = Command::default();
        match index {
            0 => cmd.brightness = Some(self.values[0] as u8),
            1 => cmd.color = Some(ColorMode::Temperature(self.values[1] as u16)),
            2..=4 => {
                cmd.color = Some(ColorMode::Rgb([
                    self.values[2] as u8,
                    self.values[3] as u8,
                    self.values[4] as u8,
                ]))
            }
            5 => cmd.color = Some(ColorMode::Scene(self.values[5] as u16)),
            6 => cmd.speed = Some(self.values[6] as u16),
            _ => return,
        }
        self.write(cmd);
    }
    pub fn save_metadata(&mut self) {
        if self.preview && !self.sandbox {
            return;
        }
        let Some(id) = self.selected.clone() else {
            return;
        };
        let Some(light) = self.current() else { return };
        let room = if self.room_name.text.trim().is_empty() {
            "Unassigned"
        } else {
            self.room_name.text.trim()
        };
        let mut incoming = match self.library.rename_room(light, &self.lights, room) {
            Ok(l) => l,
            Err(e) => {
                self.error = e;
                return;
            }
        };
        incoming.lights.insert(
            id,
            Metadata {
                name: if self.name.text.trim().is_empty() {
                    "WiZ light".into()
                } else {
                    self.name.text.trim().into()
                },
                room: room.into(),
            },
        );
        self.persist_import(incoming);
    }
    pub fn persist_import(&mut self, incoming: Library) {
        let base = self.library.clone();
        let path = self.config.join("library.json");
        self.launch(Operation::Storage, move |_| {
            Event::Library((|| {
                let next = base.merged(&incoming)?;
                storage::save(&path, &next)?;
                Ok(next)
            })())
        });
    }
    pub fn import(&mut self, path: PathBuf) {
        if self.preview && !self.sandbox {
            return;
        }
        let base = self.library.clone();
        let dest = self.config.join("library.json");
        self.launch(Operation::Storage, move |_| {
            Event::Library((|| {
                use std::io::Read;
                let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
                let mut data = vec![];
                f.take((uueyeomega_core::MAX_IMPORT_BYTES + 1) as u64)
                    .read_to_end(&mut data)
                    .map_err(|e| e.to_string())?;
                let incoming = Library::parse(&data)?;
                let next = base.merged(&incoming)?;
                storage::save(&dest, &next)?;
                Ok(next)
            })())
        });
    }
    pub fn export(&mut self, path: PathBuf) {
        if self.preview && !self.sandbox {
            return;
        }
        let library = self.library.clone();
        self.launch(Operation::Storage, move |_| {
            Event::Saved((|| {
                storage::atomic_write(&path, &library.export()?)?;
                Ok("Metadata exported".into())
            })())
        });
    }
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
        self.trace("theme-changed");
        if self.preview && !self.sandbox {
            return;
        }
        let path = self.config.join("theme.txt");
        let tx = self.tx.clone();
        let wake = self.wake.clone();
        let version = self.theme_version.fetch_add(1, Ordering::AcqRel) + 1;
        let latest = self.theme_version.clone();
        let io = self.theme_io.clone();
        std::thread::spawn(move || {
            let _guard = io.lock().unwrap_or_else(|e| e.into_inner());
            if latest.load(Ordering::Acquire) != version {
                return;
            }
            if let Err(e) = storage::atomic_write(&path, theme.id().as_bytes()) {
                let _ = tx.send(Event::ThemeError(e));
                if let Some(w) = wake {
                    w()
                }
            }
        });
    }
    pub fn receive(&mut self) -> bool {
        let mut changed = false;
        while let Ok(event) = self.rx.try_recv() {
            changed = true;
            if let Event::ThemeError(e) = event {
                self.error = e;
                continue;
            }
            self.operation = None;
            self.activity.writing = false;
            match event {
                Event::Discovered(result) => match result {
                    Ok(d) => {
                        let count = d.lights.len();
                        for l in &mut self.lights {
                            l.online = false
                        }
                        for mut l in d.lights {
                            if let Ok(id) = l.id() {
                                if let Some(old) =
                                    self.lights.iter_mut().find(|x| x.id().as_ref() == Ok(&id))
                                {
                                    l.room_id = l.room_id.or(old.room_id);
                                    *old = l
                                } else {
                                    self.lights.push(l)
                                }
                            }
                        }
                        self.lights.sort_by_key(|l| u32::from(l.ip));
                        self.room = RoomKey::All;
                        if self.current().is_none() {
                            self.selected = self.lights.first().and_then(|l| l.id().ok())
                        }
                        self.sync_draft();
                        self.message = if count == 0 && !d.warnings.is_empty() {
                            "Discovery incomplete".into()
                        } else {
                            String::new()
                        };
                        self.error = discovery_error_message(&d.warnings.join("; "));
                    }
                    Err(e) => self.error = discovery_error_message(&e),
                },
                Event::Read(ticket, result) => {
                    self.trace(if self.activity.accepts_read(ticket) {
                        "refresh-accepted"
                    } else {
                        "refresh-discarded"
                    });
                    if self.activity.accepts_read(ticket) {
                        let mut failures = Vec::new();
                        for (id, result) in result {
                            if let Some(l) =
                                self.lights.iter_mut().find(|l| l.id().as_ref() == Ok(&id))
                            {
                                match result {
                                    Ok(p) => {
                                        l.pilot = p;
                                        l.online = true
                                    }
                                    Err(e) => {
                                        l.online = false;
                                        failures.push(format!("{}: {e}", l.ip));
                                    }
                                }
                            }
                        }
                        if !failures.is_empty() {
                            self.error = format!(
                                "Refresh could not reach {} light(s). {}",
                                failures.len(),
                                failures.into_iter().take(3).collect::<Vec<_>>().join("; ")
                            );
                        }
                        self.sync_controls();
                    }
                }
                Event::Wrote(id, result) => match result {
                    Ok(WriteOutcome::Verified(p)) => {
                        if let Some(l) = self.lights.iter_mut().find(|l| l.id().as_ref() == Ok(&id))
                        {
                            l.pilot = p;
                            l.online = true
                        }
                        self.message.clear();
                        if self.selected.as_ref() == Some(&id) {
                            self.sync_controls()
                        }
                    }
                    Ok(WriteOutcome::Acknowledged { verification_error }) => {
                        self.error =
                            format!("Acknowledged, but read-back failed: {verification_error}")
                    }
                    Err(e) => self.error = e,
                },
                Event::Library(result) => match result {
                    Ok(l) => {
                        let follow = self.room != RoomKey::All
                            && self.current().is_some_and(|light| self.room_matches(light));
                        self.library = l;
                        if follow && let Some(light) = self.current() {
                            self.room = RoomKey::for_light(light, &self.library);
                        }
                        self.sync_metadata_draft();
                        self.reconcile_room();
                        self.message = "Details saved".into();
                        self.trace("metadata-saved");
                    }
                    Err(e) => self.error = e,
                },
                Event::Saved(result) => match result {
                    Ok(m) => {
                        self.message = m;
                        self.trace("metadata-exported");
                    }
                    Err(e) => self.error = e,
                },
                Event::ThemeError(_) => unreachable!(),
                Event::Loaded(result) => match result {
                    Ok((l, t)) => {
                        self.library = l;
                        self.sync_metadata_draft();
                        self.reconcile_room();
                        if self.theme_version.load(Ordering::Acquire) == 0 {
                            self.theme = Theme::ALL
                                .into_iter()
                                .find(|v| v.id() == t.trim())
                                .unwrap_or(Theme::PastelDark);
                        }
                    }
                    Err(e) => self.error = e,
                },
            }
        }
        if self.operation.is_none()
            && let Some(cmd) = self.pending.take()
        {
            self.write(cmd);
            changed = true
        }
        changed
    }
}
fn discovery_error_message(error: &str) -> String {
    #[cfg(target_os = "macos")]
    if error.contains("os error 65")
        || error.contains("os error 13")
        || error.to_ascii_lowercase().contains("permission denied")
    {
        return format!(
            "Local network access failed. Check Wi-Fi and System Settings → Privacy & Security → Local Network for UuEyeOmega, then retry. {error}"
        );
    }
    error.into()
}
pub fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    if s.activity.visible != tx.window_visible() {
        s.visibility(tx.window_visible());
    }
    s.activity.settings_open = s.settings;
    // A focused editor pauses reads until focus leaves; slider live drags also pause them.
    let editing = s.activity.editing || s.detail_focused;
    let drag = s.activity.editing;
    s.activity.editing = editing;
    let mut changed = s.receive();
    s.activity.editing = drag;
    if now >= s.next_poll {
        if !editing {
            s.refresh()
        }
        s.next_poll = now + 10.;
        changed = true
    }
    if s.activity.network_allowed() && !s.file_dialog_pending {
        tx.wake_at(s.next_poll.max(now + 0.01));
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let mut s = State::default();
        crate::demo(&mut s);
        s.preview = false;
        s.foreground(true);
        s
    }
    #[test]
    fn tray_host_loss_restores_only_a_hidden_app_and_disables_close_to_tray() {
        let mut s = state();
        assert!(!s.tray_available);
        assert!(!s.tray_host_changed(false));
        assert!(!s.tray_host_changed(true));
        assert!(s.tray_available);
        assert!(!s.tray_host_changed(false)); // Already visible: no focus stealing.
        s.tray_host_changed(true);
        s.visibility(false);
        s.foreground(false);
        assert!(!s.tray_host_changed(false)); // Occluded/minimized retains a desktop entry.
        s.tray_host_changed(true);
        s.closed_to_tray = true;
        assert!(s.tray_host_changed(false));
        assert!(!s.tray_available);
        assert!(!s.client.active.load(Ordering::Acquire));
        assert!(!s.tray_host_changed(false)); // Duplicate notification cannot reopen again.
    }
    #[test]
    fn focus_does_not_reenable_a_hidden_window() {
        let mut s = state();
        s.visibility(false);
        s.foreground(true);
        assert!(!s.activity.network_allowed());
        assert!(!s.client.active.load(Ordering::Acquire));
        s.visibility(true);
        assert!(s.client.active.load(Ordering::Acquire));
    }
    #[test]
    fn a_poll_does_not_discard_unsaved_metadata() {
        let mut s = state();
        s.name = TextEdit::new("Unsaved name");
        s.room_name = TextEdit::new("Unsaved room");
        let ticket = s.activity.ticket();
        let id = s.selected.clone().unwrap();
        let mut p = s.lights[0].pilot.clone();
        p.dimming = Some(51);
        s.tx.send(Event::Read(ticket, vec![(id, Ok(p))])).unwrap();
        s.receive();
        assert_eq!(s.values[0], 51.);
        assert_eq!(s.name.text, "Unsaved name");
        assert_eq!(s.room_name.text, "Unsaved room");
    }
    #[test]
    fn verified_changes_are_quiet_but_verification_failures_stay_visible() {
        let mut s = state();
        let id = s.selected.clone().unwrap();
        s.tx.send(Event::Wrote(
            id.clone(),
            Ok(WriteOutcome::Verified(s.lights[0].pilot.clone())),
        ))
        .unwrap();
        s.receive();
        assert!(s.message.is_empty());
        s.tx.send(Event::Wrote(
            id,
            Ok(WriteOutcome::Acknowledged {
                verification_error: "timed out".into(),
            }),
        ))
        .unwrap();
        s.receive();
        assert!(s.error.contains("timed out"));
    }
    #[test]
    fn a_verified_write_preserves_metadata_drafts() {
        let mut s = state();
        s.name = TextEdit::new("Draft");
        let id = s.selected.clone().unwrap();
        s.tx.send(Event::Wrote(
            id,
            Ok(WriteOutcome::Verified(s.lights[0].pilot.clone())),
        ))
        .unwrap();
        s.receive();
        assert_eq!(s.name.text, "Draft");
    }
    #[test]
    fn loading_library_restores_metadata_fields() {
        let mut s = state();
        let mut l = Library::default();
        l.lights.insert(
            s.selected.clone().unwrap(),
            Metadata {
                name: "Desk".into(),
                room: "Office".into(),
            },
        );
        s.tx.send(Event::Loaded(Ok((l, "classic".into())))).unwrap();
        s.receive();
        assert_eq!(s.name.text, "Desk");
        assert_eq!(s.room_name.text, "Office");
    }
    #[test]
    fn same_named_rooms_keep_distinct_identity_and_all_is_not_a_label() {
        let mut s = state();
        s.library.rooms.insert("1".into(), "Office".into());
        s.library.rooms.insert("2".into(), "Office".into());
        s.room = RoomKey::Id(1);
        assert!(s.room_matches(&s.lights[0]));
        assert!(!s.room_matches(&s.lights[1]));
        s.library.rooms.insert("1".into(), "All lights".into());
        assert_eq!(s.room_label(), "All lights");
        assert!(!s.room_matches(&s.lights[1]));
    }
    #[test]
    fn discovery_lookup_failure_keeps_identity_but_confirmed_move_updates_it() {
        let mut s = state();
        s.library.rooms.insert("1".into(), "Office".into());
        let mut found = s.lights[0].clone();
        found.room_id = None;
        s.tx.send(Event::Discovered(Ok(Discovery {
            lights: vec![found.clone()],
            warnings: vec!["room lookup timed out".into()],
        })))
        .unwrap();
        s.receive();
        assert_eq!(s.lights[0].room_id, Some(1));
        assert_eq!(s.library.metadata(&s.lights[0]).room, "Office");
        found.room_id = Some(99);
        s.tx.send(Event::Discovered(Ok(Discovery {
            lights: vec![found],
            warnings: vec![],
        })))
        .unwrap();
        s.receive();
        assert_eq!(s.lights[0].room_id, Some(99));
    }
    #[test]
    fn saving_metadata_does_not_change_the_all_lights_filter() {
        let mut s = state();
        s.tx.send(Event::Library(Ok(Library::default()))).unwrap();
        s.receive();
        assert_eq!(s.room, RoomKey::All);
    }
    #[test]
    fn renaming_a_selected_room_follows_its_new_label() {
        let mut s = state();
        s.room = RoomKey::Id(1);
        let mut l = Library::default();
        l.lights.insert(
            s.selected.clone().unwrap(),
            Metadata {
                name: "Desk".into(),
                room: "Office".into(),
            },
        );
        s.tx.send(Event::Library(Ok(l))).unwrap();
        s.receive();
        assert_eq!(s.room, RoomKey::Id(1));
        assert_eq!(s.room_label(), "Office");
    }
    #[test]
    fn uncommitted_scene_survives_device_reads() {
        let mut s = state();
        s.scene = rune_kit::NumberFieldState::new(Some(42.));
        s.scene_dirty = true;
        s.sync_controls();
        assert_eq!(s.scene.value(), Some(42.));
        s.choose(s.lights[1].id().unwrap());
        assert_eq!(s.scene.value(), Some(1.));
    }
    #[test]
    fn preview_writes_are_simulated_with_transport_disabled() {
        let mut s = State::default();
        crate::demo(&mut s);
        s.lights[0].pilot.state = Some(false);
        s.write(Command {
            brightness: Some(21),
            ..Default::default()
        });
        assert_eq!(s.lights[0].pilot.dimming, Some(21));
        assert_eq!(s.lights[0].pilot.state, Some(false));
        assert!(!s.client.active.load(Ordering::Acquire));
    }
    #[test]
    fn read_failure_from_a_previous_focus_interval_cannot_mark_offline() {
        let mut s = state();
        let ticket = s.activity.ticket();
        let id = s.selected.clone().unwrap();
        s.foreground(false);
        s.foreground(true);
        s.tx.send(Event::Read(
            ticket,
            vec![(id, Err("response timed out".into()))],
        ))
        .unwrap();
        s.receive();
        assert!(s.lights[0].online);
        assert!(s.error.is_empty());
    }
    #[test]
    fn failed_refresh_reports_why_a_light_is_unreachable() {
        let mut s = state();
        let id = s.selected.clone().unwrap();
        let ticket = s.activity.ticket();
        s.tx.send(Event::Read(
            ticket,
            vec![(id, Err("response timed out".into()))],
        ))
        .unwrap();
        s.receive();
        assert!(!s.lights[0].online);
        assert!(s.error.contains("response timed out"));
    }
    #[test]
    fn a_late_read_does_not_replace_slider_drafts() {
        let mut s = state();
        let ticket = s.activity.ticket();
        let id = s.selected.clone().unwrap();
        s.slider(0, 20., false);
        s.tx.send(Event::Read(
            ticket,
            vec![(
                id,
                Ok(Pilot {
                    mac: "000000000000".into(),
                    dimming: Some(90),
                    ..Default::default()
                }),
            )],
        ))
        .unwrap();
        s.receive();
        assert_eq!(s.values[0], 20.);
    }
    #[test]
    fn native_file_dialog_blocks_transport_even_if_parent_regains_focus() {
        let mut s = State::default();
        s.visibility(true);
        s.foreground(true);
        assert!(s.client.active.load(Ordering::Acquire));
        s.file_dialog_pending(true);
        s.foreground(true);
        assert!(!s.client.active.load(Ordering::Acquire));
        s.file_dialog_pending(false);
        assert!(s.client.active.load(Ordering::Acquire));
        s.foreground(false);
        s.file_dialog_pending(true);
        s.file_dialog_pending(false);
        assert!(!s.client.active.load(Ordering::Acquire));
    }
    #[test]
    fn changing_selection_cancels_queued_write() {
        let mut s = state();
        s.operation = Some(Operation::Refresh);
        s.write(Command {
            power: Some(true),
            ..Default::default()
        });
        assert!(s.pending.is_some());
        s.choose(s.lights[1].id().unwrap());
        assert!(s.pending.is_none());
    }
    #[test]
    fn deactivation_cancels_queued_write() {
        let mut s = state();
        s.operation = Some(Operation::Refresh);
        s.write(Command {
            power: Some(true),
            ..Default::default()
        });
        s.foreground(false);
        assert!(s.pending.is_none());
        assert!(!s.client.active.load(Ordering::Acquire));
    }
    #[test]
    fn startup_preferences_do_not_replace_a_new_theme_choice() {
        let mut s = state();
        s.theme = Theme::NeonRetro;
        s.theme_version.store(1, Ordering::Release);
        s.tx.send(Event::Loaded(Ok((Library::default(), "classic".into()))))
            .unwrap();
        s.receive();
        assert_eq!(s.theme, Theme::NeonRetro);
    }
    #[test]
    fn theme_errors_do_not_clear_a_running_command() {
        let mut s = state();
        s.operation = Some(Operation::Write);
        s.tx.send(Event::ThemeError("disk full".into())).unwrap();
        s.receive();
        assert_eq!(s.operation, Some(Operation::Write));
    }
}
