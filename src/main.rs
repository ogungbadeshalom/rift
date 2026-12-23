use clap::Parser;

use rift_lib::cli::{Cli, Command};
use rift_lib::output;

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    if let Err(msg) = cli.validate() {
        eprintln!("error: {msg}");
        std::process::exit(2);
    }

    let (path, top, json, quiet, find_dups) = match &cli.command {
        Command::Scan { path, top, json, quiet } => (path, *top as usize, *json, *quiet, true),
        Command::Duplicates { path, top, json, quiet } => (path, *top as usize, *json, *quiet, true),
        Command::Largest { path, top, json, quiet } => (path, *top as usize, *json, *quiet, false),
    };

    let colors = !json && console::colors_enabled_stderr();
    let result = output::run_scan(path, top, find_dups, json, quiet)?;

    if json {
        output::print_json(&result)?;
    } else {
        match cli.command {
            Command::Duplicates { .. } => output::print_duplicates(&result, colors),
            _ => {
                output::print_scan_summary(&result, colors);
                if find_dups && !result.duplicate_groups.is_empty() {
                    output::print_duplicates(&result, colors);
                }
            }
        }
    }
    Ok(())
}
