//! Prompt model and management

use crate::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// A single prompt with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prompt {
    /// Unique identifier
    pub id: String,

    /// Prompt name
    pub name: String,

    /// Prompt description
    pub description: String,

    /// The actual prompt content (may contain variables like {{name}})
    pub content: String,

    /// Tags for organization
    #[serde(default)]
    pub tags: Vec<String>,

    /// Template variables
    #[serde(default)]
    pub variables: HashMap<String, Variable>,

    /// Version number
    #[serde(default)]
    pub version: u32,

    /// Creation timestamp
    pub created_at: DateTime<Utc>,

    /// Last update timestamp
    pub updated_at: DateTime<Utc>,

    /// Associated system message (for chat models)
    #[serde(default)]
    pub system_message: Option<String>,

    /// Model recommendations
    #[serde(default)]
    pub recommended_models: Vec<String>,
}

/// A template variable definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variable {
    /// Variable name
    pub name: String,

    /// Variable description
    pub description: String,

    /// Whether this variable is required
    #[serde(default)]
    pub required: bool,

    /// Default value
    pub default: Option<String>,

    /// Variable type (text, number, boolean, etc)
    #[serde(default)]
    pub var_type: String,
}

impl Prompt {
    /// Create a new prompt
    pub fn new(name: impl Into<String>, content: impl Into<String>) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.into(),
            content: content.into(),
            description: String::new(),
            tags: Vec::new(),
            variables: HashMap::new(),
            version: 1,
            created_at: now,
            updated_at: now,
            system_message: None,
            recommended_models: Vec::new(),
        }
    }

    /// Render the prompt with provided variables
    pub fn render(&self, vars: &HashMap<String, String>) -> Result<String> {
        let mut result = self.content.clone();

        // Replace {{variable}} patterns
        for (key, value) in vars {
            let pattern = format!("{{{{{}}}}}", key);
            result = result.replace(&pattern, value);
        }

        // Check for unresolved variables
        if result.contains("{{") && result.contains("}}") {
            // Find the first unresolved variable
            if let Some(start) = result.find("{{") {
                if let Some(end) = result[start..].find("}}") {
                    let var_name = result[start + 2..start + end].to_string();
                    return Err(crate::Error::VariableNotFound(var_name));
                }
            }
        }

        Ok(result)
    }

    /// Add a variable definition
    pub fn add_variable(&mut self, var: Variable) {
        self.variables.insert(var.name.clone(), var);
    }

    /// Add a tag
    pub fn add_tag(&mut self, tag: impl Into<String>) {
        self.tags.push(tag.into());
    }

    /// Update prompt content and increment version
    pub fn update_content(&mut self, content: impl Into<String>) {
        self.content = content.into();
        self.version += 1;
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prompt_creation() {
        let prompt = Prompt::new("Test", "Hello {{name}}");
        assert_eq!(prompt.name, "Test");
        assert_eq!(prompt.content, "Hello {{name}}");
        assert_eq!(prompt.version, 1);
    }

    #[test]
    fn test_prompt_rendering() {
        let prompt = Prompt::new("Test", "Hello {{name}}, you are {{age}} years old");
        let mut vars = HashMap::new();
        vars.insert("name".to_string(), "Alice".to_string());
        vars.insert("age".to_string(), "30".to_string());

        let rendered = prompt.render(&vars).unwrap();
        assert_eq!(rendered, "Hello Alice, you are 30 years old");
    }

    #[test]
    fn test_missing_variable() {
        let prompt = Prompt::new("Test", "Hello {{name}}");
        let vars = HashMap::new();
        assert!(prompt.render(&vars).is_err());
    }
}
