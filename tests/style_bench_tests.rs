//! Integration tests for PV-4.2 multi-style diversity & speed benchmark.

use pv_cookbook::style_bench::{run_style_benchmark, validate_style, EntityStyle};

#[test]
fn pv4_all_five_valid_fixtures_pass() {
    for style in EntityStyle::ALL {
        let (valid, _) = style.fixtures();
        assert!(
            validate_style(style, valid).is_ok(),
            "valid fixture failed for {}",
            style.as_str()
        );
    }
}

#[test]
fn pv4_all_five_invalid_fixtures_refuse_fail_closed() {
    for style in EntityStyle::ALL {
        let (_, invalid) = style.fixtures();
        assert!(
            validate_style(style, invalid).is_err(),
            "invalid fixture should refuse for {}",
            style.as_str()
        );
    }
}

#[test]
fn pv4_empty_documents_refuse_for_every_style() {
    for style in EntityStyle::ALL {
        let res = validate_style(style, "   \n\t  ");
        assert!(res.is_err());
        if let Err(msg) = res {
            assert!(msg.contains("empty"));
        }
    }
}

#[test]
fn pv4_specific_refusals_name_root_cause() {
    let df = validate_style(EntityStyle::Dockerfile, "FROM ubuntu:latest\nUSER app\n");
    assert!(matches!(df, Err(ref m) if m.contains("@sha256")));

    let gha = validate_style(
        EntityStyle::GitHubActions,
        "on: push\npermissions:\n  contents: read\nsteps:\n  - uses: actions/checkout@main\n",
    );
    assert!(matches!(gha, Err(ref m) if m.contains("unpinned")));

    let kc = validate_style(
        EntityStyle::KernelContract,
        "metadata:\n  id: x\nequations:\n",
    );
    assert!(matches!(kc, Err(ref m) if m.contains("falsification_tests")));
}

#[test]
fn pv4_benchmark_produces_positive_finite_throughput_and_refuses_zero_iters() {
    assert!(run_style_benchmark(0).is_err());
    let rows = match run_style_benchmark(200) {
        Ok(r) => r,
        Err(e) => {
            assert!(e.is_empty(), "benchmark failed: {e}");
            return;
        }
    };
    assert_eq!(rows.len(), EntityStyle::ALL.len());
    for row in rows {
        assert_eq!(row.valid_passed, 200);
        assert_eq!(row.invalid_refused, 1);
        assert!(row.contracts_per_sec.is_finite() && row.contracts_per_sec > 0.0);
        assert!(row.p50_us.is_finite() && row.p50_us >= 0.0);
        assert!(row.p99_us.is_finite() && row.p99_us >= row.p50_us);
    }
}
