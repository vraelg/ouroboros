use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};

/// CLI/TUI and plaintext config tool for Antigravity frontier-model orchestrators.
#[derive(Debug, Parser)]
#[command(
    name = "ouroboros",
    version,
    about,
    args_conflicts_with_subcommands = true
)]
struct Cli {
    /// Generate auxiliary assets (man pages in sections 1, 5, and 7).
    #[arg(long, value_enum, value_name = "KIND")]
    generate: Option<GenerateKind>,

    /// Output directory for `--generate` artifacts (defaults to current directory).
    #[arg(long, value_name = "DIR", requires = "generate")]
    out_dir: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum GenerateKind {
    /// Generate UNIX man pages (ouroboros.1, orchestrator.toml.5, ouroboros-specialties.7).
    Man,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Scaffold a new orchestrator.toml via the interactive Blessed One Path wizard.
    Init {
        /// Target project directory or config path (defaults to current directory).
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
    },
    /// Edit an existing orchestrator.toml while preserving all comments and layout.
    Edit {
        /// Path to orchestrator.toml or its parent directory.
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
    },
    /// Validate an orchestrator.toml against the strict kebab-case schema and budgets.
    Validate {
        /// Path to orchestrator.toml or its parent directory.
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
    },
    /// Launch Antigravity with the configured orchestrator, or print a Desktop launch card.
    Launch {
        /// Path to project directory or orchestrator.toml.
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    run(Cli::parse())
}

fn run(cli: Cli) -> ExitCode {
    match (cli.generate, cli.command) {
        (Some(GenerateKind::Man), None) => {
            unimplemented_stub("--generate man", "T4", cli.out_dir.as_deref())
        }
        (None, Some(Command::Init { path })) => unimplemented_stub("init", "T2", path.as_deref()),
        (None, Some(Command::Edit { path })) => unimplemented_stub("edit", "T2", path.as_deref()),
        (None, Some(Command::Validate { path })) => {
            unimplemented_stub("validate", "T1", path.as_deref())
        }
        (None, Some(Command::Launch { path })) => {
            unimplemented_stub("launch", "T4", path.as_deref())
        }
        (None, None) => {
            if let Err(err) = Cli::command().print_help() {
                eprintln!("ouroboros: failed to print help: {err}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        (Some(_), Some(_)) => {
            eprintln!("ouroboros: `--generate` cannot be combined with a subcommand");
            ExitCode::FAILURE
        }
    }
}

fn unimplemented_stub(action: &str, task: &str, target: Option<&Path>) -> ExitCode {
    match target {
        Some(path) => eprintln!(
            "ouroboros: `{action}` (path: {}) is not implemented yet (scheduled for {task})",
            path.display()
        ),
        None => eprintln!("ouroboros: `{action}` is not implemented yet (scheduled for {task})"),
    }
    ExitCode::FAILURE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_cli() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_generate_man_with_optional_out_dir() {
        let cli = Cli::try_parse_from(["ouroboros", "--generate", "man", "--out-dir", "man"])
            .expect("valid --generate man invocation");
        assert_eq!(cli.generate, Some(GenerateKind::Man));
        assert_eq!(cli.out_dir, Some(PathBuf::from("man")));
        assert!(cli.command.is_none());
    }

    #[test]
    fn rejects_out_dir_without_generate() {
        assert!(Cli::try_parse_from(["ouroboros", "--out-dir", "man"]).is_err());
    }

    #[test]
    fn rejects_generate_combined_with_subcommand() {
        assert!(Cli::try_parse_from(["ouroboros", "--generate", "man", "init"]).is_err());
    }
}
