use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Serialize, Deserialize)]
pub struct Event {
    pub title: String,
    pub start: String,
    pub end: String,
}

/// Find events that occur on the given date
pub fn find_events(file_name: &str, query_date: &str) -> Result<Vec<Event>, String> {
    // Parse the target date
    let target = NaiveDate::parse_from_str(query_date, "%Y-%m-%d")
        .map_err(|e| format!("Failed to parse query date: {}", e))?;

    // Read and parse the JSON file
    let data = fs::read_to_string(file_name)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let events: Vec<Event> = serde_json::from_str(&data)
        .map_err(|e| format!("Failed to parse JSON: {}", e))?;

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
