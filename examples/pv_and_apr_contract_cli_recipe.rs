//! Side-by-side `pv` and `apr contract` CLI workflow recipes
//! (`validate`, `lint`, `audit`, `status`, `scaffold`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CliParityRow {
    verb: &'static str,
    pv_cmd: &'static str,
    apr_cmd: &'static str,
    purpose: &'static str,
}

const WORKFLOW_ROWS: [CliParityRow; 5] = [
    CliParityRow {
        verb: "validate",
        pv_cmd: "pv validate contracts/cookbook-gate-v1.yaml",
        apr_cmd: "apr contract validate contracts/cookbook-gate-v1.yaml",
        purpose: "Schema + equation + falsification structural validation",
    },
    CliParityRow {
        verb: "lint",
        pv_cmd: "pv lint contracts/ --gate ont-consistency",
        apr_cmd: "apr contract lint contracts/ --gate ont-consistency",
        purpose: "Multi-gate corpus linting and ontology consistency witness check",
    },
    CliParityRow {
        verb: "audit",
        pv_cmd: "pv audit contracts/cookbook-gate-v1.yaml",
        apr_cmd: "apr contract audit contracts/cookbook-gate-v1.yaml",
        purpose: "Traceability audit from YAML obligations to code & tests",
    },
    CliParityRow {
        verb: "status",
        pv_cmd: "pv status contracts/",
        apr_cmd: "apr contract status contracts/",
        purpose: "Summary of contract proof levels, bindings, and gaps",
    },
    CliParityRow {
        verb: "scaffold",
        pv_cmd: "pv scaffold contracts/cookbook-gate-v1.yaml",
        apr_cmd: "apr contract scaffold contracts/cookbook-gate-v1.yaml",
        purpose: "Generate Rust trait & falsification test stubs from YAML",
    },
];

fn verify_cli_parity(rows: &[CliParityRow]) -> Result<usize, String> {
    if rows.len() < 5 {
        return Err("expected all 5 core CLI verbs".into());
    }
    for row in rows {
        let want_pv = format!("pv {}", row.verb);
        let want_apr = format!("apr contract {}", row.verb);
        if !row.pv_cmd.starts_with(&want_pv) || !row.apr_cmd.starts_with(&want_apr) {
            return Err(format!("CLI parity mismatch for verb `{}`", row.verb));
        }
    }
    Ok(rows.len())
}

fn main() -> Result<(), String> {
    let n = verify_cli_parity(&WORKFLOW_ROWS)?;
    println!("| Verb | `pv` CLI | `apr contract` CLI | Purpose |");
    println!("|---|---|---|---|");
    for r in &WORKFLOW_ROWS {
        println!(
            "| `{}` | `{}` | `{}` | {} |",
            r.verb, r.pv_cmd, r.apr_cmd, r.purpose
        );
    }
    println!("pv_and_apr_contract_cli_recipe PASS ({n}/5 verbs verified)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_cli_verbs_match_pv_and_apr_contract_surface() {
        assert_eq!(verify_cli_parity(&WORKFLOW_ROWS), Ok(5));
    }

    #[test]
    fn mismatched_cli_verb_fails_closed() {
        let mut bad = WORKFLOW_ROWS;
        bad[0].apr_cmd = "apr wrong-subcmd validate contracts/cookbook-gate-v1.yaml";
        assert!(verify_cli_parity(&bad).is_err());
    }
}
