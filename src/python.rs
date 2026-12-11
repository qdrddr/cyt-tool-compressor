use pyo3::prelude::*;
use pyo3::types::PyTuple;
use pythonize::{depythonize, pythonize};
use serde_json::Value;

use crate::types::TransformOptions;
use crate::{protocol_from_str, transform};

fn py_to_value(obj: Bound<'_, PyAny>) -> PyResult<Value> {
    Ok(depythonize(&obj)?)
}

fn value_to_py(py: Python<'_>, value: &Value) -> PyResult<Py<PyAny>> {
    Ok(pythonize(py, value)?.into())
}

#[pyfunction(name = "transform")]
#[pyo3(signature = (protocol, body, inject_mode=None, bm25_score_tool=None, pass_through_on_error=None))]
fn transform_py(
    py: Python<'_>,
    protocol: &str,
    body: Bound<'_, PyAny>,
    inject_mode: Option<&str>,
    bm25_score_tool: Option<f64>,
    pass_through_on_error: Option<bool>,
) -> PyResult<Py<PyTuple>> {
    let protocol = protocol_from_str(protocol)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
    let body_val = py_to_value(body)?;
    let mut options = TransformOptions::default();
    if let Some(mode) = inject_mode {
        options.inject_mode = match mode {
            "user_message" => crate::types::InjectMode::UserMessage,
            "native_tools_only" => crate::types::InjectMode::NativeToolsOnly,
            other => {
                return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(format!(
                    "unknown inject_mode: {other}"
                )));
            }
        };
    }
    options.bm25_score_tool = bm25_score_tool;
    if let Some(p) = pass_through_on_error {
        options.pass_through_on_error = p;
    }
    let result = py
        .detach(|| transform(protocol, &body_val, &options))
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
    let body_py = value_to_py(py, &result.body)?;
    let report_py = value_to_py(py, &serde_json::to_value(&result.report).unwrap())?;
    Ok(PyTuple::new(py, [body_py, report_py])?.into())
}

#[pyfunction(name = "version")]
fn version_py() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[pyfunction]
#[pyo3(name = "protocol_from_str")]
fn protocol_from_str_py(protocol: &str) -> PyResult<String> {
    let p = protocol_from_str(protocol)
        .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
    Ok(p.as_str().to_string())
}

#[pymodule]
fn cyt_tool_compressor(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(transform_py, m)?)?;
    m.add_function(wrap_pyfunction!(version_py, m)?)?;
    m.add_function(wrap_pyfunction!(protocol_from_str_py, m)?)?;
    Ok(())
}
