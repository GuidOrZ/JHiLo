mod dictionary;
mod pitch;
mod cli;
mod display;
mod config;

use std::path::PathBuf;
use crate::{config::{Config, shellexpand}, dictionary::{get_random_word_from_text_file, get_words_from_text_file}, display::display};
use clap::Parser;
use cli::{Cli, Commands};

fn main() {
    let cli = Cli::parse();

    let mut config = match Config::load() {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Configuration error: failed to load config file: {}", err);
            std::process::exit(2);
        }
    };

    config.apply_cli_args(cli.dictionary);

    let dictionary_directory = match config.dictionary.source {
        None => {
            eprintln!(
                "Please set `source` under `[dictionary]` in your config file at `{}`, or use the `-d` flag.",
                Config::default_config_path()
                    .unwrap_or_else(|_| "NOT FOUND".into())
                    .display()
            );
            std::process::exit(2);
        }
        Some(ref path) => {
            path.clone()
        }
    };

    match cli.command {
        Some(Commands::Search { search }) => {
            let words = match get_words_from_text_file(&PathBuf::from(shellexpand(&dictionary_directory)), &search) {
                Err(e) => {
                    eprintln!("Error reading dictionary '{}': {}",
                        dictionary_directory,
                        e
                    );
                    std::process::exit(1);
                }
                Ok(words) if words.is_empty() => {
                    println!("No matches found for '{}'.",
                        search
                    );
                    return;
                }
                Ok(words) => words
            };

            for word in words {
                display(word, &config);
            }
        },
        Some(Commands::Random) | None => {
            let words = match get_random_word_from_text_file(&PathBuf::from(shellexpand(&dictionary_directory))) {
                Err(e) => {
                    eprintln!("Error reading dictionary '{}': {}",
                        dictionary_directory,
                        e
                    );
                    std::process::exit(1);
                }
                Ok(words) => words
            };

            for word in words {
                display(word, &config);
            }
        }
    }
}
