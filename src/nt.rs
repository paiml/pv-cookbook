//! A sorted set of N-Triples. Names such as `style:Style` expand the way pv expands them in `shapes.yaml`.

use std::collections::BTreeSet;
use std::fmt;

const BASE: &str = "https://ont.paiml.dev/v1alpha1/";
const XSD: &str = "http://www.w3.org/2001/XMLSchema#";
const TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";

#[derive(Default)]
pub struct Facts(BTreeSet<String>);

impl fmt::Display for Facts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|line| writeln!(f, "{line}"))
    }
}

fn iri(name: &str) -> String {
    let path = name.replacen(':', "/", 1);
    let safe: String = path
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect();
    format!("<{BASE}{safe}>")
}

fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out
}

impl Facts {
    pub fn is_a(&mut self, subject: &str, class: &str) {
        self.0
            .insert(format!("{} <{TYPE}> {} .", iri(subject), iri(class)));
    }
    pub fn link(&mut self, subject: &str, predicate: &str, object: &str) {
        let line = format!("{} {} {} .", iri(subject), iri(predicate), iri(object));
        self.0.insert(line);
    }
    pub fn text(&mut self, subject: &str, predicate: &str, value: &str) {
        self.literal(subject, predicate, &escape(value), "string");
    }
    pub fn int(&mut self, subject: &str, predicate: &str, value: i128) {
        self.literal(subject, predicate, &value.to_string(), "integer");
    }
    pub fn count(&mut self, subject: &str, predicate: &str, value: usize) {
        self.literal(subject, predicate, &value.to_string(), "integer");
    }
    pub fn decimal(&mut self, subject: &str, predicate: &str, value: f64) {
        self.literal(subject, predicate, &format!("{value:.4}"), "decimal");
    }
    pub fn flag(&mut self, subject: &str, predicate: &str, value: bool) {
        self.literal(subject, predicate, &value.to_string(), "boolean");
    }
    fn literal(&mut self, subject: &str, predicate: &str, value: &str, datatype: &str) {
        self.0.insert(format!(
            "{} {} \"{value}\"^^<{XSD}{datatype}> .",
            iri(subject),
            iri(predicate)
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_escaped_and_lines_are_sorted_once() {
        let mut f = Facts::default();
        f.text("b:2 x", "p:q", "say \"hi\"\n\u{1}");
        f.is_a("a:1", "p:C");
        f.is_a("a:1", "p:C");
        let text = f.to_string();
        assert_eq!(text.lines().count(), 2);
        assert!(text.starts_with("<https://ont.paiml.dev/v1alpha1/a/1>"));
        assert!(text.contains("b/2%20x> "), "{text}");
        assert!(text.contains(r#""say \"hi\"\n\u0001"^^"#), "{text}");
    }
}
