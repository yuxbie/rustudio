//! Local game settings window and the local secrets store.
use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::app::Editor;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsPage {
    BasicInfo,
    World,
    Security,
}

impl SettingsPage {
    pub fn parse(s: &str) -> Option<SettingsPage> {
        match s.trim().to_ascii_lowercase().as_str() {
            "basic" | "basicinfo" | "basic_info" => Some(SettingsPage::BasicInfo),
            "world" => Some(SettingsPage::World),
            "security" | "secrets" => Some(SettingsPage::Security),
            _ => None,
        }
    }
}

pub struct GameSettingsState {
    pub page: SettingsPage,
    pub open: bool,
}

impl Default for GameSettingsState {
    fn default() -> Self {
        GameSettingsState { page: SettingsPage::BasicInfo, open: false }
    }
}

impl GameSettingsState {
    pub fn reset_for_new_place(&mut self) {
        self.open = false;
    }
}

impl Editor {
    pub fn open_game_settings(&mut self) {
        self.game_settings.open = true;
    }

    pub fn game_settings_picked_image(&mut self, _is_icon: bool, _path: PathBuf) {}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretRow {
    pub name: String,
    /// Base64-encoded secret value (or `""` if blank), matching `SecretUtils.lua`.
    pub encoded_value: String,
    /// Allowed domain pattern (`"*"` by default).
    pub domain: String,
    /// Marks whether the value was changed in the current unsaved draft.
    pub updated: bool,
}

fn secrets_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("rustudio")
        .join("local-secrets.json")
}

/// Loads Studio-compatible `StudioService.Secrets` JSON (`{ "name": ["base64", "domain"] }`).
pub fn load_local_secrets() -> Vec<SecretRow> {
    let Ok(text) = std::fs::read_to_string(secrets_path()) else {
        return Vec::new();
    };
    parse_secrets_json(&text)
}

/// Saves Studio-compatible `StudioService.Secrets` JSON (`{ "name": ["base64", "domain"] }`).
pub fn save_local_secrets(rows: &[SecretRow]) -> Result<(), String> {
    let path = secrets_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = encode_secrets_json(rows);
    std::fs::write(&path, text).map_err(|e| e.to_string())
}

pub fn parse_secrets_json(text: &str) -> Vec<SecretRow> {
    let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let mut rows: Vec<SecretRow> = map
        .into_iter()
        .filter_map(|(name, val)| {
            let arr = val.as_array()?;
            let encoded = arr.first().and_then(|v| v.as_str()).unwrap_or("").to_string();
            let domain = arr
                .get(1)
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("*")
                .to_string();
            Some(SecretRow { name, encoded_value: encoded, domain, updated: false })
        })
        .collect();
    rows.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    rows
}

pub fn encode_secrets_json(rows: &[SecretRow]) -> String {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for r in rows {
        let dom = if r.domain.trim().is_empty() { "*" } else { r.domain.trim() };
        map.insert(r.name.clone(), vec![r.encoded_value.clone(), dom.to_string()]);
    }
    serde_json::to_string_pretty(&map).unwrap_or_else(|_| "{}".into())
}

