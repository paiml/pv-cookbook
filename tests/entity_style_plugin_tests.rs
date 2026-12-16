//! Verification tests for the v0.79.0 PV-4 EntityStyle & `pv-plugin-v1` recipe.

use pv_cookbook::entity_plugin::{
    handle_plugin_request, validate_entity_yaml, verify_plugin_response, EntityStyle,
    PluginResponse, PLUGIN_PROTOCOL_VERSION,
};
use serde_json::json;

#[test]
fn pv4_all_entity_styles_scaffold_and_validate() {
    for style in [
        EntityStyle::KernelContract,
        EntityStyle::Dockerfile,
        EntityStyle::GitHubActions,
    ] {
        let yaml = style.scaffold_yaml("sample");
        let checked = validate_entity_yaml(style, &yaml).expect("scaffold must validate");
        assert_eq!(checked, style.required_sections().len());
    }
}

#[test]
fn pv4_missing_required_section_fails_closed_naming_section() {
    let docker_bad = "metadata:\n  id: web\nbase_image:\n  - alpine:3.20\n";
    let err = validate_entity_yaml(EntityStyle::Dockerfile, docker_bad)
        .expect_err("missing security_invariants must fail");
    assert!(err.contains("security_invariants:"), "got: {err}");

    let gha_bad = "metadata:\n  id: ci\njobs:\n  - build\n";
    let err2 = validate_entity_yaml(EntityStyle::GitHubActions, gha_bad)
        .expect_err("missing permissions must fail");
    assert!(err2.contains("permissions:"), "got: {err2}");

    let gha_nested =
        "metadata:\n  id: ci\njobs:\n  build:\n    permissions:\n      contents: read\n";
    let err3 = validate_entity_yaml(EntityStyle::GitHubActions, gha_nested)
        .expect_err("job-nested permissions without top-level permissions must fail");
    assert!(err3.contains("permissions:"), "got: {err3}");

    let gha_indented_root =
        "  metadata:\n    id: ci\n  permissions:\n    contents: read\n  jobs:\n    build: {}\n";
    assert_eq!(
        validate_entity_yaml(EntityStyle::GitHubActions, gha_indented_root),
        Ok(3)
    );
}

#[test]
fn pv4_plugin_v1_round_trip_and_negative_controls() {
    let payload = EntityStyle::KernelContract.scaffold_yaml("rms-norm");
    let req = json!({
        "protocol": PLUGIN_PROTOCOL_VERSION,
        "entity_style": "kernel",
        "payload": payload,
    });
    let resp = handle_plugin_request(&req.to_string()).expect("valid plugin request");
    assert!(resp.ok);
    assert_eq!(resp.checked_rules, 3);
    assert!(resp.diagnostics.is_empty());

    // Failing entity returns ok=false with diagnostic naming the missing section.
    let bad_req = json!({
        "protocol": PLUGIN_PROTOCOL_VERSION,
        "entity_style": "dockerfile",
        "payload": "metadata:\n  id: broken\n",
    });
    let bad_resp = handle_plugin_request(&bad_req.to_string()).expect("structured failure");
    assert!(!bad_resp.ok);
    assert!(bad_resp.diagnostics[0].contains("base_image:"));

    // Wrong protocol version is refused.
    let wrong_proto = json!({
        "protocol": "pv-plugin-v999",
        "entity_style": "kernel",
        "payload": "metadata:\n",
    });
    assert!(handle_plugin_request(&wrong_proto.to_string()).is_err());

    // Anti-vacuity: ok=true with checked_rules=0 is refused.
    let vacuous = PluginResponse {
        protocol: PLUGIN_PROTOCOL_VERSION.to_string(),
        ok: true,
        checked_rules: 0,
        diagnostics: Vec::new(),
    };
    let err = verify_plugin_response(&vacuous).expect_err("vacuous response must be refused");
    assert!(err.contains("vacuous"));
}
