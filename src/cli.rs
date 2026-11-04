use std::path::PathBuf;
use clap::{Parser, Subcommand};

/// Représente les arguments en paramètres de ligne de commande
#[derive(Debug)]
#[derive(Parser)]
pub struct CliArguments {
    /// Commande à exécuter
    #[command(subcommand)]
    pub command: Option<Commands>,
}

impl CliArguments {
    pub fn new() -> CliArguments {
        CliArguments::parse()
    }
}

#[derive(Debug)]
#[derive(Subcommand)]
pub enum Commands {
    /// Commande pour lancer l'analyse
    Scan {
        /// Chemin où trouver les fichiers à analyser
        #[arg(long)]
        path: Option<PathBuf>,
    },
}
