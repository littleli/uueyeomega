use crate::{MAX_IMPORT_BYTES, MAX_LABEL_BYTES, MAX_LIGHTS, canonical_mac};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, net::Ipv4Addr};
pub type Result<T> = std::result::Result<T, String>;
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Pilot {
    pub mac: String,
    pub state: Option<bool>,
    pub dimming: Option<u8>,
    pub temp: Option<u16>,
    pub r: Option<u8>,
    pub g: Option<u8>,
    pub b: Option<u8>,
    #[serde(rename = "sceneId")]
    pub scene_id: Option<u16>,
    pub speed: Option<u16>,
}
#[derive(Debug, Clone)]
pub struct Light {
    pub ip: Ipv4Addr,
    pub pilot: Pilot,
    pub room_id: Option<u64>,
    pub capabilities: crate::capabilities::Capabilities,
    pub online: bool,
}
impl Light {
    pub fn id(&self) -> Result<String> {
        canonical_mac(&self.pilot.mac).map_err(str::to_owned)
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Metadata {
    pub name: String,
    pub room: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Library {
    pub version: u8,
    pub lights: BTreeMap<String, Metadata>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rooms: BTreeMap<String, String>,
}
impl Default for Library {
    fn default() -> Self {
        Self {
            version: 1,
            lights: BTreeMap::new(),
            rooms: BTreeMap::new(),
        }
    }
}
impl Library {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAX_IMPORT_BYTES {
            return Err("metadata exceeds 1 MiB".into());
        }
        let value: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        value.normalized()
    }
    pub fn normalized(&self) -> Result<Self> {
        if self.version != 1 || self.lights.len() > MAX_LIGHTS {
            return Err("unsupported schema or too many lights".into());
        }
        let mut result = Self::default();
        if self.rooms.len() > MAX_LIGHTS {
            return Err("too many room names".into());
        }
        for (id, name) in &self.rooms {
            let id = id
                .parse::<u64>()
                .map_err(|_| "invalid room ID")?
                .to_string();
            if name.len() > MAX_LABEL_BYTES {
                return Err("room name exceeds 120 UTF-8 bytes".into());
            }
            result.rooms.insert(id, name.clone());
        }
        for (id, m) in &self.lights {
            if m.name.len() > MAX_LABEL_BYTES || m.room.len() > MAX_LABEL_BYTES {
                return Err("labels exceed 120 UTF-8 bytes".into());
            }
            let key = canonical_mac(id).map_err(str::to_owned)?;
            if result.lights.insert(key, m.clone()).is_some() {
                return Err("duplicate canonical MAC identity".into());
            }
        }
        Ok(result)
    }
    pub fn merged(&self, incoming: &Self) -> Result<Self> {
        let mut next = self.normalized()?;
        let incoming = incoming.normalized()?;
        next.rooms.extend(incoming.rooms);
        next.lights.extend(incoming.lights);
        if next.lights.len() > MAX_LIGHTS {
            return Err("merged library exceeds 4096 lights".into());
        }
        Ok(next)
    }
    pub fn export(&self) -> Result<Vec<u8>> {
        let bytes = serde_json::to_vec_pretty(&self.normalized()?).map_err(|e| e.to_string())?;
        if bytes.len() > MAX_IMPORT_BYTES {
            return Err("export exceeds 1 MiB".into());
        }
        Ok(bytes)
    }
    pub fn rename_room(&self, light: &Light, known: &[Light], name: &str) -> Result<Self> {
        let mut next = self.clone();
        let old = self.metadata(light).room;
        if let Some(id) = light.room_id {
            next.rooms.insert(id.to_string(), name.into());
        }
        for member in known {
            let same = match light.room_id {
                Some(id) => member.room_id == Some(id),
                None => member.room_id.is_none() && self.metadata(member).room == old,
            };
            if same {
                let mut m = self.metadata(member);
                m.room = name.into();
                next.lights.insert(member.id()?, m);
            }
        }
        next.normalized()
    }
    pub fn metadata(&self, l: &Light) -> Metadata {
        if let Ok(id) = l.id()
            && let Some(m) = self.lights.get(&id)
        {
            let mut m = m.clone();
            if let Some(name) = l.room_id.and_then(|id| self.rooms.get(&id.to_string())) {
                m.room = name.clone();
            }
            return m;
        }
        Metadata {
            name: format!(
                "WiZ {}",
                l.pilot
                    .mac
                    .chars()
                    .rev()
                    .take(4)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>()
            ),
            room: l
                .room_id
                .and_then(|id| self.rooms.get(&id.to_string()).cloned())
                .or_else(|| l.room_id.map(|id| format!("Room {id}")))
                .unwrap_or("Unassigned".into()),
        }
    }
}
#[derive(Debug, Clone)]
pub enum ColorMode {
    Temperature(u16),
    Rgb([u8; 3]),
    Scene(u16),
}
#[derive(Debug, Clone, Default)]
pub struct Command {
    pub power: Option<bool>,
    pub brightness: Option<u8>,
    pub color: Option<ColorMode>,
    pub speed: Option<u16>,
}
impl Command {
    pub fn params(&self) -> Result<Value> {
        let mut p = json!({});
        if let Some(v) = self.power {
            p["state"] = json!(v)
        }
        if let Some(v) = self.brightness {
            if !(10..=100).contains(&v) {
                return Err("brightness must be 10–100".into());
            }
            p["dimming"] = json!(v)
        }
        if let Some(v) = self.speed {
            if !(10..=200).contains(&v) {
                return Err("speed must be 10–200".into());
            }
            p["speed"] = json!(v)
        }
        match self.color {
            Some(ColorMode::Temperature(v)) => {
                if !(1000..=10000).contains(&v) {
                    return Err("temperature must be 1000–10000 K".into());
                }
                p["temp"] = json!(v)
            }
            Some(ColorMode::Rgb([r, g, b])) => {
                p["r"] = json!(r);
                p["g"] = json!(g);
                p["b"] = json!(b);
                p["c"] = json!(0);
                p["w"] = json!(0)
            }
            Some(ColorMode::Scene(v)) => {
                if !(1..=1000).contains(&v) {
                    return Err("scene must be 1–1000".into());
                }
                p["sceneId"] = json!(v)
            }
            None => {}
        }
        if p.as_object().is_none_or(|m| m.is_empty()) {
            return Err("empty command".into());
        }
        Ok(p)
    }
}
#[derive(Debug)]
pub enum WriteOutcome {
    Verified(Pilot),
    Acknowledged { verification_error: String },
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_before_building_wire_payload() {
        assert!(
            Command {
                brightness: Some(9),
                ..Default::default()
            }
            .params()
            .is_err()
        );
        assert!(
            Command {
                speed: Some(201),
                ..Default::default()
            }
            .params()
            .is_err()
        );
        assert!(
            Command {
                color: Some(ColorMode::Temperature(999)),
                ..Default::default()
            }
            .params()
            .is_err()
        );
        assert!(
            Command {
                color: Some(ColorMode::Scene(0)),
                ..Default::default()
            }
            .params()
            .is_err()
        );
        assert!(Command::default().params().is_err());
        let p = Command {
            color: Some(ColorMode::Rgb([1, 2, 3])),
            ..Default::default()
        }
        .params()
        .unwrap();
        assert_eq!(p["c"], 0);
        assert_eq!(p["w"], 0);
        assert_eq!(p["g"], 2);
        assert!(p.get("temp").is_none());
    }
}
#[cfg(test)]
mod room_tests {
    use super::*;
    fn light(mac: &str, room: u64) -> Light {
        Light {
            ip: std::net::Ipv4Addr::LOCALHOST,
            pilot: Pilot {
                mac: mac.into(),
                ..Default::default()
            },
            room_id: Some(room),
            capabilities: Default::default(),
            online: true,
        }
    }
    #[test]
    fn legacy_room_rename_does_not_change_id_rooms_with_the_same_label() {
        let mut legacy = light("000000000001", 1);
        legacy.room_id = None;
        let identified = light("000000000002", 2);
        let mut lib = Library::default();
        for member in [&legacy, &identified] {
            lib.lights.insert(
                member.id().unwrap(),
                Metadata {
                    name: "Lamp".into(),
                    room: "Office".into(),
                },
            );
        }
        let renamed = lib
            .rename_room(&legacy, &[legacy.clone(), identified.clone()], "Studio")
            .unwrap();
        assert_eq!(renamed.metadata(&legacy).room, "Studio");
        assert_eq!(renamed.metadata(&identified).room, "Office");
    }
    #[test]
    fn renaming_a_room_is_global_and_survives_transfer() {
        let a = light("000000000001", 18141875);
        let b = light("000000000002", 18141875);
        let other = light("000000000003", 18141289);
        let all = vec![a.clone(), b.clone(), other.clone()];
        let mut lib = Library::default();
        lib.lights.insert(
            b.id().unwrap(),
            Metadata {
                name: "Other lamp".into(),
                room: "Old label".into(),
            },
        );
        let renamed = lib.rename_room(&a, &all, "Living room").unwrap();
        assert_eq!(renamed.metadata(&a).room, "Living room");
        assert_eq!(renamed.metadata(&b).room, "Living room");
        assert_eq!(renamed.metadata(&b).name, "Other lamp");
        assert_eq!(renamed.metadata(&other).room, "Room 18141289");
        let round = Library::parse(&renamed.export().unwrap()).unwrap();
        assert_eq!(round.metadata(&b).room, "Living room");
        let newly_found = light("000000000004", 18141875);
        assert_eq!(round.metadata(&newly_found).room, "Living room");
        let second = round.rename_room(&b, &all, "Lounge").unwrap();
        assert_eq!(second.metadata(&a).room, "Lounge");
    }
}
