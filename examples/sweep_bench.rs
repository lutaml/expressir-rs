//! Batch sweep benchmark: `parse_batch` over the files given on the
//! command line (the same path the Ruby ext's batch lane takes), wall
//! clock and outcomes. Run before/after a dispatch or engine change to
//! see the batch lane's end-to-end effect.
//!
//! Usage: `cargo run --release --example sweep_bench -- <file.exp>... [files from xargs]`

use std::time::Instant;

fn main() {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    assert!(!paths.is_empty(), "usage: sweep_bench <file.exp>...");
    let jobs: Vec<(String, String)> = paths
        .iter()
        .map(|p| {
            (
                p.clone(),
                format!("{}.wire.json", p.strip_suffix(".exp").unwrap_or(p)),
            )
        })
        .collect();
    let workers = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(8);
    println!("{} files, {} workers", jobs.len(), workers);

    let t0 = Instant::now();
    let outcomes = expressir::batch::sweep(jobs, workers);
    let elapsed = t0.elapsed().as_secs_f64();
    let ok = outcomes.iter().filter(|o| o.result.is_ok()).count();
    let failed = outcomes.len() - ok;
    println!("sweep: {elapsed:.2} s wall, {ok} compiled, {failed} failed");
}
