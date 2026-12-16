//! Runnable PV-4.2 multi-style diversity & validation speed benchmark.

use pv_cookbook::style_bench::run_style_benchmark;

fn main() -> Result<(), String> {
    for r in run_style_benchmark(1_000)? {
        let s = r.style.as_str();
        println!(
            "{s}: {:.0} c/s p50={:.3}us p99={:.3}us",
            r.contracts_per_sec, r.p50_us, r.p99_us
        );
    }
    Ok(())
}
