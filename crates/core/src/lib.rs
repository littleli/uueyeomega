//! UI-independent models, scheduling policies and transactional metadata storage.
use std::time::Duration;

pub const POLL_INTERVAL: Duration = Duration::from_secs(10);
pub const UDP_TIMEOUT: Duration = Duration::from_millis(700);
pub const WIZ_PORT: u16 = 38899;
pub const MAX_IMPORT_BYTES: usize = 1024 * 1024;
pub const MAX_LIGHTS: usize = 4096;
pub const MAX_LABEL_BYTES: usize = 120;

#[derive(Debug, Default)]
pub struct Activity {
    pub focused: bool,
    pub visible: bool,
    pub minimized: bool,
    pub editing: bool,
    pub settings_open: bool,
    pub writing: bool,
    pub refreshing: bool,
    generation: u64,
}
impl Activity {
    pub fn network_allowed(&self) -> bool {
        self.focused && self.visible && !self.minimized
    }
    pub fn poll_allowed(&self) -> bool {
        self.network_allowed()
            && !self.editing
            && !self.settings_open
            && !self.writing
            && !self.refreshing
    }
    pub fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1);
    }
    pub fn ticket(&self) -> u64 {
        self.generation
    }
    pub fn accepts_read(&self, ticket: u64) -> bool {
        self.network_allowed() && !self.editing && !self.writing && ticket == self.generation
    }
}

/// Canonical six-byte MAC identity shared by discovery and metadata import.
pub fn canonical_mac(input: &str) -> Result<String, &'static str> {
    let compact = if input.len() == 12 && input.bytes().all(|b| b.is_ascii_hexdigit()) {
        input.to_owned()
    } else {
        let delimiter = if input.contains(':') { ':' } else { '-' };
        let parts: Vec<_> = input.split(delimiter).collect();
        if parts.len() != 6
            || parts
                .iter()
                .any(|p| p.len() != 2 || !p.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            return Err("invalid six-byte MAC address");
        }
        parts.join("")
    };
    Ok((0..6)
        .map(|i| compact[i * 2..i * 2 + 2].to_ascii_lowercase())
        .collect::<Vec<_>>()
        .join(":"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Classic,
    Pastel,
    PastelDark,
    NeonRetro,
    Cyberpunk,
}
impl Theme {
    pub const ALL: [Self; 5] = [
        Self::Classic,
        Self::Pastel,
        Self::PastelDark,
        Self::NeonRetro,
        Self::Cyberpunk,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Pastel => "pastel",
            Self::PastelDark => "pastel-dark",
            Self::NeonRetro => "neon-retro",
            Self::Cyberpunk => "cyberpunk",
        }
    }
    pub fn border_width(self) -> u8 {
        if self == Self::Classic { 1 } else { 2 }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct WritePolicy {
    pub method: &'static str,
    pub state: bool,
}
/// Settings preserve power; refuse unsafe fallback when power cannot be read.
pub fn write_policy(
    explicit: Option<bool>,
    reported: Option<bool>,
) -> Result<WritePolicy, &'static str> {
    match explicit {
        Some(state) => Ok(WritePolicy {
            method: "setPilot",
            state,
        }),
        None => reported
            .map(|state| WritePolicy {
                method: "setState",
                state,
            })
            .ok_or("cannot preserve power: no reported boolean state"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inactive_and_editing_pause_reads() {
        let mut a = Activity::default();
        assert!(!a.network_allowed());
        a.focused = true;
        a.visible = true;
        assert!(a.poll_allowed());
        let ticket = a.ticket();
        a.editing = true;
        assert!(!a.poll_allowed());
        assert!(!a.accepts_read(ticket));
        a.editing = false;
        a.invalidate();
        assert!(!a.accepts_read(ticket));
        a.minimized = true;
        assert!(!a.network_allowed());
    }
    #[test]
    fn settings_cannot_turn_on_an_off_light() {
        assert_eq!(
            write_policy(None, Some(false)).unwrap(),
            WritePolicy {
                method: "setState",
                state: false
            }
        );
        assert!(write_policy(None, None).is_err());
        assert_eq!(
            write_policy(Some(true), Some(false)).unwrap().method,
            "setPilot"
        );
    }
    #[test]
    fn normalize_all_existing_mac_forms() {
        for value in ["AABBCCDDEEFF", "AA:BB:CC:DD:EE:FF", "aa-bb-cc-dd-ee-ff"] {
            assert_eq!(canonical_mac(value), Ok("aa:bb:cc:dd:ee:ff".into()));
        }
        for value in ["aa:bb", "a:a:b:b:c:c", "aabbccddeefg", "aabb:ccdd:eeff"] {
            assert!(canonical_mac(value).is_err());
        }
    }
    #[test]
    fn all_themes_keep_existing_ids() {
        assert_eq!(
            Theme::ALL.map(Theme::id),
            [
                "classic",
                "pastel",
                "pastel-dark",
                "neon-retro",
                "cyberpunk"
            ]
        );
        assert_eq!(Theme::NeonRetro.border_width(), 2);
    }
}

pub mod model;
pub mod storage;

pub mod capabilities;
