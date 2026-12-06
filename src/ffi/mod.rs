//! FFI surfaces for runtimes that do not link the crate as a Rust
//! dependency.
pub mod c_express;
/// The Python ABI (`expressir._native`), over the same entry points.
#[cfg(feature = "pyo3")]
pub mod py_express;
