fn main() {
    let path = std::env::args().nth(1).expect("fixture path");
    let src = std::fs::read_to_string(&path).unwrap();
    let t0 = std::time::Instant::now();
    let tree = expressir::ParsedTree::parse(&src).expect("parse");
    let dt = t0.elapsed().as_secs_f64();
    let rss = std::process::Command::new("ps")
        .args(["-o", "rss=", "-p", &std::process::id().to_string()])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "?".into());
    let size_mb = src.len() as f64 / 1_048_576.0;
    let rss_mb = rss.parse::<f64>().map(|kb| kb / 1024.0).unwrap_or(0.0);
    println!(
        "{path}: {size_mb:.2}MB parse {dt:.2}s ({:.0} KB/s) rss {rss_mb:.0}MB",
        (src.len() as f64 / 1024.0) / dt,
    );
    std::hint::black_box(&tree);
}
