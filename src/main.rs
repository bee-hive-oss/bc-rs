//! Faithful Rust port of GNU bc 1.08.2.
//!
//! This stub handles `--help` and `--version` only. Later commits fill in
//! option parsing and the rest of the tool.

use std::io::{self, Write};

/// The command line. A byte that is not UTF-8 is no reason to panic.
fn arguments() -> impl Iterator<Item = String> {
    std::env::args_os().map(|arg| arg.to_string_lossy().into_owned())
}

fn program_name() -> String {
    arguments().next().unwrap_or_else(|| "bc".to_string())
}

/// Writes `text` and returns the exit status. `print!` would panic on a full
/// disk or a closed pipe.
fn write_text(text: &str, out: &mut dyn Write) -> i32 {
    match out.write_all(text.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => 0,
        Err(err) => {
            eprintln!("bc: write error: {err}");
            1
        }
    }
}

fn version_text() -> &'static str {
    include_str!("version.txt")
}

fn help_text() -> &'static str {
    include_str!("help.txt")
}

fn main() {
    let args: Vec<String> = arguments().collect();
    let prog = program_name();
    let options = || args.iter().take_while(|a| *a != "--");
    if options().any(|a| a == "--help" || a == "-h") {
        std::process::exit(write_text(help_text(), &mut io::stdout()));
    }
    if options().any(|a| a == "--version" || a == "-v") {
        std::process::exit(write_text(version_text(), &mut io::stdout()));
    }
    // Not yet a full implementation. Exit 2 so the official suite records a
    // failure rather than a false pass.
    let name = std::path::Path::new(&prog)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("bc");
    if args.len() > 1 {
        eprintln!("{name}: Try '{name} --help' for more information.");
        std::process::exit(2);
    }
    std::process::exit(2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_matches_bc_1_08_2() {
        let text = version_text();
        assert!(text.contains("bc 1.08.2"));
        assert!(text.contains("Free Software Foundation"));
    }

    #[test]
    fn failed_write_is_an_exit_status_and_not_a_panic() {
        assert_eq!(write_text("abc", &mut Vec::new()), 0);
        // Room for two bytes only.
        assert_eq!(write_text("abc", &mut &mut [0u8; 2][..]), 1);
    }

    #[test]
    fn help_lists_expected_flags_and_bug_address() {
        let body = help_text();
        assert!(body.contains("--mathlib"));
        assert!(body.contains("bug-bc@gnu.org"));
    }
}
