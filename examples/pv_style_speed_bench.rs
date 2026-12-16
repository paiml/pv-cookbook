//! Runnable PV-4.2 multi-style diversity & validation speed benchmark.

use pv_cookbook::style_bench::run_style_benchmark;

fn main() -> Result<(), String> {
    let rows = run_style_benchmark(1_000)?;
    println!("| Style | Iters | Valid | Refused | Contracts/sec | p50 (us) | p99 (us) |");
    for r in &rows {
        println!(
            "| {} | {} | {} | {} | {:.0} | {:.3} | {:.3} |",
            r.style.as_str(),
            r.iterations,
            r.valid_passed,
            r.invalid_refused,
            r.contracts_per_sec,
            r.p50_us,
            r.p99_us,
        );
    }
    Ok(())
}
