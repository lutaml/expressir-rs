//! Link flags cargo cannot infer for the Python extension.
//!
//! PyO3's `extension-module` feature leaves Python's symbols undefined
//! (the interpreter resolves them when it loads the cdylib); macOS
//! requires that to be declared at link time, or the link fails on
//! `_Py*`. Linux shared objects allow undefined symbols by default.
//! Active only under the `pyo3` feature, so the C-ABI cdylib the Ruby
//! extension and the ctypes tier build is untouched.
fn main() {
    if std::env::var_os("CARGO_FEATURE_PYO3").is_some()
        && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
    {
        println!("cargo:rustc-link-arg=-undefined");
        println!("cargo:rustc-link-arg=dynamic_lookup");
    }
}
