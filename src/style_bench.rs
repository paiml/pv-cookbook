//! #8971 PV-4.2: Multi-style contract validation speed & diversity benchmark.

use std::time::Instant;

/// Five diverse natural-entity contract styles validated by `pv`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityStyle {
    KernelContract,
    Dockerfile,
    GitHubActions,
    CargoManifest,
    KubernetesPodSpec,
}

impl EntityStyle {
    pub const ALL: [Self; 5] = [
        Self::KernelContract,
        Self::Dockerfile,
        Self::GitHubActions,
        Self::CargoManifest,
        Self::KubernetesPodSpec,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::KernelContract => "kernel-contract",
            Self::Dockerfile => "dockerfile",
            Self::GitHubActions => "github-actions",
            Self::CargoManifest => "cargo-manifest",
            Self::KubernetesPodSpec => "kubernetes-pod-spec",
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
            Self::KubernetesPodSpec => ("apiVersion: v1\nkind: Pod\nrunAsNonRoot: true\n", "apiVersion: v1\nkind: Pod\nimage: x:latest\n"),
        }
    }
}

fn check_keys(doc: &str, name: &str, req: &[&str], ban: Option<&str>) -> Result<(), String> {
    if let Some(&k) = req.iter().find(|&&k| !doc.contains(k)) {
        return Err(format!("{name} missing `{k}`"));
    }
    if let Some(b) = ban.filter(|&b| doc.contains(b)) {
        return Err(format!("{name} forbids `{b}`"));
    }
    Ok(())
}

fn validate_dockerfile(doc: &str) -> Result<(), String> {
    let froms: Vec<&str> = doc
        .lines()
        .map(str::trim_start)
        .filter(|l| l.starts_with("FROM "))
        .collect();
    if froms.is_empty() {
        return Err("dockerfile missing FROM".into());
    }
    for fl in froms {
        if fl.contains(":latest") || !fl.contains("@sha256:") {
            return Err("dockerfile FROM must pin @sha256 digest".into());
        }
    }
    let last_user = doc
        .lines()
        .map(str::trim)
        .filter_map(|t| t.strip_prefix("USER ").map(str::trim))
        .next_back();
    let is_non_root = last_user.is_some_and(|spec| {
        let uid = spec.split(':').next().unwrap_or("").trim();
        !uid.is_empty() && !uid.eq_ignore_ascii_case("root") && uid != "0"
    });
    if !is_non_root {
        return Err("dockerfile requires non-root USER".into());
    }
    Ok(())
}

fn validate_k8s_pod(doc: &str) -> Result<(), String> {
    let active: Vec<&str> = doc
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter(|l| !l.is_empty())
        .collect();
    if !active.iter().any(|l| l.contains("apiVersion:")) {
        return Err("kubernetes-pod-spec missing `apiVersion:`".into());
    }
    if !active.iter().any(|l| l.contains("kind: Pod")) {
        return Err("kubernetes-pod-spec missing `kind: Pod`".into());
    }
    if active.iter().any(|l| l.contains(":latest")) {
        return Err("kubernetes-pod-spec forbids `:latest`".into());
    }
    if active.iter().any(|l| l.contains("runAsNonRoot: false")) {
        return Err("kubernetes-pod-spec forbids `runAsNonRoot: false`".into());
    }
    if !active.iter().any(|l| l.contains("runAsNonRoot: true")) {
        return Err("kubernetes-pod-spec missing `runAsNonRoot: true`".into());
    }
    Ok(())
}

fn validate_gha(doc: &str) -> Result<(), String> {
    check_keys(doc, "github-actions", &["on:", "permissions:"], None)?;
    for rhs in doc
        .lines()
        .filter_map(|l| l.split_once("uses:").map(|(_, r)| r.trim()))
    {
        let sha = rhs.rsplit_once('@').map_or("", |(_, r)| r);
        let is_hex = sha.len() == 40
            && sha
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !is_hex {
            return Err(format!("github-actions unpinned `uses: {rhs}`"));
        }
    }
    Ok(())
}

/// Fail-closed validator for each natural-entity style.
pub fn validate_style(style: EntityStyle, doc: &str) -> Result<(), String> {
    if doc.trim().is_empty() {
        return Err(format!("{}: empty document", style.as_str()));
    }
    let n = style.as_str();
    match style {
        EntityStyle::KernelContract => check_keys(
            doc,
            n,
            &["metadata:", "equations:", "falsification_tests:"],
            None,
        ),
        EntityStyle::CargoManifest => check_keys(
            doc,
            n,
            &["[package]", "name =", "edition =", "license ="],
            Some("\"*\""),
        ),
        EntityStyle::KubernetesPodSpec => validate_k8s_pod(doc),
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
