use std::path::PathBuf;

use serde::{Deserialize, Serialize};

const MAX_RECENT: usize = 5;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Config {
    pub api_key: Option<String>,
    pub selected_model: Option<String>,
    #[serde(default)]
    pub recent_models: Vec<String>,
}

impl Config {
    /// Push `model_id` to the front of `recent_models`, keeping at most MAX_RECENT entries.
    pub fn push_recent(&mut self, model_id: &str) {
        self.recent_models.retain(|id| id != model_id);
        self.recent_models.insert(0, model_id.to_string());
        self.recent_models.truncate(MAX_RECENT);
    }
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .expect("no config dir")
        .join("maxplus-hub")
}

pub fn config_path() -> PathBuf {
    config_dir().join("config.toml")
}

pub fn load() -> Config {
    let path = config_path();
    if !path.exists() {
        return Config::default();
    }
    let raw = std::fs::read_to_string(&path).unwrap_or_default();
    toml::from_str(&raw).unwrap_or_default()
}

pub fn save(cfg: &Config) -> anyhow::Result<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir)?;
    let raw = toml::to_string_pretty(cfg)?;
    std::fs::write(config_path(), raw)?;
    Ok(())
}
