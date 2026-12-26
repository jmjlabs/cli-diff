use std::fs;
use std::process::ExitCode;

use clap::Parser;
use cli_diff::{diff_lines, format_compact, format_unified, has_differences};

#[derive(Parser, Debug)]
#[command(
    name = "cli-diff",
    version,
    about = "Compare two files line by line using LCS"
)]
struct Cli {
    /// Output unified diff format (default)
    #[arg(short = 'u', long = "unified")]
    unified: bool,

    /// Output compact (< / >) changed lines only
    #[arg(short = 'c', long = "compact")]
    compact: bool,

    /// Original file path
    file1: String,

    /// Modified file path
    file2: String,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let text1 = match fs::read_to_string(&cli.file1) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("cli-diff: {}: {err}", cli.file1);
            return ExitCode::from(2);
        }
    };
    let text2 = match fs::read_to_string(&cli.file2) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("cli-diff: {}: {err}", cli.file2);
            return ExitCode::from(2);
        }
    };

    let lines1: Vec<&str> = text1.lines().collect();
    let lines2: Vec<&str> = text2.lines().collect();
    let ops = diff_lines(&lines1, &lines2);

    if !has_differences(&ops) {
        return ExitCode::SUCCESS;
    }

    let rendered = if cli.compact && !cli.unified {
        format_compact(&ops)
    } else {
        format_unified(&cli.file1, &cli.file2, &ops)
    };
    print!("{rendered}");

    // POSIX diff returns 1 when differences are found.
    ExitCode::FAILURE
}
