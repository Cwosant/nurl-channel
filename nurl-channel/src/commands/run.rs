//! run trait for commands

use eyre::Result;

use crate::cli::Cli;
use crate::manifest::Outcome;

/// trait for building commands
pub trait Run {
    fn run(&self, cli: &Cli) -> Result<Outcome<String>>;
}
