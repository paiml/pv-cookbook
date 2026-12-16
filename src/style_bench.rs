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
    for (_, rhs) in doc.lines().filter_map(|l| l.split_once("uses:")) {
        let sha = rhs.trim().rsplit_once('@').map_or("", |(_, r)| r);
        if sha.len() != 40 || !sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(format!("github-actions unpinned `uses: {}`", rhs.trim()));
        }
    }
    Ok(())
}
fn is_num(p: &str) -> bool {
    !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && (p.len() == 1 || !p.starts_with('0'))
}
fn is_id(p: &str) -> bool {
    !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
fn is_semver(s: &str) -> bool {
    let (mp, bld) = s.split_once('+').map_or((s, None), |(a, b)| (a, Some(b)));
    let (core, pre) = mp.split_once('-').map_or((mp, None), |(a, b)| (a, Some(b)));
    let pre_ok = |x: &str| is_id(x) && (!x.bytes().all(|b| b.is_ascii_digit()) || is_num(x));
    core.split('.').count() == 3
        && core.split('.').all(is_num)
        && pre.is_none_or(|p| p.split('.').all(pre_ok))
        && bld.is_none_or(|b| b.split('.').all(is_id))
}
fn validate_dep_map(sec: &str, raw: &serde_json::Value) -> Result<(), String> {
    let deps = raw
        .as_object()
        .ok_or_else(|| format!("{sec} must be an object"))?;
    for (pkg, v) in deps {
        let s = v
            .as_str()
            .ok_or_else(|| format!("`{pkg}` must be a string"))?;
        if !is_semver(s) {
            return Err(format!("unpinned dependency `{pkg}`"));
        }
    }
    Ok(())
}
fn validate_json_pkg(doc: &str) -> Result<(), String> {
    use serde_json::Value;
    let val: Value = serde_json::from_str(doc).map_err(|e| format!("invalid JSON: {e}"))?;
    let obj = val.as_object().ok_or("root must be a JSON object")?;
    for k in ["name", "version", "license"] {
        let s = obj.get(k).and_then(Value::as_str).unwrap_or("");
        if s.trim().is_empty() {
            return Err(format!("missing `{k}`"));
        }
    }
    for sec in ["dependencies", "devDependencies"] {
        if let Some(raw) = obj.get(sec) {
            validate_dep_map(sec, raw)?;
        }
    }
    Ok(())
}
pub fn validate_style(style: EntityStyle, doc: &str) -> Result<(), String> {
    const KC: &[&str] = &["metadata:", "equations:", "falsification_tests:"];
    const CM: &[&str] = &["[package]", "name =", "edition =", "license ="];
    let n = style.as_str();
    if doc.trim().is_empty() {
        return Err(format!("{n}: empty document"));
    }
    match style {
        EntityStyle::KernelContract => check_keys(doc, n, KC, &[]),
        EntityStyle::CargoManifest => check_keys(doc, n, CM, &["\"*\""]),
        EntityStyle::JsonPackageManifest => validate_json_pkg(doc),
        EntityStyle::Dockerfile => validate_dockerfile(doc),
        EntityStyle::GitHubActions => validate_gha(doc),
    }
}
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
        samples.sort_by(f64::total_cmp);
        rows.push(StyleBenchRow {
            style,
            iterations,
            valid_passed,
            invalid_refused: usize::from(validate_style(style, invalid).is_err()),
            contracts_per_sec: (iterations as f64) / t_all.elapsed().as_secs_f64().max(1e-9),
            p50_us: samples[samples.len() / 2],
            p99_us: samples[(samples.len() * 99) / 100],
        });
    }
    Ok(rows)
}
