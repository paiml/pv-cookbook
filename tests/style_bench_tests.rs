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

    // Multi-stage Dockerfile with unpinned final FROM must refuse.
    let multi = "FROM rust@sha256:0123456789abcdef AS build\nFROM debian:latest\nUSER app\n";
    assert!(matches!(
        validate_style(EntityStyle::Dockerfile, multi),
        Err(ref m) if m.contains("@sha256")
    ));

    // USER 0:0 and USER root:root must refuse as root.
    for root_user in ["USER 0:0", "USER root:root", "USER 0"] {
        let df_root = format!("FROM debian@sha256:0123456789abcdef\n{root_user}\n");
        assert!(
            matches!(
                validate_style(EntityStyle::Dockerfile, &df_root),
                Err(ref m) if m.contains("non-root")
            ),
            "must refuse {root_user}"
        );
    }

    // JsonPackageManifest: malformed JSON, non-object JSON, missing license, and unpinned deps must refuse.
    assert!(matches!(
        validate_style(EntityStyle::JsonPackageManifest, "{not json"),
        Err(ref m) if m.contains("invalid JSON")
    ));
    assert!(matches!(
        validate_style(EntityStyle::JsonPackageManifest, r#"["array"]"#),
        Err(ref m) if m.contains("JSON object")
    ));
    assert!(matches!(
        validate_style(EntityStyle::JsonPackageManifest, r#"{"name":"app","version":"1.0.0"}"#),
        Err(ref m) if m.contains("license")
    ));
    assert!(matches!(
        validate_style(
            EntityStyle::JsonPackageManifest,
            r#"{"name":"app","version":"1.0.0","license":"MIT","devDependencies":{"tool":"*"}}"#
        ),
        Err(ref m) if m.contains("unpinned dependency")
    ));
    assert!(matches!(
        validate_style(
            EntityStyle::JsonPackageManifest,
            r#"{"name":"app","version":"1.0.0","license":"MIT","dependencies":"lib@*"}"#
        ),
        Err(ref m) if m.contains("must be an object")
    ));
    assert!(matches!(
        validate_style(
            EntityStyle::JsonPackageManifest,
            r#"{"name":"app","version":"1.0.0","license":"MIT","dependencies":{"lib":null}}"#
        ),
        Err(ref m) if m.contains("must be a string")
    ));
    for bad_ver in [
        "^1.2.3", "1.x", "1", "1.X", "01.2.3", "00.0.0", "1.02.3", "1.2.3-01",
    ] {
        let doc = format!(
            r#"{{"name":"app","version":"1.0.0","license":"MIT","dependencies":{{"lib":"{bad_ver}"}}}}"#
        );
        assert!(
            matches!(
                validate_style(EntityStyle::JsonPackageManifest, &doc),
                Err(ref m) if m.contains("unpinned dependency")
            ),
            "must refuse unpinned version {bad_ver}"
        );
    }

    // Lowercase `from debian:latest` must refuse.
    assert!(matches!(
        validate_style(EntityStyle::Dockerfile, "from debian:latest\nuser app\n"),
        Err(ref m) if m.contains("@sha256")
    ));

    // Multi-stage Dockerfile where USER app is only in builder stage (final stage is root) must refuse.
    let root_final = "FROM debian@sha256:0123456789abcdef AS build\nUSER app\nFROM debian@sha256:0123456789abcdef\n";
    assert!(matches!(
        validate_style(EntityStyle::Dockerfile, root_final),
        Err(ref m) if m.contains("non-root")
    ));

    // TAB-separated `FROM\tdebian:latest` and `USER\troot` must refuse.
    assert!(matches!(
        validate_style(EntityStyle::Dockerfile, "FROM\tdebian:latest\nUSER\tapp\n"),
        Err(ref m) if m.contains("@sha256")
    ));
    assert!(matches!(
        validate_style(EntityStyle::Dockerfile, "FROM\tdebian@sha256:0123456789abcdef\nUSER\troot\n"),
        Err(ref m) if m.contains("non-root")
    ));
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
