#!/usr/bin/env python3
"""
Unit tests for dm.py CLI script that calls Rust functions.
"""

import unittest
import subprocess
import os
import sys


class TestDmPythonRust(unittest.TestCase):
    """Unit tests for dm.py CLI script using Rust backend."""

    SCRIPT_PATH = os.path.join(os.path.dirname(__file__), "dm.py")
    TEST_DATA_FILE = os.path.join(os.path.dirname(__file__), "..", "..", "test_data", "set_01.json")

    def setUp(self):
        """Ensure test data file exists."""
        if not os.path.isfile(self.TEST_DATA_FILE):
            self.skipTest(f"Test data file not found: {self.TEST_DATA_FILE}")

    def run_dm(self, file_path, date_str):
        """Helper method to run dm.py with given arguments."""
        result = subprocess.run(
            [sys.executable, self.SCRIPT_PATH, file_path, date_str],
            capture_output=True,
            text=True
        )
        return result.stdout, result.stderr, result.returncode

    # Test 1: File does not exist
    def test_file_does_not_exist(self):
        """Test that script fails when file doesn't exist."""
        import time
        nonexistent_file = f"nonexistent_file_{int(time.time())}.json"
        stdout, stderr, returncode = self.run_dm(nonexistent_file, "2026-12-04")

        self.assertNotEqual(returncode, 0, "Expected script to fail when file doesn't exist")
        self.assertRegex(stderr.lower(), r"file not found", "Expected 'file not found' error message")
        self.assertIn(nonexistent_file, stderr, "Expected filename in error message")

    # Test 2: Date in wrong format
    def test_date_in_wrong_format(self):
        """Test that script fails for dates in wrong format."""
        invalid_dates = [
            "12-04-2026",      # MM-DD-YYYY
            "2026/12/04",      # Wrong separator
            "2026-12-4",       # Missing leading zero
            "2026-1-04",       # Missing leading zero
            "20261204",        # No separators
            "December 4 2026", # Named month
            "not-a-date",      # Completely invalid
            "2026-12",         # Missing day
        ]

        for date_str in invalid_dates:
            with self.subTest(date=date_str):
                stdout, stderr, returncode = self.run_dm(self.TEST_DATA_FILE, date_str)

                self.assertNotEqual(returncode, 0,
                                  f"Expected script to fail for invalid format: {date_str}")
                self.assertRegex(stderr.lower(), r"date must be in yyyy-mm-dd format",
                               f"Expected format error for: {date_str}")

    # Test 3: Date does not exist (e.g., 2026-02-30)
    def test_invalid_calendar_date(self):
        """Test that script fails for impossible calendar dates."""
        invalid_dates = [
            "2026-02-30",  # February doesn't have 30 days
            "2026-02-29",  # 2026 is not a leap year
            "2026-04-31",  # April doesn't have 31 days
            "2026-13-01",  # Month 13 doesn't exist
            "2026-00-01",  # Month 0 doesn't exist
            "2026-01-00",  # Day 0 doesn't exist
            "2026-01-32",  # January doesn't have 32 days
        ]

        for date_str in invalid_dates:
            with self.subTest(date=date_str):
                stdout, stderr, returncode = self.run_dm(self.TEST_DATA_FILE, date_str)

                self.assertNotEqual(returncode, 0,
                                  f"Expected script to fail for invalid date: {date_str}")
                self.assertRegex(stderr.lower(), r"invalid calendar date",
                               f"Expected 'invalid calendar date' error for: {date_str}")

    # Test 4: Two events for 2026-12-04
    def test_two_events_for_date(self):
        """Test that script returns exactly two events for 2026-12-04."""
        stdout, stderr, returncode = self.run_dm(self.TEST_DATA_FILE, "2026-12-04")

        self.assertEqual(returncode, 0, f"Expected script to succeed\nStderr: {stderr}")

        lines = [line for line in stdout.strip().split("\n") if line]
        self.assertEqual(len(lines), 2, "Expected exactly 2 events for 2026-12-04")
        self.assertIn("Event 1 on Dec 4", lines, "Expected 'Event 1 on Dec 4' in output")
        self.assertIn("Event 2 on Dec 4", lines, "Expected 'Event 2 on Dec 4' in output")

    # Bonus test: No events for a date
    def test_no_events_for_date(self):
        """Test that script succeeds with no output when no events found."""
        stdout, stderr, returncode = self.run_dm(self.TEST_DATA_FILE, "2026-12-01")

        self.assertEqual(returncode, 0, "Expected script to succeed even with no events")
        self.assertEqual(stdout.strip(), "", "Expected no output when no events found")

    # Bonus test: Wrong number of arguments
    def test_wrong_number_of_arguments(self):
        """Test that script fails with wrong number of arguments."""
        # No arguments
        result = subprocess.run([sys.executable, self.SCRIPT_PATH],
                              capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertRegex(result.stderr.lower(), r"expected exactly 2 arguments")

        # One argument
        result = subprocess.run([sys.executable, self.SCRIPT_PATH, self.TEST_DATA_FILE],
                              capture_output=True, text=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertRegex(result.stderr.lower(), r"expected exactly 2 arguments")

        # Three arguments
        result = subprocess.run(
            [sys.executable, self.SCRIPT_PATH, self.TEST_DATA_FILE, "2026-12-04", "extra"],
            capture_output=True, text=True
        )
        self.assertNotEqual(result.returncode, 0)
        self.assertRegex(result.stderr.lower(), r"expected exactly 2 arguments")


if __name__ == "__main__":
    unittest.main()
