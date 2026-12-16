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

    // K8s YAML with runAsNonRoot: false + commented # runAsNonRoot: true must refuse.
    let k8s_comment = "apiVersion: v1\nkind: Pod\nrunAsNonRoot: false\n# runAsNonRoot: true\n";
    assert!(matches!(
        validate_style(EntityStyle::KubernetesPodSpec, k8s_comment),
        Err(ref m) if m.contains("runAsNonRoot")
    ));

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

    // K8s YAML with `kind: PodDisruptionBudget` (even with nested `  kind: Pod`) must refuse.
    let pdb = "apiVersion: policy/v1\nkind: PodDisruptionBudget\nspec:\n  kind: Pod\n  runAsNonRoot: true\n";
    assert!(matches!(
        validate_style(EntityStyle::KubernetesPodSpec, pdb),
        Err(ref m) if m.contains("kind: Pod")
    ));

    // Multi-document YAML stream smuggling `kind: Pod` after `---` must refuse.
    let multi_doc = "apiVersion: policy/v1\nkind: PodDisruptionBudget\n---\napiVersion: v1\nkind: Pod\nrunAsNonRoot: true\n";
    assert!(matches!(
        validate_style(EntityStyle::KubernetesPodSpec, multi_doc),
        Err(ref m) if m.contains("single-document")
    ));

    // Leading `---` single-document valid Pod must PASS.
    let leading_sep = "---\napiVersion: v1\nkind: Pod\nrunAsNonRoot: true\n";
    assert!(validate_style(EntityStyle::KubernetesPodSpec, leading_sep).is_ok());

    // Document-end `...` marker and inline `--- apiVersion: v1` marker must refuse.
    let doc_end = "apiVersion: v1\nkind: Pod\nrunAsNonRoot: true\n...\napiVersion: v1\nkind: Pod\n";
    assert!(matches!(
        validate_style(EntityStyle::KubernetesPodSpec, doc_end),
        Err(ref m) if m.contains("single-document")
    ));
    let inline_marker = "--- apiVersion: v1\nkind: Pod\nrunAsNonRoot: true\n";
    assert!(matches!(
        validate_style(EntityStyle::KubernetesPodSpec, inline_marker),
        Err(ref m) if m.contains("single-document")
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
