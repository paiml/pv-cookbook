//! Finding phrases in prose, and the style anchors built on that.

use serde_json::Value;

use crate::input::{list, text, texts};

/// One thing the style must always say, with every wording that counts as saying it.
pub struct Anchor {
    pub id: String,
    wordings: Vec<String>,
}

/// Lower case, one space between words, curly quotes made straight.
fn normal(s: &str) -> String {
    let s = s.replace(['\u{2018}', '\u{2019}'], "'");
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Is `phrase` in `prose` as whole words?
pub fn says(prose: &str, phrase: &str) -> bool {
    let (prose, phrase) = (normal(prose), normal(phrase));
    let edge = |c: Option<char>| !c.is_some_and(char::is_alphanumeric);
    !phrase.is_empty()
        && prose.match_indices(&phrase).any(|(at, hit)| {
            edge(prose[..at].chars().next_back()) && edge(prose[at + hit.len()..].chars().next())
        })
}

/// Read `[{"id": …, "any_of": […]}]` at `pointer`.
pub fn anchors(v: &Value, pointer: &str) -> Result<Vec<Anchor>, String> {
    let read = |a: &Value| {
        let id = text(a, "/id")?.to_string();
        let wordings: Vec<String> = texts(a, "/any_of")?.into_iter().map(Into::into).collect();
        if wordings.iter().all(|w| w.trim().is_empty()) {
            return Err(format!("anchor `{id}` has no wording"));
        }
        Ok(Anchor { id, wordings })
    };
    let found: Vec<Anchor> = list(v, pointer)?
        .iter()
        .map(read)
        .collect::<Result<_, _>>()?;
    if found.is_empty() {
        return Err(format!("`{pointer}` is empty"));
    }
    Ok(found)
}

impl Anchor {
    pub fn said_in(&self, prose: &str) -> bool {
        self.wordings.iter().any(|w| says(prose, w))
    }
    /// Would following this anchor make a prompt say `word`?
    pub fn asks_for(&self, word: &str) -> bool {
        self.wordings.iter().any(|w| says(w, word))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phrases_match_whole_words_across_lines() {
        assert!(says("Deep  GOLDEN\nhour light.", "golden hour"));
        assert!(says("the surfer\u{2019}s back", "surfer's"));
        assert!(!says("neonatal ward", "neon"));
        assert!(!says("anything", "  "));
    }
}
