use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "Jhilo", author, version, about)]
pub struct Cli {
    /// Run with specified dictionary file
    #[arg(short, long, value_name = "PATH")]
    pub dictionary: Option<String>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Search for a word in the dictionary
    #[command(short_flag = 's', long_flag = "search")]
    Search {
        search: String
    },

    /// Take a random word from the dictionary
    #[command(short_flag = 'r', long_flag = "random")]
    Random
}
