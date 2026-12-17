//! Emits non-vacuous `CONTRACT_*` env vars so `#[provable_contracts_macros::contract]`
//! enforces preconditions and postconditions at compile and debug-test time.

fn main() {
    println!("cargo:rerun-if-changed=contracts/cookbook-gate-v1.yaml");
    println!("cargo:rustc-env=CONTRACT_BINDING_SOURCE=binding.yaml");
    println!("cargo:rustc-env=CONTRACT_COOKBOOK_NORM_V1_RMS_NORM=implemented");
    println!("cargo:rustc-env=CONTRACT_COOKBOOK_NORM_V1_RMS_NORM_PRE_COUNT=1");
    println!(
        "cargo:rustc-env=CONTRACT_COOKBOOK_NORM_V1_RMS_NORM_PRE_0=!x.is_empty() && eps.is_finite() && eps > 0.0"
    );
    println!("cargo:rustc-env=CONTRACT_COOKBOOK_NORM_V1_RMS_NORM_POST_COUNT=1");
    println!(
        "cargo:rustc-env=CONTRACT_COOKBOOK_NORM_V1_RMS_NORM_POST_0=ret.len() == x.len() && ret.iter().all(|v| v.is_finite())"
    );
}
