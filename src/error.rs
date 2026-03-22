//! Error types and handling for Promptify

use thiserror::Error;

/// Result type alias for Promptify operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error types that can occur in Promptify
#[derive(Error, Debug)]
pub enum Error {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Prompt not found: {0}")]
    PromptNotFound(String),

    #[error("Template error: {0}")]
    Template(String),

    #[error("Storage error: {0}")]
    Storage(#[from] std::io::Error),

    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Variable not found: {0}")]
    VariableNotFound(String),

    #[error("Invalid prompt structure: {0}")]
    InvalidPromptStructure(String),

    #[error("API error: {0}")]
    ApiError(String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}
