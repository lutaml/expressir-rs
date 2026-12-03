//! Resolve bench: process-CPU seconds of the model-wire reference
//! resolution (`resolve_references`, the #635 pass) over one EXPRESS
//! file — the per-lookup schema-map rebuild that made resolution
//! O(refs x children) shows up here as a cliff past ~1MB.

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
    let src = std::fs::read_to_string(&path).unwrap();
    let t0 = cpu_secs();
    let tree = expressir::ParsedTree::parse(&src).expect("parse");
    let mut wire = tree.to_model_json("bench.exp").expect("wire");
    let t1 = cpu_secs();
    drop(tree);
    let resolved = expressir::checker::resolve_references(&mut wire);
    let t2 = cpu_secs();
    println!(
        "{path}: [CPU] parse+wire {:.1}s | resolve {:.2}s ({resolved} references resolved)",
        t1 - t0,
        t2 - t1
    );
}
