//! The Python ABI (expressir-py): a typed PyO3 module over the SAME
//! `expr_*` entry points the C ABI exposes ([`super::c_express`]) — one
//! engine and one error contract for the ctypes, wasm and native tiers.
//!
//! The shims do only what the ctypes wrapper did by hand, and safely:
//! C-string conversion, NULL -> [`PyRuntimeError`] through
//! `expr_last_error`, every returned string released with
//! `expr_string_free` (the truncated-pointer class of bug cannot
//! happen: the pointer is read and freed in one place), and the GIL
//! released around each engine call. JSON in, JSON out, exactly as the
//! C ABI; the Python package keeps parsing it into dicts.

// PyO3's `#[pyfunction]` expansion wraps each return in a conversion
// clippy flags on the signature span; nothing here converts.
#![allow(clippy::useless_conversion)]

use std::ffi::{c_char, c_int, CStr, CString};

use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;

use super::c_express as abi;

/// A string returned by an `expr_*` call, released on drop.
struct Out(*mut c_char);

impl Out {
    /// Copies the string out and releases it; NULL is the ABI's failure
    /// signal, carried as the thread's last error.
    fn take(self) -> PyResult<String> {
        if self.0.is_null() {
            return Err(PyRuntimeError::new_err(last_error()));
        }
        // SAFETY: the pointer is NULL or a live C string from the ABI,
        // read before the release below.
        let text = unsafe { CStr::from_ptr(self.0) }
            .to_string_lossy()
            .into_owned();
        Ok(text)
    }
}

impl Drop for Out {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the pointer was produced by an `expr_*` call on
            // this thread and is released exactly once (drop).
            unsafe { abi::expr_string_free(self.0) };
        }
    }
}

fn last_error() -> String {
    // SAFETY: `expr_last_error` returns a thread-local C string that is
    // stable until the next ABI call (read here immediately).
    unsafe { CStr::from_ptr(abi::expr_last_error()) }
        .to_string_lossy()
        .into_owned()
}

fn cstr(text: &str) -> PyResult<CString> {
    CString::new(text)
        .map_err(|err| PyValueError::new_err(format!("argument has an embedded NUL byte: {err}")))
}

fn flag(value: bool) -> c_int {
    c_int::from(value)
}

/// The engine version.
#[pyfunction]
fn version() -> &'static str {
    // SAFETY: `expr_version` returns static memory.
    unsafe { CStr::from_ptr(abi::expr_version()) }
        .to_str()
        .unwrap_or("")
}

/// Parses an EXPRESS schema into the model-hash wire JSON.
#[pyfunction]
fn parse_schema(py: Python<'_>, source: &str) -> PyResult<String> {
    let source = cstr(source)?;
    py.allow_threads(|| Out(abi::expr_parse_schema(source.as_ptr())).take())
}

/// Attaches tagged + untagged remarks to a wire; returns the attached
/// wire JSON.
#[pyfunction]
fn attach_remarks(
    py: Python<'_>,
    wire_json: &str,
    source: &str,
    annotations: bool,
) -> PyResult<String> {
    let (wire_json, source) = (cstr(wire_json)?, cstr(source)?);
    py.allow_threads(|| {
        Out(abi::expr_attach_remarks(
            wire_json.as_ptr(),
            source.as_ptr(),
            flag(annotations),
        ))
        .take()
    })
}

/// Formats a wire to EXPRESS text; `no_remarks` strips remarks.
#[pyfunction]
fn format(py: Python<'_>, wire_json: &str, no_remarks: bool) -> PyResult<String> {
    let wire_json = cstr(wire_json)?;
    py.allow_threads(|| Out(abi::expr_format(wire_json.as_ptr(), flag(no_remarks))).take())
}

/// Runs the checker over a wire; returns the findings JSON array.
#[pyfunction(signature = (wire_json, dialect = None))]
fn check(py: Python<'_>, wire_json: &str, dialect: Option<&str>) -> PyResult<String> {
    let wire_json = cstr(wire_json)?;
    let dialect = dialect.map(cstr).transpose()?;
    py.allow_threads(|| {
        let ptr = dialect.as_ref().map_or(std::ptr::null(), |d| d.as_ptr());
        Out(abi::expr_check(wire_json.as_ptr(), ptr)).take()
    })
}

/// Resolves the references of a wire (base_path filled); returns the
/// resolved wire JSON.
#[pyfunction]
fn resolve(py: Python<'_>, wire_json: &str) -> PyResult<String> {
    let wire_json = cstr(wire_json)?;
    py.allow_threads(|| Out(abi::expr_resolve(wire_json.as_ptr())).take())
}

/// Parses an ISO 10303-21 population into its structural inventory.
#[pyfunction]
fn parse_population(py: Python<'_>, source: &str) -> PyResult<String> {
    let source = cstr(source)?;
    py.allow_threads(|| Out(abi::expr_parse_population(source.as_ptr())).take())
}

/// Validates a population's records against an entity inventory (a
/// JSON array of entity names).
#[pyfunction]
fn validate_population(py: Python<'_>, entities_json: &str, source: &str) -> PyResult<String> {
    let (entities_json, source) = (cstr(entities_json)?, cstr(source)?);
    py.allow_threads(|| {
        Out(abi::expr_validate_population(
            entities_json.as_ptr(),
            source.as_ptr(),
        ))
        .take()
    })
}

/// The concatenated artifact over a resolved repository wire.
#[pyfunction]
fn concat_schema(py: Python<'_>, repository_wire: &str, root_id: &str) -> PyResult<String> {
    let (repository_wire, root_id) = (cstr(repository_wire)?, cstr(root_id)?);
    py.allow_threads(|| {
        Out(abi::expr_concat_schema(
            repository_wire.as_ptr(),
            root_id.as_ptr(),
        ))
        .take()
    })
}

/// The SHTOLO longform over a resolved repository wire.
#[pyfunction]
fn flatten_schema(
    py: Python<'_>,
    repository_wire: &str,
    root_id: &str,
    longform_name: &str,
) -> PyResult<String> {
    let (repository_wire, root_id, longform_name) =
        (cstr(repository_wire)?, cstr(root_id)?, cstr(longform_name)?);
    py.allow_threads(|| {
        Out(abi::expr_flatten_schema(
            repository_wire.as_ptr(),
            root_id.as_ptr(),
            longform_name.as_ptr(),
        ))
        .take()
    })
}

/// The Part 21 recovery envelope over raw exchange-structure text.
#[pyfunction]
fn parse_population_recovering(py: Python<'_>, source: &str) -> PyResult<String> {
    let source = cstr(source)?;
    py.allow_threads(|| Out(abi::expr_parse_population_recovering(source.as_ptr())).take())
}

/// The eengine-style per-instance cross-reference report.
#[pyfunction]
fn xref(py: Python<'_>, schema_source: &str, population_source: &str) -> PyResult<String> {
    let (schema_source, population_source) = (cstr(schema_source)?, cstr(population_source)?);
    py.allow_threads(|| {
        Out(abi::expr_xref(
            schema_source.as_ptr(),
            population_source.as_ptr(),
        ))
        .take()
    })
}

/// The ASCII scan of a source; returns the violation rows JSON.
#[pyfunction]
fn scan_ascii(py: Python<'_>, source: &str, check_remarks: bool) -> PyResult<String> {
    let source = cstr(source)?;
    py.allow_threads(|| Out(abi::expr_scan_ascii(source.as_ptr(), flag(check_remarks))).take())
}

/// The LSP navigation inventory (declarations + references) of a
/// source; returns the rows JSON.
#[pyfunction]
fn lsp_inventory(py: Python<'_>, source: &str) -> PyResult<String> {
    let source = cstr(source)?;
    py.allow_threads(|| Out(abi::expr_lsp_inventory(source.as_ptr())).take())
}

/// `expressir._native`: every function is JSON in / JSON out (or text),
/// raising `RuntimeError` with the engine's message on failure.
#[pymodule(name = "_native")]
fn expressir_native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_function(wrap_pyfunction!(version, m)?)?;
    m.add_function(wrap_pyfunction!(parse_schema, m)?)?;
    m.add_function(wrap_pyfunction!(attach_remarks, m)?)?;
    m.add_function(wrap_pyfunction!(format, m)?)?;
    m.add_function(wrap_pyfunction!(check, m)?)?;
    m.add_function(wrap_pyfunction!(resolve, m)?)?;
    m.add_function(wrap_pyfunction!(parse_population, m)?)?;
    m.add_function(wrap_pyfunction!(validate_population, m)?)?;
    m.add_function(wrap_pyfunction!(concat_schema, m)?)?;
    m.add_function(wrap_pyfunction!(flatten_schema, m)?)?;
    m.add_function(wrap_pyfunction!(parse_population_recovering, m)?)?;
    m.add_function(wrap_pyfunction!(xref, m)?)?;
    m.add_function(wrap_pyfunction!(scan_ascii, m)?)?;
    m.add_function(wrap_pyfunction!(lsp_inventory, m)?)?;
    Ok(())
}
