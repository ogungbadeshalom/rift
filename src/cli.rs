use std::path::PathBuf;

use clap::{Parser, Subcommand};

/// RIFT - high-performance file intelligence CLI.
#[derive(Parser, Debug)]
#[command(name = "rift", version, about = "High-performance file intelligence CLI", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Scan a directory and report storage usage.
    Scan {
        /// Directory to scan.
        path: PathBuf,
        /// Number of largest files to display.
        #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u32).range(1..=1000))]
        top: u32,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
        /// Suppress progress indicators.
        #[arg(long)]
        quiet: bool,
    },
    /// Find files with identical content.
    Duplicates {
        /// Directory to scan.
        path: PathBuf,
        /// Also show the largest files.
        #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(u32).range(0..=1000))]
        top: u32,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
        /// Suppress progress indicators.
        #[arg(long)]
        quiet: bool,
    },
    /// Show the largest files in descending order.
    Largest {
        /// Directory to scan.
        path: PathBuf,
        /// Number of files to display.
        #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u32).range(1..=1000))]
        top: u32,
        /// Emit machine-readable JSON.
        #[arg(long)]
        json: bool,
        /// Suppress progress indicators.
        #[arg(long)]
        quiet: bool,
    },
}

impl Cli {
    pub fn validate(&self) -> Result<(), String> {
        let (path, cmd) = match &self.command {
            Command::Scan { path, .. } => (path, "scan"),
            Command::Duplicates { path, .. } => (path, "duplicates"),
            Command::Largest { path, .. } => (path, "largest"),
        };
        if path.as_os_str().is_empty() {
            return Err(format!("{cmd}: path must not be empty"));
        }
        if !path.exists() {
            return Err(format!(
                "{cmd}: '{}' does not exist",
                path.display()
            ));
        }
        if !path.is_dir() {
            return Err(format!(
                "{cmd}: '{}' is not a directory",
                path.display()
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_validation_rejects_missing_path() {
        let cli = Cli {
            command: Command::Scan {
                path: PathBuf::from("Z:/definitely/not/here"),
                top: 5,
                json: false,
                quiet: true,
            },
        };
        assert!(cli.validate().is_err());
    }
}
