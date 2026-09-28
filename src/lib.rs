use pyo3::prelude::*;
use std::path::Path;

mod models;
mod scanner;
mod toon;

#[pyfunction]
fn scan_directory(py: Python<'_>, root_path: &str) -> PyResult<PyObject> {
    let (issues, metrics, tasks) =
        py.allow_threads(|| scanner::scan_directory_parallel(Path::new(root_path)));

    let json_issues = serde_json::to_string(&issues)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let json_metrics = serde_json::to_string(&metrics)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let json_tasks = serde_json::to_string(&tasks)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

    let json_mod = py.import_bound("json")?;
    let py_issues = json_mod.call_method1("loads", (json_issues,))?;
    let py_metrics = json_mod.call_method1("loads", (json_metrics,))?;
    let py_tasks = json_mod.call_method1("loads", (json_tasks,))?;

    let tuple = (py_issues, py_metrics, py_tasks);
    let py_tuple = tuple.into_py(py);
    Ok(py_tuple)
}

#[pyfunction]
fn analyze_file(py: Python<'_>, file_path: &str) -> PyResult<PyObject> {
    let (issues, metrics, tasks) = scanner::analyze_file(Path::new(file_path));

    let json_issues = serde_json::to_string(&issues)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let json_metrics = serde_json::to_string(&metrics)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    let json_tasks = serde_json::to_string(&tasks)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;

    let json_mod = py.import_bound("json")?;
    let py_issues = json_mod.call_method1("loads", (json_issues,))?;
    let py_metrics = json_mod.call_method1("loads", (json_metrics,))?;
    let py_tasks = json_mod.call_method1("loads", (json_tasks,))?;

    let tuple = (py_issues, py_metrics, py_tasks);
    let py_tuple = tuple.into_py(py);
    Ok(py_tuple)
}

#[pymodule]
fn planfile_analyzer_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(scan_directory, m)?)?;
    m.add_function(wrap_pyfunction!(analyze_file, m)?)?;
    Ok(())
}
