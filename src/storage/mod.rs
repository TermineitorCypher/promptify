//! Storage operations for prompts

use crate::prompt::Prompt;
use crate::Result;
use std::path::PathBuf;

/// Manages persistent prompt storage
pub struct PromptStorage {
    base_dir: PathBuf,
}

impl PromptStorage {
    /// Create a new storage instance
    pub fn new(base_dir: impl Into<PathBuf>) -> Self {
        Self {
            base_dir: base_dir.into(),
        }
    }

    /// Save a prompt to disk
    pub fn save(&self, prompt: &Prompt) -> Result<PathBuf> {
        std::fs::create_dir_all(&self.base_dir)?;

        let file_path = self.base_dir.join(format!("{}.yaml", prompt.name));
        let content = serde_yaml::to_string(prompt)?;
        std::fs::write(&file_path, content)?;

        Ok(file_path)
    }

    /// Load a prompt by name
    pub fn load(&self, name: &str) -> Result<Prompt> {
        let file_path = self.base_dir.join(format!("{}.yaml", name));

        if !file_path.exists() {
            return Err(crate::Error::PromptNotFound(name.to_string()));
        }

        let content = std::fs::read_to_string(&file_path)?;
        let prompt: Prompt = serde_yaml::from_str(&content)?;

        Ok(prompt)
    }

    /// List all prompts
    pub fn list_all(&self) -> Result<Vec<Prompt>> {
        if !self.base_dir.exists() {
            return Ok(Vec::new());
        }

        let mut prompts = Vec::new();

        for entry in std::fs::read_dir(&self.base_dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.extension().map_or(false, |ext| ext == "yaml") {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    if let Ok(prompt) = serde_yaml::from_str::<Prompt>(&content) {
                        prompts.push(prompt);
                    }
                }
            }
        }

        prompts.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(prompts)
    }

    /// Delete a prompt
    pub fn delete(&self, name: &str) -> Result<()> {
        let file_path = self.base_dir.join(format!("{}.yaml", name));

        if !file_path.exists() {
            return Err(crate::Error::PromptNotFound(name.to_string()));
        }

        std::fs::remove_file(file_path)?;
        Ok(())
    }

    /// Search prompts by name or tag
    pub fn search(&self, query: &str) -> Result<Vec<Prompt>> {
        let all_prompts = self.list_all()?;
        let query_lower = query.to_lowercase();

        let filtered = all_prompts
            .into_iter()
            .filter(|prompt| {
                let name_matches = prompt.name.to_lowercase().contains(&query_lower);
                let desc_matches = prompt.description.to_lowercase().contains(&query_lower);
                let tag_matches = prompt
                    .tags
                    .iter()
                    .any(|tag| tag.to_lowercase().contains(&query_lower));

                name_matches || desc_matches || tag_matches
            })
            .collect();

        Ok(filtered)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_save_and_load_prompt() {
        let temp_dir = TempDir::new().unwrap();
        let storage = PromptStorage::new(temp_dir.path());

        let mut prompt = Prompt::new("test", "Hello {{name}}");
        prompt.description = "Test prompt".to_string();

        storage.save(&prompt).unwrap();
        let loaded = storage.load("test").unwrap();

        assert_eq!(loaded.name, "test");
        assert_eq!(loaded.content, "Hello {{name}}");
    }

    #[test]
    fn test_list_prompts() {
        let temp_dir = TempDir::new().unwrap();
        let storage = PromptStorage::new(temp_dir.path());

        let p1 = Prompt::new("alpha", "content1");
        let p2 = Prompt::new("beta", "content2");

        storage.save(&p1).unwrap();
        storage.save(&p2).unwrap();

        let prompts = storage.list_all().unwrap();
        assert_eq!(prompts.len(), 2);
    }

    #[test]
    fn test_delete_prompt() {
        let temp_dir = TempDir::new().unwrap();
        let storage = PromptStorage::new(temp_dir.path());

        let prompt = Prompt::new("test", "content");
        storage.save(&prompt).unwrap();
        storage.delete("test").unwrap();

        assert!(storage.load("test").is_err());
    }
}
