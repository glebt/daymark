use std::process::Command;
use std::path::PathBuf;

fn get_binary_path() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("target");
    path.push("debug");
    path.push("dm");
    path
}

fn get_test_data_path() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("..");
    path.push("test_data");
    path.push("set_01.json");
    path
}

fn run_dm(args: &[&str]) -> (String, String, i32) {
    let output = Command::new(get_binary_path())
        .args(args)
        .output()
        .expect("Failed to execute dm binary");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let exit_code = output.status.code().unwrap_or(1);

    (stdout, stderr, exit_code)
}

#[test]
fn test_file_does_not_exist() {
    let nonexistent_file = format!("nonexistent_file_{}.json", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs());

    let (_stdout, stderr, exit_code) = run_dm(&[&nonexistent_file, "2026-12-04"]);

    assert_ne!(exit_code, 0, "Expected script to fail when file doesn't exist");
    assert!(stderr.to_lowercase().contains("file not found"),
        "Expected 'file not found' error message, got: {}", stderr);
    assert!(stderr.contains(&nonexistent_file),
        "Expected filename in error message, got: {}", stderr);
}

#[test]
fn test_date_in_wrong_format() {
    let test_data = get_test_data_path();
    let test_data_str = test_data.to_str().unwrap();

    let invalid_dates = vec![
        "12-04-2026",      // MM-DD-YYYY
        "2026/12/04",      // Wrong separator
        "2026-12-4",       // Missing leading zero
        "2026-1-04",       // Missing leading zero
        "20261204",        // No separators
        "December 4 2026", // Named month
        "not-a-date",      // Completely invalid
        "2026-12",         // Missing day
    ];

    for date_str in invalid_dates {
        let (_stdout, stderr, exit_code) = run_dm(&[test_data_str, date_str]);

        assert_ne!(exit_code, 0,
            "Expected script to fail for invalid format: {}", date_str);
        assert!(stderr.to_lowercase().contains("date must be in yyyy-mm-dd format"),
            "Expected format error for {}, got: {}", date_str, stderr);
    }
}

#[test]
fn test_invalid_calendar_date() {
    let test_data = get_test_data_path();
    let test_data_str = test_data.to_str().unwrap();

    let invalid_dates = vec![
        "2026-02-30",  // February doesn't have 30 days
        "2026-02-29",  // 2026 is not a leap year
        "2026-04-31",  // April doesn't have 31 days
        "2026-13-01",  // Month 13 doesn't exist
        "2026-00-01",  // Month 0 doesn't exist
        "2026-01-00",  // Day 0 doesn't exist
        "2026-01-32",  // January doesn't have 32 days
    ];

    for date_str in invalid_dates {
        let (_stdout, stderr, exit_code) = run_dm(&[test_data_str, date_str]);

        assert_ne!(exit_code, 0,
            "Expected script to fail for invalid date: {}", date_str);
        assert!(stderr.to_lowercase().contains("invalid calendar date"),
            "Expected 'invalid calendar date' error for {}, got: {}", date_str, stderr);
    }
}

#[test]
fn test_two_events_for_date() {
    let test_data = get_test_data_path();
    let test_data_str = test_data.to_str().unwrap();

    let (stdout, stderr, exit_code) = run_dm(&[test_data_str, "2026-12-04"]);

    assert_eq!(exit_code, 0,
        "Expected script to succeed\nStderr: {}", stderr);

    let lines: Vec<&str> = stdout.trim().split('\n').collect();
    assert_eq!(lines.len(), 2,
        "Expected exactly 2 events for 2026-12-04, got {}", lines.len());

    assert!(lines.iter().any(|l| l.contains("Event 1 on Dec 4")),
        "Expected 'Event 1 on Dec 4' in output, got: {}", stdout);
    assert!(lines.iter().any(|l| l.contains("Event 2 on Dec 4")),
        "Expected 'Event 2 on Dec 4' in output, got: {}", stdout);
}

#[test]
fn test_no_events_for_date() {
    let test_data = get_test_data_path();
    let test_data_str = test_data.to_str().unwrap();

    let (stdout, stderr, exit_code) = run_dm(&[test_data_str, "2026-12-01"]);

    assert_eq!(exit_code, 0,
        "Expected script to succeed even with no events\nStderr: {}", stderr);
    assert_eq!(stdout.trim(), "",
        "Expected no output when no events found, got: {}", stdout);
}

#[test]
fn test_wrong_number_of_arguments() {
    let test_data = get_test_data_path();
    let test_data_str = test_data.to_str().unwrap();

    // No arguments
    let (_stdout, stderr, exit_code) = run_dm(&[]);
    assert_ne!(exit_code, 0, "Expected script to fail with no arguments");
    assert!(stderr.to_lowercase().contains("expected exactly 2 arguments"),
        "Expected argument count error, got: {}", stderr);

    // One argument
    let (_stdout, stderr, exit_code) = run_dm(&[test_data_str]);
    assert_ne!(exit_code, 0, "Expected script to fail with one argument");
    assert!(stderr.to_lowercase().contains("expected exactly 2 arguments"),
        "Expected argument count error, got: {}", stderr);

    // Three arguments
    let (_stdout, stderr, exit_code) = run_dm(&[test_data_str, "2026-12-04", "extra"]);
    assert_ne!(exit_code, 0, "Expected script to fail with three arguments");
    assert!(stderr.to_lowercase().contains("expected exactly 2 arguments"),
        "Expected argument count error, got: {}", stderr);
}
