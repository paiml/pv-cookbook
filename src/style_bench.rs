//! #8971 PV-4.2: Multi-style contract validation speed & diversity benchmark.

use std::time::Instant;

/// Five diverse natural-entity contract styles validated by `pv`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityStyle {
    KernelContract,
    Dockerfile,
    GitHubActions,
    CargoManifest,
    JsonPackageManifest,
}

impl EntityStyle {
    pub const ALL: [Self; 5] = [
        Self::KernelContract,
        Self::Dockerfile,
        Self::GitHubActions,
        Self::CargoManifest,
        Self::JsonPackageManifest,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::KernelContract => "kernel-contract",
            Self::Dockerfile => "dockerfile",
            Self::GitHubActions => "github-actions",
            Self::CargoManifest => "cargo-manifest",
            Self::JsonPackageManifest => "json-package-manifest",
        }
    }

    /// Canonical `(valid, invalid)` fixture pair for this entity style.
    pub const fn fixtures(self) -> (&'static str, &'static str) {
        match self {
            Self::KernelContract => ("metadata:\nequations:\nfalsification_tests:\n", "metadata:\nequations:\n"),
            Self::Dockerfile => ("FROM debian@sha256:0123456789abcdef\nUSER app\n", "FROM debian:latest\nUSER root\n"),
            Self::GitHubActions => (
                "on: push\npermissions: read\nuses: actions/checkout@0123456789abcdef0123456789abcdef01234567\n",
                "on: push\npermissions: read\nuses: actions/checkout@main\n",
            ),
            Self::CargoManifest => ("[package]\nname =\nedition =\nlicense =\n", "[package]\nname =\nfoo = \"*\"\n"),
            Self::JsonPackageManifest => (
                r#"{"name":"app","version":"1.0.0","license":"MIT","dependencies":{"lib":"1.2.3"}}"#,
                r#"{"name":"app","version":"1.0.0","license":"MIT","dependencies":{"lib":"latest"}}"#,
            ),
        }
    }
}

fn check_keys(doc: &str, name: &str, req: &[&str], ban: &[&str]) -> Result<(), String> {
    if let Some(&k) = req.iter().find(|&&k| !doc.contains(k)) {
        return Err(format!("{name} missing `{k}`"));
    }
    if let Some(&b) = ban.iter().find(|&&b| doc.contains(b)) {
        return Err(format!("{name} forbids `{b}`"));
    }
    Ok(())
}

fn validate_dockerfile(doc: &str) -> Result<(), String> {
    let (mut has_from, mut last_user) = (false, None);
    for t in doc.lines().map(str::trim) {
        let mut it = t.split_whitespace();
        match it.next().unwrap_or("").to_ascii_uppercase().as_str() {
            "FROM" => {
                (has_from, last_user) = (true, None);
                let img = it.next().unwrap_or("").to_ascii_uppercase();
                if img.contains(":LATEST") || !img.contains("@SHA256:") {
                    return Err("dockerfile FROM must pin @sha256 digest".into());
                }
            }
            "USER" => last_user = it.next(),
            _ => {}
        }
    }
    if !has_from {
        return Err("dockerfile missing FROM".into());
    }
    let ok = last_user.is_some_and(|s| {
        let u = s.split(':').next().unwrap_or("");
        !u.is_empty() && !u.eq_ignore_ascii_case("root") && u != "0"
    });
    ok.then_some(())
        .ok_or_else(|| "dockerfile requires non-root USER".into())
}

fn validate_gha(doc: &str) -> Result<(), String> {
    check_keys(doc, "github-actions", &["on:", "permissions:"], &[])?;
    for rhs in doc
        .lines()
        .filter_map(|l| l.split_once("uses:").map(|(_, r)| r.trim()))
    {
        let sha = rhs.rsplit_once('@').map_or("", |(_, r)| r);
        if sha.len() != 40 || !sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(format!("github-actions unpinned `uses: {rhs}`"));
        }
    }
    Ok(())
}

fn validate_json_pkg(doc: &str) -> Result<(), String> {
    let val: serde_json::Value = serde_json::from_str(doc)
        .map_err(|e| format!("json-package-manifest invalid JSON: {e}"))?;
    let obj = val
        .as_object()
        .ok_or("json-package-manifest root must be a JSON object")?;
    for k in ["name", "version", "license"] {
        if !obj
            .get(k)
            .and_then(|v| v.as_str())
            .is_some_and(|s| !s.trim().is_empty())
        {
            return Err(format!("json-package-manifest missing `{k}`"));
        }
    }
    for sec in ["dependencies", "devDependencies"] {
        if let Some(deps) = obj.get(sec).and_then(|v| v.as_object()) {
            for (pkg, v) in deps {
                let bad = v
                    .as_str()
                    .is_some_and(|s| s.trim() == "*" || s.trim().eq_ignore_ascii_case("latest"));
                if bad {
                    return Err(format!("json-package-manifest unpinned dependency `{pkg}`"));
                }
            }
        }
    }
    Ok(())
}

/// Fail-closed validator for each natural-entity style.
pub fn validate_style(style: EntityStyle, doc: &str) -> Result<(), String> {
    let n = style.as_str();
    if doc.trim().is_empty() {
        return Err(format!("{n}: empty document"));
    }
    match style {
        EntityStyle::KernelContract => check_keys(
            doc,
            n,
            &["metadata:", "equations:", "falsification_tests:"],
            &[],
        ),
        EntityStyle::CargoManifest => check_keys(
            doc,
            n,
            &["[package]", "name =", "edition =", "license ="],
            &["\"*\""],
        ),
        EntityStyle::JsonPackageManifest => validate_json_pkg(doc),
        EntityStyle::Dockerfile => validate_dockerfile(doc),
        EntityStyle::GitHubActions => validate_gha(doc),
    }
}

/// Measured throughput & fail-closed refusal metrics for one entity style.
#[derive(Debug, Clone, PartialEq)]
pub struct StyleBenchRow {
    pub style: EntityStyle,
    pub iterations: usize,
    pub valid_passed: usize,
    pub invalid_refused: usize,
    pub contracts_per_sec: f64,
    pub p50_us: f64,
    pub p99_us: f64,
}

/// Benchmark all 5 natural-entity styles over `iterations` runs and verify fail-closed refusal.
pub fn run_style_benchmark(iterations: usize) -> Result<Vec<StyleBenchRow>, String> {
    if iterations == 0 {
        return Err("iterations must be >= 1".into());
    }
    let mut rows = Vec::with_capacity(EntityStyle::ALL.len());
    for style in EntityStyle::ALL {
        let (valid, invalid) = style.fixtures();
        let (mut samples, mut valid_passed, t_all) =
            (Vec::with_capacity(iterations), 0, Instant::now());
        for _ in 0..iterations {
            let t0 = Instant::now();
            valid_passed += usize::from(validate_style(style, valid).is_ok());
            samples.push(t0.elapsed().as_secs_f64() * 1_000_000.0);
        }
        let elapsed_s = t_all.elapsed().as_secs_f64().max(1e-9);
        samples.sort_by(f64::total_cmp);
        rows.push(StyleBenchRow {
            style,
            iterations,
            valid_passed,
            invalid_refused: usize::from(validate_style(style, invalid).is_err()),
            contracts_per_sec: (iterations as f64) / elapsed_s,
            p50_us: samples[samples.len() / 2],
            p99_us: samples[(samples.len() * 99) / 100],
        });
    }
    Ok(rows)
}
