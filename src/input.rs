//! Reading the input JSON. Every accessor names the field it could not read.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

pub struct Input {
    pub json: Value,
    dir: PathBuf,
}

impl Input {
    pub fn load(file: &Path, patch: Option<&Path>) -> Result<Self, String> {
        let mut json = read_json(file)?;
        if let Some(p) = patch {
            merge(&mut json, read_json(p)?);
        }
        let dir = file.parent().unwrap_or(Path::new(".")).to_path_buf();
        Ok(Self { json, dir })
    }
    /// A path written in the input, relative to the input file.
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
    pub fn bytes(&self, name: &str) -> Result<Vec<u8>, String> {
        let path = self.path(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }
}

pub fn read_json(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// JSON Merge Patch, RFC 7386.
fn merge(target: &mut Value, patch: Value) {
    let Value::Object(patch) = patch else {
        *target = patch;
        return;
    };
    if !target.is_object() {
        *target = Value::Object(Map::new());
    }
    if let Value::Object(map) = target {
        for (key, value) in patch {
            if value.is_null() {
                map.remove(&key);
            } else {
                merge(map.entry(key).or_insert(Value::Null), value);
            }
        }
    }
}

pub fn get<'a>(v: &'a Value, pointer: &str) -> Result<&'a Value, String> {
    v.pointer(pointer).ok_or(format!("missing `{pointer}`"))
}
pub fn text<'a>(v: &'a Value, pointer: &str) -> Result<&'a str, String> {
    get(v, pointer)?
        .as_str()
        .ok_or(format!("`{pointer}` is not text"))
}
pub fn int(v: &Value, pointer: &str) -> Result<i64, String> {
    get(v, pointer)?
        .as_i64()
        .ok_or(format!("`{pointer}` is not a whole number"))
}
pub fn list<'a>(v: &'a Value, pointer: &str) -> Result<&'a Vec<Value>, String> {
    get(v, pointer)?
        .as_array()
        .ok_or(format!("`{pointer}` is not a list"))
}
/// A map that must hold something: an empty one would leave nothing to judge.
pub fn map<'a>(v: &'a Value, pointer: &str) -> Result<&'a Map<String, Value>, String> {
    get(v, pointer)?
        .as_object()
        .filter(|m| !m.is_empty())
        .ok_or(format!("`{pointer}` is not a map with entries"))
}
pub fn texts<'a>(v: &'a Value, pointer: &str) -> Result<Vec<&'a str>, String> {
    list(v, pointer)?
        .iter()
        .map(|x| x.as_str().ok_or(format!("`{pointer}` holds a non-text")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn merge_patch_replaces_adds_and_removes() {
        let mut v = json!({"a": {"b": 1, "c": 2}, "d": [1, 2]});
        merge(
            &mut v,
            json!({"a": {"b": 9, "c": null}, "d": [3], "e": {"f": 1}}),
        );
        assert_eq!(v, json!({"a": {"b": 9}, "d": [3], "e": {"f": 1}}));
    }
}
