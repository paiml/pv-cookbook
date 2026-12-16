//! Runnable v0.79.0 PV-4 example: `EntityStyle` scaffold/validate + `pv-plugin-v1` JSON round-trip.

use pv_cookbook::entity_plugin::{
    handle_plugin_request, validate_entity_yaml, EntityStyle, PLUGIN_PROTOCOL_VERSION,
};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for style in [
        EntityStyle::KernelContract,
        EntityStyle::Dockerfile,
        EntityStyle::GitHubActions,
    ] {
        let yaml = style.scaffold_yaml("demo-v079");
        let rules = validate_entity_yaml(style, &yaml)?;
        let req = json!({ "protocol": PLUGIN_PROTOCOL_VERSION, "entity_style": style.slug(), "payload": yaml });
        let resp = handle_plugin_request(&req.to_string())?;
        println!(
            "style={:<10} rules={rules} response={}",
            style.slug(),
            resp.to_json()
        );
    }
    Ok(())
}
