//! PV-4.2 multi-style benchmark.
use pv_cookbook::style_bench::run_style_benchmark;

fn main() -> Result<(), String> {
    for r in run_style_benchmark(1_000)? {
        let (s, c) = (r.style.as_str(), r.contracts_per_sec);
        println!("{s} {c:.0}c/s");
    }
    Ok(())
}
