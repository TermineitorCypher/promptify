<!-- Custom instructions for Promptify project -->

## Project Overview
Promptify is a high-performance Rust CLI tool for managing LLM prompts with features like templating, versioning, and storage.

## Architecture
- **CLI Module** (`src/cli/mod.rs`): Command parsing and execution with clap
- **Prompt Module** (`src/prompt/mod.rs`): Prompt models and template rendering
- **Storage Module** (`src/storage/mod.rs`): Persistent prompt storage
- **Config Module** (`src/config.rs`): Configuration file management
- **Error Module** (`src/error.rs`): Custom error types

## Development Guidelines
- Keep modules focused on single responsibilities
- Write tests for critical functionality
- Use `.cargo check` before commits
- Format code with `cargo fmt`
- Run `cargo clippy` to catch issues
- All async code should be tokio-based

## Key Dependencies
- **clap**: CLI argument parsing
- **serde/serde_yaml**: YAML serialization
- **tokio**: Async runtime
- **colored**: Colored terminal output
- **chrono**: Timestamp handling
- **uuid**: Unique identifier generation

## Common Tasks
- Add new CLI command: Edit `src/cli/mod.rs` Commands enum and add handler
- Add new prompt field: Update `src/prompt/mod.rs` Prompt struct
- Add storage feature: Extend `src/storage/mod.rs` PromptStorage impl
- Modify config: Update `src/config.rs` Config struct

## Testing
- Run all tests: `cargo test`
- Run specific test: `cargo test test_prompt_rendering`
- Tests are in respective modules using `#[cfg(test)]`
