//! Parse one file repeatedly, CPU seconds per parse — the harness for
//! an external sampler (macOS `sample <pid> 45 -file out.txt`; pprof's
//! signal sampler traps on macOS arm64).
//! `cargo run --release --example parse_loop -- <file.exp> [iterations]`
#[cfg(unix)]
mod cpu {
    use std::ffi::c_int;

    #[repr(C)]
    struct Timespec {
        sec: i64,
        nsec: i64,
    }

    extern "C" {
        fn clock_gettime(clk: c_int, tp: *mut Timespec) -> c_int;
    }

    pub fn cpu_secs() -> f64 {
        let mut ts = Timespec { sec: 0, nsec: 0 };
        // CLOCK_PROCESS_CPUTIME_ID: 12 on darwin, 2 on linux.
        #[cfg(target_os = "macos")]
        const CLK: c_int = 12;
        #[cfg(not(target_os = "macos"))]
        const CLK: c_int = 2;
        unsafe {
            clock_gettime(CLK, &mut ts);
        }
        ts.sec as f64 + ts.nsec as f64 / 1e9
    }
}

#[cfg(not(unix))]
mod cpu {
    use std::sync::OnceLock;
    use std::time::Instant;

    /// MSVC exports no clock_gettime symbol; fall back to wall clock
    /// measured from the first call.
    pub fn cpu_secs() -> f64 {
        static BASE: OnceLock<Instant> = OnceLock::new();
        let base = BASE.get_or_init(Instant::now);
        base.elapsed().as_secs_f64()
    }
}

fn cpu_secs() -> f64 {
    cpu::cpu_secs()
}

fn main() {
    let path = std::env::args().nth(1).expect("fixture");
    let n: usize = std::env::args()
        .nth(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);
    let src = std::fs::read_to_string(&path).unwrap();
    for i in 0..n {
        let t0 = cpu_secs();
        let tree = expressir::ParsedTree::parse(&src).expect("parse");
        let t1 = cpu_secs();
        drop(tree);
        eprintln!("parse {i}: {:.1}s CPU", t1 - t0);
    }
}
