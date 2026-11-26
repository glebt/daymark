mod logic;

use chrono::NaiveDate;
use std::env;
use std::path::Path;
use std::process;

fn usage_and_exit(message: &str) -> ! {
    if !message.is_empty() {
        eprintln!("Error: {}", message);
    }
    eprintln!(
        "Usage: {} <path/to/existing/file> <date in format: YYYY-MM-DD>",
        env::args().next().unwrap_or_else(|| "dm".to_string())
    );
    process::exit(1);
}

fn is_valid_format(date_str: &str) -> bool {
    let re = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap();
    re.is_match(date_str)
}

fn is_valid_calendar_date(date_str: &str) -> bool {
    match NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
        Ok(date) => {
            // Verify the parsed date matches the input string
            // (catches cases like 2026-02-30)
            date.format("%Y-%m-%d").to_string() == date_str
        }
        Err(_) => false,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // 1. Exactly two arguments
    if args.len() != 3 {
        usage_and_exit(&format!("expected exactly 2 arguments, got {}", args.len() - 1));
    }

    let file_name = &args[1];
    let date_str = &args[2];

    // 2. File exists
    if !Path::new(file_name).is_file() {
        usage_and_exit(&format!("file not found: {}", file_name));
    }

    // 3. Date is in YYYY-MM-DD format
    if !is_valid_format(date_str) {
        usage_and_exit(&format!("date must be in YYYY-MM-DD format, got: {}", date_str));
    }

    // 4. Date is a real calendar date
    if !is_valid_calendar_date(date_str) {
        usage_and_exit(&format!("invalid calendar date: {}", date_str));
    }

    // Find and print events
    match logic::find_events(file_name, date_str) {
        Ok(events) => {
            for event in events {
                println!("{}", event.title);
            }
        }
        Err(e) => {
            eprintln!("Error reading events: {}", e);
            process::exit(1);
        }
    }
}
