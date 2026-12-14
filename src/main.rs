#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! `sigmaos-theme` — CLI for SigmaOS theme management.
//!
//! # Usage
//! ```text
//! sigmaos-theme list
//! sigmaos-theme current
//! sigmaos-theme apply <name>
//! sigmaos-theme reset
//! ```
//!
//! Set `SIGMAOS_LOG=debug` for verbose tracing output.

use std::process::ExitCode;

use sigmaos_theme::ThemeManager;
use tracing_subscriber::EnvFilter;

fn main() -> ExitCode {
    // Initialise structured logging.  `SIGMAOS_LOG` overrides the default
    // level (warn).  Uses `SIGMAOS_LOG` as the env-filter var so the user
    // never has to know about `RUST_LOG`.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_env("SIGMAOS_LOG").unwrap_or_else(|_| EnvFilter::new("warn")),
        )
        .init();

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
        return ExitCode::FAILURE;
    }

    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sigmaos-theme: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut mgr = ThemeManager::new()?;

    match args[0].as_str() {
        "list" => {
            for theme in mgr.list() {
                println!(
                    "{:<20}  gtk={:<45}  icons={:<15}  cursor={}",
                    theme.name, theme.gtk_theme, theme.icon_theme, theme.cursor_theme
                );
            }
        }
        "current" => match mgr.current() {
            Some(name) => println!("{name}"),
            None => println!("(none)"),
        },
        "apply" => {
            let name = args.get(1).ok_or("apply requires a theme name")?;
            mgr.apply(name)?;
            println!("Applied theme: {name}");
        }
        "reset" => {
            mgr.reset()?;
            println!("Theme reset.");
        }
        other => {
            eprintln!("sigmaos-theme: unknown subcommand: {other}");
            usage();
            return Err("unknown subcommand".into());
        }
    }
    Ok(())
}

fn usage() {
    eprintln!("Usage: sigmaos-theme <list|current|apply <name>|reset>");
    eprintln!("       SIGMAOS_LOG=debug sigmaos-theme ...   (verbose logging)");
}
