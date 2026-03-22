//! Command-line interface definition and handlers

use crate::config::Config;
use crate::prompt::Prompt;
use crate::storage::PromptStorage;
use crate::Result;
use clap::{Parser, Subcommand};
use colored::*;
use std::collections::HashMap;

/// Promptify - Manage and execute LLM prompts from the command line
#[derive(Parser)]
#[command(name = "promptify")]
#[command(version = crate::VERSION)]
#[command(about = "A powerful CLI tool for managing and executing LLM prompts", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Set log level (debug, info, warn, error)
    #[arg(global = true, long)]
    pub log_level: Option<String>,

    /// Disable colored output
    #[arg(global = true, long)]
    pub no_color: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Create a new prompt
    Create {
        /// Prompt name
        #[arg(value_name = "NAME")]
        name: String,

        /// Prompt description
        #[arg(short, long)]
        description: Option<String>,

        /// Path to file containing prompt content
        #[arg(short, long)]
        file: Option<String>,

        /// Tags for the prompt
        #[arg(short, long)]
        tags: Vec<String>,
    },

    /// List all prompts
    List {
        /// Filter by tag
        #[arg(short, long)]
        tag: Option<String>,

        /// Show detailed information
        #[arg(short, long)]
        detailed: bool,
    },

    /// Show a specific prompt
    Show {
        /// Prompt name
        #[arg(value_name = "NAME")]
        name: String,
    },

    /// Edit an existing prompt
    Edit {
        /// Prompt name
        #[arg(value_name = "NAME")]
        name: String,

        /// New content
        #[arg(short, long)]
        content: Option<String>,

        /// New description
        #[arg(short, long)]
        description: Option<String>,
    },

    /// Delete a prompt
    Delete {
        /// Prompt name
        #[arg(value_name = "NAME")]
        name: String,

        /// Skip confirmation
        #[arg(short, long)]
        force: bool,
    },

    /// Search prompts
    Search {
        /// Search query
        #[arg(value_name = "QUERY")]
        query: String,
    },

    /// Render a prompt with variables
    Render {
        /// Prompt name
        #[arg(value_name = "NAME")]
        name: String,

        /// Variables in format KEY=VALUE
        #[arg(long)]
        var: Vec<String>,
    },

    /// Initialize configuration
    Init {
        /// Use interactive setup
        #[arg(short, long)]
        interactive: bool,
    },

    /// Show configuration
    Config,
}

/// Execute CLI command
pub async fn execute_command(cli: Cli) -> Result<()> {
    let config = Config::load()?;
    config.ensure_prompts_dir()?;

    let storage = PromptStorage::new(&config.prompts_dir);

    match cli.command {
        Commands::Create {
            name,
            description,
            file,
            tags,
        } => handle_create(&storage, name, description, file, tags)?,

        Commands::List { tag, detailed } => handle_list(&storage, tag, detailed)?,

        Commands::Show { name } => handle_show(&storage, &name)?,

        Commands::Edit {
            name,
            content,
            description,
        } => handle_edit(&storage, &name, content, description)?,

        Commands::Delete { name, force } => handle_delete(&storage, &name, force)?,

        Commands::Search { query } => handle_search(&storage, &query)?,

        Commands::Render { name, var } => handle_render(&storage, &name, var)?,

        Commands::Init { interactive } => handle_init(&config, interactive)?,

        Commands::Config => handle_config(&config)?,
    }

    Ok(())
}

fn handle_create(
    storage: &PromptStorage,
    name: String,
    description: Option<String>,
    file: Option<String>,
    tags: Vec<String>,
) -> Result<()> {
    let mut prompt = Prompt::new(&name, "");

    // Read content from file if provided
    let content = if let Some(file_path) = file {
        std::fs::read_to_string(&file_path)
            .map_err(|_| crate::Error::Config(format!("Cannot read file: {}", file_path)))?
    } else {
        "".to_string()
    };

    prompt.content = content;

    if let Some(desc) = description {
        prompt.description = desc;
    }

    for tag in tags {
        prompt.add_tag(tag);
    }

    storage.save(&prompt)?;
    println!(
        "{}",
        format!("✓ Prompt '{}' created successfully", name).green()
    );

    Ok(())
}

fn handle_list(storage: &PromptStorage, tag: Option<String>, detailed: bool) -> Result<()> {
    let mut prompts = storage.list_all()?;

    if let Some(tag_filter) = tag {
        prompts.retain(|p| p.tags.contains(&tag_filter));
    }

    if prompts.is_empty() {
        println!("{}", "No prompts found".yellow());
        return Ok(());
    }

    println!("{}", "Available Prompts:".bold());
    println!();

    for prompt in prompts {
        println!("  {} {}", "●".cyan(), prompt.name.bold());

        if !prompt.description.is_empty() {
            println!("    {}", prompt.description.dimmed());
        }

        if detailed {
            println!("    {} v{}", "Version:".dimmed(), prompt.version);
            println!("    {} {}", "Created:".dimmed(), prompt.created_at.to_rfc2822());
            if !prompt.tags.is_empty() {
                print!("    {} ", "Tags:".dimmed());
                for tag in &prompt.tags {
                    print!("{} ", tag.yellow());
                }
                println!();
            }
        }
        println!();
    }

    Ok(())
}

fn handle_show(storage: &PromptStorage, name: &str) -> Result<()> {
    let prompt = storage.load(name)?;

    println!("{}", format!("Prompt: {}", prompt.name).bold());
    println!("{} {}", "ID:".dimmed(), prompt.id.dimmed());
    println!("{} v{}", "Version:".dimmed(), prompt.version);
    println!("{} {}", "Created:".dimmed(), prompt.created_at.to_rfc2822());
    println!();

    if !prompt.description.is_empty() {
        println!("{}", prompt.description);
        println!();
    }

    println!("{}", "Content:".bold());
    println!("{}", "-".repeat(50));
    println!("{}", prompt.content);
    println!("{}", "-".repeat(50));

    if !prompt.variables.is_empty() {
        println!();
        println!("{}", "Variables:".bold());
        for var in prompt.variables.values() {
            println!("  - {}: {}", var.name.cyan(), var.description);
        }
    }

    Ok(())
}

fn handle_edit(
    storage: &PromptStorage,
    name: &str,
    content: Option<String>,
    description: Option<String>,
) -> Result<()> {
    let mut prompt = storage.load(name)?;

    if let Some(new_content) = content {
        prompt.update_content(new_content);
    }

    if let Some(new_desc) = description {
        prompt.description = new_desc;
    }

    storage.save(&prompt)?;
    println!("{}", format!("✓ Prompt '{}' updated", name).green());

    Ok(())
}

fn handle_delete(storage: &PromptStorage, name: &str, force: bool) -> Result<()> {
    if !force {
        print!("Are you sure? (y/N): ");
        use std::io::{self, Write};
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        if !input.trim().eq_ignore_ascii_case("y") {
            println!("Cancelled.");
            return Ok(());
        }
    }

    storage.delete(name)?;
    println!("{}", format!("✓ Prompt '{}' deleted", name).green());

    Ok(())
}

fn handle_search(storage: &PromptStorage, query: &str) -> Result<()> {
    let results = storage.search(query)?;

    if results.is_empty() {
        println!("{}", format!("No prompts found matching '{}'", query).yellow());
        return Ok(());
    }

    println!("{}", format!("Search results for '{}':", query).bold());
    println!();

    for prompt in results {
        println!("  {} {} {}", "●".cyan(), prompt.name.bold(), prompt.id.dimmed());
        if !prompt.description.is_empty() {
            println!("    {}", prompt.description.dimmed());
        }
    }

    Ok(())
}

fn handle_render(storage: &PromptStorage, name: &str, vars: Vec<String>) -> Result<()> {
    let prompt = storage.load(name)?;

    let mut variables = HashMap::new();
    for var_str in vars {
        let parts: Vec<&str> = var_str.splitn(2, '=').collect();
        if parts.len() != 2 {
            return Err(crate::Error::Config(
                "Variables must be in KEY=VALUE format".to_string(),
            ));
        }
        variables.insert(parts[0].to_string(), parts[1].to_string());
    }

    let rendered = prompt.render(&variables)?;
    println!("{}", rendered);

    Ok(())
}

fn handle_init(config: &Config, _interactive: bool) -> Result<()> {
    config.save()?;
    println!("{}", "✓ Initialized configuration".green());
    println!("{}", format!("Config: {}", config.prompts_dir.display()).dimmed());

    Ok(())
}

fn handle_config(config: &Config) -> Result<()> {
    println!("{}", "Configuration:".bold());
    println!();
    println!(
        "{}",
        format!("Prompts Directory: {}", config.prompts_dir.display()).cyan()
    );
    println!("{} {}", "Log Level:".dimmed(), config.log_level);
    println!("{} {}", "Colors:".dimmed(), if config.colors { "Enabled" } else { "Disabled" });

    Ok(())
}
