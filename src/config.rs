//! Configuration management for Promptify

use crate::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Configuration for Promptify
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Directory where prompts are stored
    #[serde(default = "default_prompts_dir")]
    pub prompts_dir: PathBuf,

    /// Default LLM provider (openai, anthropic, etc)
    #[serde(default)]
    pub default_provider: Option<String>,

    /// API keys for LLM providers
    #[serde(default)]
    pub api_keys: std::collections::HashMap<String, String>,

    /// Enable colored output
    #[serde(default = "default_true")]
    pub colors: bool,

    /// Log level
    #[serde(default)]
    pub log_level: String,
}

fn default_prompts_dir() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".config/promptify/prompts")
}

fn default_true() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            prompts_dir: default_prompts_dir(),
            default_provider: None,
            api_keys: Default::default(),
            colors: default_true(),
            log_level: "info".to_string(),
        }
    }
}

impl Config {
    /// Load configuration from file or use defaults
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path();

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let config: Config = serde_yaml::from_str(&content)?;
            Ok(config)
        } else {
            Ok(Self::default())
        }
    }

    /// Save configuration to file
    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_path();
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let content = serde_yaml::to_string(self)?;
        std::fs::write(config_path, content)?;
        Ok(())
    }

    /// Get configuration file path
    fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("promptify/config.yaml")
    }

    /// Ensure prompts directory exists
    pub fn ensure_prompts_dir(&self) -> Result<()> {
        std::fs::create_dir_all(&self.prompts_dir)?;
        Ok(())
    }
}
