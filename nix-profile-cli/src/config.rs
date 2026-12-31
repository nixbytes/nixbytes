
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Deserialize, Clone)]
pub struct Config {
    pub user: UserConfig,
    pub settings: SettingsConfig,
}

#[derive(Deserialize, Clone)]
pub struct UserConfig {
    pub login: String,
    pub birthday: String,
    pub joined_year: u32,
}

#[derive(Deserialize, Clone)]
pub struct SettingsConfig {
    pub column_width: usize,
}

impl Config {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }
}
