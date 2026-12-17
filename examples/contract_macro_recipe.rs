//! Runnable recipe for `#[provable_contracts_macros::contract]` (with `build.rs`
//! `CONTRACT_BINDING_SOURCE=binding.yaml`), plus standalone `#[requires]` and `#[ensures]`.

use provable_contracts_macros::{contract, ensures, requires};

#[contract("cookbook-norm-v1", equation = "rms_norm")]
fn rms_norm_checked(x: &[f32], eps: f32) -> Vec<f32> {
    let mean_sq = x.iter().map(|&v| f64::from(v) * f64::from(v)).sum::<f64>() / x.len() as f64;
    let inv_rms = 1.0 / (mean_sq + f64::from(eps)).sqrt();
    x.iter()
        .map(|&v| (f64::from(v) * inv_rms) as f32)
        .collect::<Vec<f32>>()
}

#[requires(scale.is_finite() && scale > 0.0)]
#[ensures(ret.is_finite() && ret >= 0.0)]
fn scaled_l1(x: &[f32], scale: f32) -> f32 {
    x.iter().map(|v| v.abs()).sum::<f32>() * scale
}

fn main() {
    let normed = rms_norm_checked(&[3.0, 4.0], 1e-6);
    let norm1 = scaled_l1(&normed, 1.0);
    println!("contract_macro_recipe PASS: normed={normed:?} l1={norm1:.4}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_rms_norm_and_requires_ensures_pass_valid_inputs() {
        let out = rms_norm_checked(&[3.0, 4.0], 1e-6);
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|v| v.is_finite()));
        assert!(scaled_l1(&out, 0.5) > 0.0);
    }

    #[test]
    #[should_panic(expected = "Pre-condition violated")]
    fn contract_macro_precondition_is_non_vacuous() {
        let _ = rms_norm_checked(&[], 1e-6);
    }

    #[test]
    #[should_panic]
    fn requires_macro_rejects_non_positive_scale() {
        let _ = scaled_l1(&[1.0, 2.0], 0.0);
    }
}
