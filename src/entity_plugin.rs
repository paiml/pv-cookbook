//! v0.79.0 PV-4 recipe: `EntityStyle` diversity (`KernelContract`, `Dockerfile`,
//! `GitHubActions`) and the `pv-plugin-v1` JSON-over-stdio plugin contract.

use serde_json::{json, Value};

/// Wire protocol identifier for external `pv` entity validators.
pub const PLUGIN_PROTOCOL_VERSION: &str = "pv-plugin-v1";

/// Built-in natural entity styles showcased in `pv` v0.79.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityStyle {
    KernelContract,
    Dockerfile,
    GitHubActions,
}

impl EntityStyle {
    /// Stable CLI slug for `--style <slug>`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::KernelContract => "kernel",
            Self::Dockerfile => "dockerfile",
            Self::GitHubActions => "workflow",
        }
    }

    /// Parse a style slug from a `pv-plugin-v1` request.
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        match slug.trim() {
            "kernel" => Some(Self::KernelContract),
            "dockerfile" => Some(Self::Dockerfile),
            "workflow" => Some(Self::GitHubActions),
            _ => None,
        }
    }

    /// Top-level YAML sections required for fail-closed validation.
    #[must_use]
    pub const fn required_sections(self) -> &'static [&'static str] {
        match self {
            Self::KernelContract => &["metadata:", "equations:", "falsification_tests:"],
            Self::Dockerfile => &["metadata:", "base_image:", "security_invariants:"],
            Self::GitHubActions => &["metadata:", "permissions:", "jobs:"],
        }
    }

    /// Generate a minimal valid contract scaffold for `name`.
    #[must_use]
    pub fn scaffold_yaml(self, name: &str) -> String {
        let mut out = format!("metadata:\n  id: {name}\n  style: {}\n", self.slug());
        for section in &self.required_sections()[1..] {
            out.push_str(&format!("{section}\n  - rule: verified-{name}\n"));
        }
        out
    }
}

/// Fail-closed validation of `yaml` against `style`'s required sections.
///
/// # Errors
/// Returns an error naming the missing required section or empty payload.
pub fn validate_entity_yaml(style: EntityStyle, yaml: &str) -> Result<usize, String> {
    let root_indent = yaml
        .lines()
        .filter(|l| {
            let t = l.trim();
            !t.is_empty() && !t.starts_with('#')
        })
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .ok_or_else(|| format!("{}: empty YAML payload", style.slug()))?;
    for section in style.required_sections() {
        let found = yaml.lines().any(|l| {
            let trimmed = l.trim_start();
            l.len() - trimmed.len() == root_indent && trimmed.starts_with(section)
        });
        if !found {
            return Err(format!(
                "{}: missing required section `{section}`",
                style.slug()
            ));
        }
    }
    Ok(style.required_sections().len())
}

/// Outcome returned by a `pv-plugin-v1` plugin over stdout JSON.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginResponse {
    pub protocol: String,
    pub ok: bool,
    pub checked_rules: usize,
    pub diagnostics: Vec<String>,
}

impl PluginResponse {
    /// Serialize into the canonical `pv-plugin-v1` stdout JSON envelope.
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({ "protocol": self.protocol, "ok": self.ok, "checked_rules": self.checked_rules, "diagnostics": self.diagnostics })
    }
}

/// Enforce `pv-plugin-v1` anti-vacuity: `ok == true` requires `checked_rules > 0`.
///
/// # Errors
/// Returns an error if the protocol differs or `ok == true` with zero checked rules.
pub fn verify_plugin_response(resp: &PluginResponse) -> Result<(), String> {
    if resp.protocol != PLUGIN_PROTOCOL_VERSION {
        return Err(format!("unsupported protocol `{}`", resp.protocol));
    }
    if resp.ok && resp.checked_rules == 0 {
        return Err("vacuous plugin response: ok=true with checked_rules=0".to_string());
    }
    Ok(())
}

/// Handle one `pv-plugin-v1` JSON request (as read from stdin) and produce a verified response.
///
/// # Errors
/// Returns an error on malformed JSON, wrong protocol version, or unknown `entity_style`.
pub fn handle_plugin_request(request_json: &str) -> Result<PluginResponse, String> {
    let val: Value =
        serde_json::from_str(request_json).map_err(|e| format!("invalid request JSON: {e}"))?;
    let field = |k: &str| {
        val.get(k)
            .and_then(Value::as_str)
            .ok_or_else(|| format!("missing `{k}` string"))
    };
    let protocol = field("protocol")?;
    if protocol != PLUGIN_PROTOCOL_VERSION {
        return Err(format!(
            "protocol mismatch: expected `{PLUGIN_PROTOCOL_VERSION}`, got `{protocol}`"
        ));
    }
    let slug = field("entity_style")?;
    let style =
        EntityStyle::from_slug(slug).ok_or_else(|| format!("unknown entity_style `{slug}`"))?;
    let resp = match validate_entity_yaml(style, field("payload")?) {
        Ok(checked_rules) => PluginResponse {
            protocol: PLUGIN_PROTOCOL_VERSION.into(),
            ok: true,
            checked_rules,
            diagnostics: Vec::new(),
        },
        Err(diag) => PluginResponse {
            protocol: PLUGIN_PROTOCOL_VERSION.into(),
            ok: false,
            checked_rules: style.required_sections().len(),
            diagnostics: vec![diag],
        },
    };
    verify_plugin_response(&resp)?;
    Ok(resp)
}
