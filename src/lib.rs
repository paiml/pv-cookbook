//! Turns one creative file (a style, a set of prompts, a storyboard, some frames, an edit) into facts.
//!
//! Facts are N-Triples. This crate only measures. It never says pass or fail: `pv shape-validate` does that,
//! from the rules in each recipe's `shapes.yaml`. Same input, same bytes out.

mod beat;
pub mod entity_plugin;
mod input;
mod look;
mod nt;
mod ports;
mod story;
mod style;
pub mod style_bench;
mod text;

use std::path::Path;

use input::Input;
use nt::Facts;

/// The facts of `file` for `recipe`, with an optional JSON Merge Patch applied first.
///
/// # Errors
/// Any input that cannot be read in full: there is no partial graph.
pub fn facts(recipe: &str, file: &Path, patch: Option<&Path>) -> Result<String, String> {
    let input = Input::load(file, patch)?;
    let mut out = Facts::default();
    match recipe {
        "01-style-lock" => style::facts(&input, &mut out)?,
        "02-model-ports" => ports::facts(&input, &mut out)?,
        "03-continuity" => story::facts(&input, &mut out)?,
        "04-look-check" => look::facts(&input, &mut out)?,
        "05-beat-edit" => beat::facts(&input, &mut out)?,
        other => return Err(format!("no recipe named `{other}`")),
    }
    Ok(out.to_string())
}
