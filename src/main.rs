use chrono::Utc;
use clap::{Parser, Subcommand};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use toml;

#[derive(Parser)]
#[command(name = "li")]
#[command(about = "Symlink manager", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    #[arg(index = 1)]
    source: Option<PathBuf>,
    #[arg(index = 2)]
    target: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    Link { source: PathBuf, target: PathBuf },
    List,
    Remove { number: usize },
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct LinkEntry {
    source: String,
    target: String,
    created: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct Registry {
    links: Vec<LinkEntry>,
}

impl Default for Registry {
    fn default() -> Self {
        Self { links: Vec::new() }
    }
}

fn get_registry_path() -> PathBuf {
    let config_dir = if cfg!(windows) {
        std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("link")
    } else {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("link")
    };
    config_dir.join("links.toml")
}

fn load_registry() -> Registry {
    let path = get_registry_path();
    if path.exists() {
        if let Ok(mut file) = File::open(&path) {
            let mut contents = String::new();
            if file.read_to_string(&mut contents).is_ok() {
                if let Ok(registry) = toml::from_str(&contents) {
                    return registry;
                }
            }
        }
        eprintln!("Warning: registry file corrupted, recreating");
    }
    Registry::default()
}

fn save_registry(registry: &Registry) -> Result<(), String> {
    let path = get_registry_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {}", e))?;
    }
    let toml_str =
        toml::to_string_pretty(registry).map_err(|e| format!("Failed to serialize: {}", e))?;
    let mut file = File::create(&path).map_err(|e| format!("Failed to create registry: {}", e))?;
    file.write_all(toml_str.as_bytes())
        .map_err(|e| format!("Failed to write registry: {}", e))?;
    Ok(())
}

fn check_symlink_status(target: &Path) -> (bool, bool) {
    let symlink_exists = target.exists();
    let target_reachable = if symlink_exists {
        if let Ok(metadata) = fs::symlink_metadata(target) {
            if metadata.file_type().is_symlink() {
                fs::read_link(target).map(|p| p.exists()).unwrap_or(false)
            } else {
                false
            }
        } else {
            false
        }
    } else {
        false
    };
    (symlink_exists, target_reachable)
}

fn cmd_link(source: &Path, target: &Path) -> Result<(), String> {
    if !source.exists() {
        return Err("source path not found".to_string());
    }
    if !target.exists() {
        return Err("target directory not found".to_string());
    }
    if !target.is_dir() {
        return Err("target must be a directory".to_string());
    }

    let mut registry = load_registry();
    let mut created_count = 0;
    let mut skipped_count = 0;

    if source.is_file() {
        let file_name = source.file_name().ok_or("invalid source path")?;
        let dest_path = target.join(file_name);

        if dest_path.exists() {
            if fs::symlink_metadata(&dest_path)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
            {
                println!(
                    "Warning: symlink already exists at {}, skipping",
                    dest_path.display()
                );
                skipped_count += 1;
            } else {
                println!(
                    "Warning: real file exists at {}, skipping",
                    dest_path.display()
                );
                skipped_count += 1;
            }
        } else {
            create_symlink(source, &dest_path)?;
            registry.links.push(LinkEntry {
                source: source.to_string_lossy().to_string(),
                target: dest_path.to_string_lossy().to_string(),
                created: Utc::now().to_rfc3339(),
            });
            created_count += 1;
        }
    } else if source.is_dir() {
        for entry in fs::read_dir(source).map_err(|e| format!("Failed to read source: {}", e))? {
            let entry = entry.map_err(|e| format!("Failed to read entry: {}", e))?;
            let file_name = entry.file_name();
            let src_path = entry.path();
            let dest_path = target.join(&file_name);

            if dest_path.exists() {
                if fs::symlink_metadata(&dest_path)
                    .map(|m| m.file_type().is_symlink())
                    .unwrap_or(false)
                {
                    println!(
                        "Warning: symlink already exists at {}, skipping",
                        dest_path.display()
                    );
                    skipped_count += 1;
                } else {
                    println!(
                        "Warning: real file exists at {}, skipping",
                        dest_path.display()
                    );
                    skipped_count += 1;
                }
            } else {
                create_symlink(&src_path, &dest_path)?;
                registry.links.push(LinkEntry {
                    source: src_path.to_string_lossy().to_string(),
                    target: dest_path.to_string_lossy().to_string(),
                    created: Utc::now().to_rfc3339(),
                });
                created_count += 1;
            }
        }
    }

    save_registry(&registry)?;

    if created_count > 0 {
        println!("Created {} symlink(s)", created_count);
    }
    if skipped_count > 0 {
        println!("Skipped {} (already exists)", skipped_count);
    }

    Ok(())
}

#[cfg(windows)]
fn create_symlink(source: &Path, target: &Path) -> Result<(), String> {
    use std::os::windows::fs::{symlink_dir, symlink_file};

    if source.is_dir() {
        symlink_dir(source, target).map_err(|e| {
            format!(
                "Failed to create symlink: {}. Enable Developer Mode or run as Administrator",
                e
            )
        })
    } else {
        symlink_file(source, target).map_err(|e| {
            format!(
                "Failed to create symlink: {}. Enable Developer Mode or run as Administrator",
                e
            )
        })
    }
}

#[cfg(not(windows))]
fn create_symlink(source: &Path, target: &Path) -> Result<(), String> {
    use std::os::unix::fs::symlink;
    symlink(source, target).map_err(|e| format!("Failed to create symlink: {}", e))
}

fn cmd_list() -> Result<(), String> {
    let registry = load_registry();

    if registry.links.is_empty() {
        println!("No tracked symlinks");
        return Ok(());
    }

    for (i, link) in registry.links.iter().enumerate() {
        let target_path = Path::new(&link.target);

        let (exists, reachable) = check_symlink_status(target_path);

        let status = if !exists {
            "✗ missing".to_string()
        } else if !reachable {
            "✗ broken".to_string()
        } else {
            "✓".to_string()
        };

        println!("[{}]  {}", i + 1, link.source);
        println!("         → {}  {}", link.target, status);
    }

    Ok(())
}

fn cmd_remove(number: usize) -> Result<(), String> {
    let mut registry = load_registry();

    if number == 0 || number > registry.links.len() {
        return Err("invalid link number".to_string());
    }

    let link = &registry.links[number - 1];
    let target_path = Path::new(&link.target);

    print!("Remove symlink {}? [y/N] ", link.target);
    std::io::stdout()
        .flush()
        .map_err(|e| format!("flush failed: {}", e))?;

    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .map_err(|e| format!("read failed: {}", e))?;

    if !input.trim().eq_ignore_ascii_case("y") {
        println!("Aborted.");
        return Ok(());
    }

    if target_path.exists() {
        if fs::symlink_metadata(target_path)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            fs::remove_file(target_path).map_err(|e| format!("Failed to remove symlink: {}", e))?;
        }
    }

    registry.links.remove(number - 1);
    save_registry(&registry)?;

    println!("Removed.");

    Ok(())
}

fn show_help() {
    println!("li — symlink manager");
    println!();
    println!("Usage:");
    println!("li <source> <target>   Create symlink(s) from source into target");
    println!("  li list                List all tracked symlinks");
    println!("  li remove <number>     Remove a tracked symlink by number");
    println!();
    println!("Notes:");
    println!("  - Requires Developer Mode or Administrator privileges on Windows");
    println!(
        "  - Source folder contents are linked individually into target (not the folder itself)"
    );
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::List) => {
            if let Err(e) = cmd_list() {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Some(Commands::Remove { number }) => {
            if let Err(e) = cmd_remove(*number) {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
        Some(Commands::Link { .. }) | None => {
            if let (Some(source), Some(target)) = (&cli.source, &cli.target) {
                if let Err(e) = cmd_link(source, target) {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            } else {
                show_help();
            }
        }
    }
}
