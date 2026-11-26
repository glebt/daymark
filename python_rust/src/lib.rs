use chrono::NaiveDate;
use pyo3::prelude::*;
use pyo3::exceptions::PyValueError;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[pyclass]
pub struct Event {
    #[pyo3(get)]
    pub title: String,
    #[pyo3(get)]
    pub start: String,
    #[pyo3(get)]
    pub end: String,
}

#[pymethods]
impl Event {
    fn __repr__(&self) -> String {
        format!("Event(title='{}', start='{}', end='{}')", self.title, self.start, self.end)
    }
}

/// Find events that occur on the given date
#[pyfunction]
fn find_events(file_name: &str, query_date: &str) -> PyResult<Vec<Event>> {
    // Parse the target date
    let target = NaiveDate::parse_from_str(query_date, "%Y-%m-%d")
        .map_err(|e| PyValueError::new_err(format!("Failed to parse query date: {}", e)))?;

    // Read and parse the JSON file
    let data = fs::read_to_string(file_name)
        .map_err(|e| PyValueError::new_err(format!("Failed to read file: {}", e)))?;

    let events: Vec<Event> = serde_json::from_str(&data)
        .map_err(|e| PyValueError::new_err(format!("Failed to parse JSON: {}", e)))?;

    // Filter events that occur on the target date
    let mut matching_events = Vec::new();
    for event in events {
        if let (Ok(start_date), Ok(end_date)) = (
            NaiveDate::parse_from_str(&event.start, "%Y-%m-%d"),
            NaiveDate::parse_from_str(&event.end, "%Y-%m-%d"),
        ) {
            if start_date <= target && target <= end_date {
                matching_events.push(event);
            }
        }
    }

    Ok(matching_events)
}

/// A Python module implemented in Rust.
#[pymodule]
fn daymark_rust(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(find_events, m)?)?;
    m.add_class::<Event>()?;
    Ok(())
}
