//! `terminology`: report terminology inconsistencies in one locale's catalogs.
//!
//! ```text
//! terminology [LOCALE]
//! ```
//!
//! LOCALE defaults to `fa`. Findings go to stdout as JSONL (the schema of
//! `docs/fa-review/fa-improvements.jsonl`); the summary goes to stderr, so stdout stays
//! machine-readable. It is a report, so findings do not fail the run.
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unimplemented,
    clippy::todo,
    clippy::unreachable
)]

use std::process::ExitCode;

use craft_i18n_tests::terminology;

const USAGE: &str =
    "usage: terminology [LOCALE]  (default fa; findings as JSONL on stdout, summary on stderr)";

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match run(&argv) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("terminology: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(argv: &[String]) -> Result<(), String> {
    let locale = match argv {
        [] => "fa".to_owned(),
        [one] if !one.starts_with('-') => one.clone(),
        _ => return Err(USAGE.into()),
    };
    let report = terminology::check(&craft_i18n_tests::repo_root(), &locale)?;
    print!("{}", report.jsonl().map_err(|e| e.to_string())?);
    eprintln!("{}", report.summary());
    Ok(())
}
