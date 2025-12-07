use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

#[pyfunction]
fn sum_as_string(a: usize, b: usize) -> PyResult<String> {
    Ok((a + b).to_string())
}

#[pyfunction]
fn double(x: i64) -> PyResult<i64> {
    Ok(x * 2)
}

#[pyfunction]
fn reverse_string(s: &str) -> PyResult<String> {
    let reversed = s.chars().rev().collect::<String>();
    Ok(reversed)
}

#[pyfunction]
fn shout(s: &str) -> PyResult<String> {
    let upper = s.to_uppercase();
    Ok(upper)
}

#[pyfunction]
fn make_string(s: &str) -> PyResult<String> {
    Ok(s.to_string())
}

#[pyfunction]
fn safe_div(a: f64, b: f64) -> PyResult<f64> {
    if b == 0.0 {
        return Err(PyValueError::new_err("division by zero"));
    }
    Ok(a / b)
}

#[pyfunction]
fn add_list(a: Vec<f64>) -> PyResult<f64> {
    Ok(a.iter().sum())
}

#[pymodule]
fn fastmath(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(sum_as_string, m)?)?;
    m.add_function(wrap_pyfunction!(double, m)?)?;
    m.add_function(wrap_pyfunction!(reverse_string, m)?)?;
    m.add_function(wrap_pyfunction!(shout, m)?)?;
    m.add_function(wrap_pyfunction!(make_string, m)?)?;
    m.add_function(wrap_pyfunction!(safe_div, m)?)?;
    m.add_function(wrap_pyfunction!(add_list, m)?)?;
    Ok(())
}
