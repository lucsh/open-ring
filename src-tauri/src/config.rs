//! The shareable config: one JSON file, the same on every OS.
use crate::keys;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

pub const VERSION: u32 = 1;
pub const MAX_ITEMS: usize = 8;
const MAX_FILE_BYTES: u64 = 1024 * 1024;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Config {
    pub version: u32,
    pub trigger: String,
    pub accent: String,
    pub items: Vec<Item>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Item {
    pub label: String,
    pub icon: String,
    pub action: Action,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Action {
    Media { command: MediaCommand },
    Volume { step: f32 },
    Mute,
    /// `mac` overrides `keys` on macOS, for shortcuts that differ by more than Ctrl/Cmd.
    Keys {
        keys: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mac: Option<String>,
    },
    Open {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        windows: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mac: Option<String>,
    },
    Folder { items: Vec<Item> },
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum MediaCommand {
    PlayPause,
    Next,
    Previous,
}

impl Default for Config {
    fn default() -> Self {
        serde_json::from_str(include_str!("default-config.json")).expect("bundled config is valid")
    }
}

impl Config {
    pub fn parse(text: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Header {
            version: u32,
        }
        let bad = |e: serde_json::Error| format!("Not a valid Actions Ring config: {e}");
        let header: Header = serde_json::from_str(text).map_err(bad)?;
        if header.version > VERSION {
            return Err("This config was made by a newer version of Actions Ring.".into());
        }
        let config: Config = serde_json::from_str(text).map_err(bad)?;
        config.validate()?;
        Ok(config)
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
        if size > MAX_FILE_BYTES {
            return Err("That file is too large to be a ring config.".into());
        }
        Self::parse(&fs::read_to_string(path).map_err(|e| e.to_string())?)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        // Write then rename, so a crash can't leave a half-written config.
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, text).map_err(|e| e.to_string())?;
        fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn validate(&self) -> Result<(), String> {
        keys::parse_trigger(&self.trigger)?;
        let hex = self.accent.strip_prefix('#').unwrap_or("");
        if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("The accent colour must look like #00C8B4.".into());
        }
        validate_items(&self.items, "The ring", 0)
    }

    /// Finds the item reached by following `path` through folders.
    pub fn item(&self, path: &[usize]) -> Option<&Item> {
        let (last, folders) = path.split_last()?;
        let mut items = &self.items;
        for &i in folders {
            match &items.get(i)?.action {
                Action::Folder { items: inner } => items = inner,
                _ => return None,
            }
        }
        items.get(*last)
    }

    /// Everything this config could launch, for the import preview.
    pub fn launches(&self) -> Vec<String> {
        fn walk(items: &[Item], out: &mut Vec<String>) {
            for item in items {
                match &item.action {
                    Action::Open { windows, mac } => {
                        for (os, target) in [("Windows", windows), ("Mac", mac)] {
                            if let Some(t) = target {
                                out.push(format!("{} ({os}): {t}", item.label));
                            }
                        }
                    }
                    Action::Folder { items } => walk(items, out),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.items, &mut out);
        out
    }
}

fn validate_items(items: &[Item], place: &str, depth: usize) -> Result<(), String> {
    if items.is_empty() || items.len() > MAX_ITEMS {
        return Err(format!("{place} needs 1 to {MAX_ITEMS} bubbles."));
    }
    if depth > 4 {
        return Err("Folders are nested too deeply.".into());
    }
    for item in items {
        let name = if item.label.is_empty() { "A bubble" } else { &item.label };
        let context = |e: String| format!("{name}: {e}");
        match &item.action {
            Action::Keys { keys, mac } => {
                keys::parse_combo(keys).map_err(context)?;
                if let Some(mac) = mac {
                    keys::parse_combo(mac).map_err(context)?;
                }
            }
            Action::Volume { step } if !(0.5..=25.0).contains(step) => {
                return Err(format!("{name}: the volume step must be between 0.5 and 25."));
            }
            Action::Open { windows, mac } => {
                let filled = |t: &Option<String>| t.as_deref().is_some_and(|t| !t.trim().is_empty());
                if !filled(windows) && !filled(mac) {
                    return Err(format!("{name}: enter something to open."));
                }
            }
            Action::Folder { items } => validate_items(items, name, depth + 1)?,
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_valid_and_round_trips() {
        let c = Config::default();
        c.validate().unwrap();
        assert_eq!(Config::parse(&serde_json::to_string(&c).unwrap()).unwrap(), c);
    }

    #[test]
    fn follows_paths_into_folders() {
        let c = Config::default();
        let folder = c.items.iter().position(|i| matches!(i.action, Action::Folder { .. })).unwrap();
        assert!(matches!(c.item(&[folder, 0]).unwrap().action, Action::Open { .. }));
        assert!(c.item(&[]).is_none());
        assert!(c.item(&[0, 0]).is_none());
        assert!(c.item(&[99]).is_none());
    }

    #[test]
    fn rejects_bad_configs() {
        assert!(Config::parse("{}").is_err());
        assert!(Config::parse(r##"{"version":2,"future":true}"##).unwrap_err().contains("newer"));
        let mut c = Config::default();
        c.items = vec![c.items[0].clone(); 9];
        assert!(c.validate().is_err());
        let mut c = Config::default();
        c.accent = "red;}".into();
        assert!(c.validate().is_err());
        let mut c = Config::default();
        c.items[0].action = Action::Open { windows: Some(" ".into()), mac: None };
        assert!(c.validate().is_err());
    }

    #[test]
    fn lists_launches_inside_folders() {
        assert!(Config::default().launches().iter().any(|l| l.contains("calc.exe")));
    }
}
