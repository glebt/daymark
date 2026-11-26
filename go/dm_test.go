package main

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

const testDataFile = "../test_data/set_01.json"

// Helper function to run the dm program with given arguments
func runDm(t *testing.T, args ...string) (stdout, stderr string, exitCode int) {
	// Build the program first
	buildCmd := exec.Command("go", "build", "-o", "dm_test_binary", ".")
	if err := buildCmd.Run(); err != nil {
		t.Fatalf("Failed to build dm: %v", err)
	}
	defer os.Remove("dm_test_binary")

	cmd := exec.Command("./dm_test_binary", args...)
	var outBuf, errBuf strings.Builder
	cmd.Stdout = &outBuf
	cmd.Stderr = &errBuf

	err := cmd.Run()
	stdout = outBuf.String()
	stderr = errBuf.String()

	if err != nil {
		if exitErr, ok := err.(*exec.ExitError); ok {
			exitCode = exitErr.ExitCode()
		} else {
			exitCode = 1
		}
	} else {
		exitCode = 0
	}

	return stdout, stderr, exitCode
}

// Test 1: File does not exist
func TestFileDoesNotExist(t *testing.T) {
	nonexistentFile := fmt.Sprintf("nonexistent_file_%d.json", time.Now().Unix())
	stdout, stderr, exitCode := runDm(t, nonexistentFile, "2026-12-04")

	if exitCode == 0 {
		t.Errorf("Expected script to fail when file doesn't exist")
	}

	if !strings.Contains(strings.ToLower(stderr), "file not found") {
		t.Errorf("Expected 'file not found' error message, got: %s", stderr)
	}

	if !strings.Contains(stderr, nonexistentFile) {
		t.Errorf("Expected filename in error message, got: %s", stderr)
	}

	_ = stdout // unused
}

// Test 2: Date in wrong format
func TestDateInWrongFormat(t *testing.T) {
	invalidDates := []string{
		"12-04-2026",      // MM-DD-YYYY
		"2026/12/04",      // Wrong separator
		"2026-12-4",       // Missing leading zero
		"2026-1-04",       // Missing leading zero
		"20261204",        // No separators
		"December 4 2026", // Named month
		"not-a-date",      // Completely invalid
		"2026-12",         // Missing day
	}

	for _, dateStr := range invalidDates {
		t.Run(dateStr, func(t *testing.T) {
			_, stderr, exitCode := runDm(t, testDataFile, dateStr)

			if exitCode == 0 {
				t.Errorf("Expected script to fail for invalid format: %s", dateStr)
			}

			if !strings.Contains(strings.ToLower(stderr), "date must be in yyyy-mm-dd format") {
				t.Errorf("Expected format error for %s, got: %s", dateStr, stderr)
			}
		})
	}
}

// Test 3: Date does not exist (e.g., 2026-02-30)
func TestInvalidCalendarDate(t *testing.T) {
	invalidDates := []string{
		"2026-02-30", // February doesn't have 30 days
		"2026-02-29", // 2026 is not a leap year
		"2026-04-31", // April doesn't have 31 days
		"2026-13-01", // Month 13 doesn't exist
		"2026-00-01", // Month 0 doesn't exist
		"2026-01-00", // Day 0 doesn't exist
		"2026-01-32", // January doesn't have 32 days
	}

	for _, dateStr := range invalidDates {
		t.Run(dateStr, func(t *testing.T) {
			_, stderr, exitCode := runDm(t, testDataFile, dateStr)

			if exitCode == 0 {
				t.Errorf("Expected script to fail for invalid date: %s", dateStr)
			}

			if !strings.Contains(strings.ToLower(stderr), "invalid calendar date") {
				t.Errorf("Expected 'invalid calendar date' error for %s, got: %s", dateStr, stderr)
			}
		})
	}
}

// Test 4: Two events for 2026-12-04
func TestTwoEventsForDate(t *testing.T) {
	stdout, stderr, exitCode := runDm(t, testDataFile, "2026-12-04")

	if exitCode != 0 {
		t.Errorf("Expected script to succeed\nStderr: %s", stderr)
	}

	lines := strings.Split(strings.TrimSpace(stdout), "\n")
	if len(lines) != 2 {
		t.Errorf("Expected exactly 2 events for 2026-12-04, got %d", len(lines))
	}

	foundEvent1 := false
	foundEvent2 := false
	for _, line := range lines {
		if strings.Contains(line, "Event 1 on Dec 4") {
			foundEvent1 = true
		}
		if strings.Contains(line, "Event 2 on Dec 4") {
			foundEvent2 = true
		}
	}

	if !foundEvent1 {
		t.Errorf("Expected 'Event 1 on Dec 4' in output, got: %s", stdout)
	}
	if !foundEvent2 {
		t.Errorf("Expected 'Event 2 on Dec 4' in output, got: %s", stdout)
	}
}

// Bonus test: No events for a date
func TestNoEventsForDate(t *testing.T) {
	stdout, stderr, exitCode := runDm(t, testDataFile, "2026-12-01")

	if exitCode != 0 {
		t.Errorf("Expected script to succeed even with no events, got exit code %d\nStderr: %s",
			exitCode, stderr)
	}

	if strings.TrimSpace(stdout) != "" {
		t.Errorf("Expected no output when no events found, got: %s", stdout)
	}
}

// Bonus test: Wrong number of arguments
func TestWrongNumberOfArguments(t *testing.T) {
	testCases := []struct {
		name string
		args []string
	}{
		{"no arguments", []string{}},
		{"one argument", []string{testDataFile}},
		{"three arguments", []string{testDataFile, "2026-12-04", "extra"}},
	}

	for _, tc := range testCases {
		t.Run(tc.name, func(t *testing.T) {
			_, stderr, exitCode := runDm(t, tc.args...)

			if exitCode == 0 {
				t.Errorf("Expected script to fail with %s", tc.name)
			}

			if !strings.Contains(strings.ToLower(stderr), "expected exactly 2 arguments") {
				t.Errorf("Expected 'expected exactly 2 arguments' error, got: %s", stderr)
			}
		})
	}
}

// TestMain is run before all tests to verify test data file exists
func TestMain(m *testing.M) {
	// Get absolute path to test data file
	absPath, err := filepath.Abs(testDataFile)
	if err != nil {
		fmt.Fprintf(os.Stderr, "Failed to resolve test data path: %v\n", err)
		os.Exit(1)
	}

	// Check if test data file exists
	if _, err := os.Stat(absPath); os.IsNotExist(err) {
		fmt.Fprintf(os.Stderr, "Test data file not found: %s\n", absPath)
		os.Exit(1)
	}

	// Run tests
	os.Exit(m.Run())
}
