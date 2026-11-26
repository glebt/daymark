#!/usr/bin/env ruby
# frozen_string_literal: true

require "minitest/autorun"
require "open3"
require "fileutils"
require "json"

class DmTest < Minitest::Test
  SCRIPT_PATH = File.expand_path("dm.rb", __dir__)
  TEST_DATA_FILE = File.expand_path("../test_data/set_01.json", __dir__)

  def setup
    # Ensure test data file exists
    unless File.exist?(TEST_DATA_FILE)
      skip "Test data file not found: #{TEST_DATA_FILE}"
    end
  end

  # Test 1: File does not exist
  def test_file_does_not_exist
    nonexistent_file = "nonexistent_file_#{Time.now.to_i}.json"
    stdout, stderr, status = run_dm(nonexistent_file, "2026-12-04")

    refute status.success?, "Expected script to fail when file doesn't exist"
    assert_match(/file not found/i, stderr, "Expected 'file not found' error message")
    assert_match(/#{nonexistent_file}/, stderr, "Expected filename in error message")
  end

  # Test 2: Date in wrong format
  def test_date_in_wrong_format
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

    invalid_dates.each do |date_str|
      stdout, stderr, status = run_dm(TEST_DATA_FILE, date_str)

      refute status.success?, "Expected script to fail for invalid format: #{date_str}"
      assert_match(/date must be in YYYY-MM-DD format/i, stderr,
                   "Expected format error for: #{date_str}")
    end
  end

  # Test 3: Date does not exist (e.g., 2026-02-30)
  def test_invalid_calendar_date
    invalid_dates = [
      "2026-02-30", # February doesn't have 30 days
      "2026-02-29", # 2026 is not a leap year
      "2026-04-31", # April doesn't have 31 days
      "2026-13-01", # Month 13 doesn't exist
      "2026-00-01", # Month 0 doesn't exist
      "2026-01-00", # Day 0 doesn't exist
      "2026-01-32", # January doesn't have 32 days
    ]

    invalid_dates.each do |date_str|
      stdout, stderr, status = run_dm(TEST_DATA_FILE, date_str)

      refute status.success?, "Expected script to fail for invalid date: #{date_str}"
      assert_match(/invalid calendar date/i, stderr,
                   "Expected 'invalid calendar date' error for: #{date_str}")
    end
  end

  # Test 4: Two events for 2026-12-04
  def test_two_events_for_date
    stdout, stderr, status = run_dm(TEST_DATA_FILE, "2026-12-04")

    assert status.success?, "Expected script to succeed\nStderr: #{stderr}"

    lines = stdout.strip.split("\n")
    assert_equal 2, lines.size, "Expected exactly 2 events for 2026-12-04"
    assert_includes lines, "Event 1 on Dec 4", "Expected 'Event 1 on Dec 4' in output"
    assert_includes lines, "Event 2 on Dec 4", "Expected 'Event 2 on Dec 4' in output"
  end

  # Bonus test: No events for a date
  def test_no_events_for_date
    stdout, stderr, status = run_dm(TEST_DATA_FILE, "2026-12-01")

    assert status.success?, "Expected script to succeed even with no events"
    assert_empty stdout.strip, "Expected no output when no events found"
  end

  # Bonus test: Wrong number of arguments
  def test_wrong_number_of_arguments
    # No arguments
    stdout, stderr, status = Open3.capture3("ruby", SCRIPT_PATH)
    refute status.success?
    assert_match(/expected exactly 2 arguments/i, stderr)

    # One argument
    stdout, stderr, status = Open3.capture3("ruby", SCRIPT_PATH, TEST_DATA_FILE)
    refute status.success?
    assert_match(/expected exactly 2 arguments/i, stderr)

    # Three arguments
    stdout, stderr, status = Open3.capture3("ruby", SCRIPT_PATH, TEST_DATA_FILE, "2026-12-04", "extra")
    refute status.success?
    assert_match(/expected exactly 2 arguments/i, stderr)
  end

  private

  # Helper method to run dm.rb with given arguments
  def run_dm(file_path, date_str)
    Open3.capture3("ruby", SCRIPT_PATH, file_path, date_str)
  end
end
