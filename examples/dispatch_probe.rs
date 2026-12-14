//! A/B one `StackDispatch` policy per invocation: the same parse shape
//! as `ParsedTree::parse`, with the policy chosen on the command line.
//! This is the isolation probe from parsanol-rs#949: run `caller` and
//! `worker` on the same build and corpus to tell a dispatch regression
//! from an engine-side one.
//!
//! Usage: `cargo run --release --example dispatch_probe -- <caller|worker> <file.exp> [iterations]`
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

    pub fn cpu_secs() -> f64 {
        static BASE: OnceLock<Instant> = OnceLock::new();
        BASE.get_or_init(Instant::now).elapsed().as_secs_f64()
    }
}

use parsanol::portable::{to_parslet_compatible, AstArena, PortableParser, StackDispatch};

fn parse_once(source: &str, policy: StackDispatch) -> Result<(), parsanol::portable::ParseError> {
    let grammar = expressir::grammar();
    let mut arena = Box::new(AstArena::for_input(source.len()));
    arena.set_input(source.to_string());
    let mut parser = PortableParser::new(grammar, source, &mut arena);
    parser.set_stack_dispatch(policy);
    let raw = parser.parse()?;
    let _root = to_parslet_compatible(&raw, arena.as_mut(), source);
    Ok(())
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "caller".into());
    let path = std::env::args().nth(2).expect("fixture");
    let n: usize = std::env::args()
        .nth(3)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let policy = match mode.as_str() {
        "caller" => StackDispatch::Caller,
        "worker" => StackDispatch::Worker,
        other => panic!("unknown policy {other:?} (caller|worker)"),
    };
    let src = std::fs::read_to_string(&path).unwrap();
    for i in 0..n {
        let t0 = cpu::cpu_secs();
        parse_once(&src, policy).expect("parse");
        let t1 = cpu::cpu_secs();
        eprintln!("parse {i}: {:.3}s CPU", t1 - t0);
    }
}
