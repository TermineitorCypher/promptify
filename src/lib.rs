//! Promptify - A powerful CLI tool for managing and executing LLM prompts
//!
//! This library provides core functionality for prompt management including:
//! - Prompt storage and retrieval
//! - Template rendering with variable substitution
//! - YAML-based configuration
//! - Version control for prompts
//! - Integration with LLM APIs

pub mod cli;
pub mod config;
pub mod error;
pub mod prompt;
pub mod storage;

pub use error::{Error, Result};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
