use clap::{CommandFactory, Parser};
use clap_complete::engine::{ArgValueCandidates, CompletionCandidate};
use clap_complete::env::CompleteEnv;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

#[derive(Parser)]
#[command(name = "goto")]
struct Cli {
    /// Save the current folder path
    #[arg(long)]
    save: bool,

    /// Saved folder name to jump to
    #[arg(add = ArgValueCandidates::new(get_saved_items))]
    name: Option<String>,
}

fn get_storage_path() -> PathBuf {
    let mut path = dirs::home_dir().expect("Could not find home directory");
    path.push(".goto_paths.json");
    path
}

fn load_data() -> BTreeMap<String, String> {
    let path = get_storage_path();
    let content = fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&content).unwrap_or_default()
}

fn get_saved_items() -> Vec<CompletionCandidate> {
    load_data()
        .into_keys()
        .map(CompletionCandidate::new)
        .collect()
}

fn main() {
    CompleteEnv::with_factory(Cli::command).complete();

    let cli = Cli::parse();

    if cli.save {
        let current_dir = env::current_dir().expect("Failed to get current directory");
        let folder_name = current_dir
            .file_name()
            .expect("Cannot save root directory")
            .to_string_lossy()
            .to_string();
        let full_path = current_dir.to_string_lossy().to_string();

        let mut data = load_data();
        data.insert(folder_name.clone(), full_path.clone());

        let json_output = serde_json::to_string_pretty(&data).expect("Failed to serialize JSON");
        fs::write(get_storage_path(), json_output).expect("Failed to write JSON file");

        // Print status to stderr so the Zsh wrapper knows not to `cd` into it
        eprintln!("Saved '{}' -> {}", folder_name, full_path);
    } else if let Some(name) = cli.name {
        let data = load_data();

        match data.get(&name) {
            // Print ONLY the path to stdout so Zsh can `cd` into it
            Some(full_path) => println!("{}", full_path),
            None => {
                eprintln!("goto: no saved path for '{}'", name);
                process::exit(1);
            }
        }
    } else {
        eprintln!("Usage: goto --save | goto <name>");
        process::exit(1);
    }
}