//! `facts <recipe> <input.json> [--patch <patch.json>]`: print the facts. Exit 2 if the input cannot be read.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (recipe, file, patch) = match words.as_slice() {
        [recipe, file] => (recipe, file, None),
        [recipe, file, "--patch", patch] => (recipe, file, Some(Path::new(*patch))),
        _ => {
            eprintln!("usage: facts <recipe> <input.json> [--patch <patch.json>]");
            return ExitCode::from(2);
        }
    };
    match pv_cookbook::facts(recipe, Path::new(file), patch) {
        Ok(nt) => {
            print!("{nt}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
