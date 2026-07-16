use std::fs::{self, File};
use std::io::{self, Write};
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub api_url: String,
    pub token: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            api_url: "https://api.senti.ai/v2".to_string(),
            token: None,
        }
    }
}

impl Config {
    pub fn get_path() -> PathBuf {
        let home = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        home.join(".senti").join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::get_path();
        if !path.exists() {
            return Self::default();
        }

        fs::read_to_string(&path)
            .and_then(|content| {
                serde_json::from_str(&content)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
            })
            .unwrap_or_else(|_| Self::default())
    }

    pub fn save(&self) -> Result<(), io::Error> {
        let path = Self::get_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        let mut file = File::create(&path)?;
        file.write_all(content.as_bytes())?;
        Ok(())
    }
}
