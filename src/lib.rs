//! `nepdate`: the Bikram Sambat calendar on the command line. See docs/design.md.
//!
//! The binary in `main.rs` only calls [`main`]. Commands live in `commands/`, the answers they
//! compute in `ops`, and how answers are printed in `output` and `render`.

mod cli;
mod commands;
mod error;
mod ics;
mod input;
mod mcp;
mod model;
mod ops;
mod output;
mod render;

use std::io;
use std::process::ExitCode;

use clap::{CommandFactory, Parser};

use crate::cli::{Cli, Command};
use crate::error::CliError;
use crate::output::{Output, report};

/// Parses the arguments, runs the command and returns its exit code (docs/design.md).
pub fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = cli.global.json || cli.global.ndjson;
    match run(cli) {
        Ok(code) => ExitCode::from(code),
        // A closed pipe (`nepdate to-ad < big | head`) is a normal way to stop.
        Err(err) if err.code == error::BROKEN_PIPE => ExitCode::SUCCESS,
        Err(err) => {
            report(&err, json);
            ExitCode::from(err.exit)
        }
    }
}

fn run(cli: Cli) -> Result<u8, CliError> {
    let global = cli.global;
    let command = cli.command.unwrap_or(Command::Today);
    if let Command::Mcp = command {
        return mcp::serve(&mut io::stdin().lock(), &mut io::stdout().lock())
            .map(|()| 0)
            .map_err(|e| CliError::io(&e));
    }
    if let Command::Completions { shell } = command {
        clap_complete::generate(shell, &mut Cli::command(), "nepdate", &mut io::stdout());
        return Ok(0);
    }
    let mut out = Output::new(&global);
    let code = commands::dispatch(command, &global, &mut out)?;
    out.flush().map_err(|e| CliError::io(&e))?;
    Ok(code)
}
