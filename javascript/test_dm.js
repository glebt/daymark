#!/usr/bin/env node

const { describe, it } = require('node:test');
const assert = require('node:assert');
const { execFileSync } = require('child_process');
const path = require('path');
const fs = require('fs');

const SCRIPT_PATH = path.join(__dirname, 'dm.js');
const TEST_DATA_FILE = path.join(__dirname, '..', 'test_data', 'set_01.json');

/**
 * Helper function to run dm.js with given arguments.
 * @returns {Object} Object with stdout, stderr, and exitCode
 */
function runDm(filePath, dateStr) {
  try {
    const stdout = execFileSync('node', [SCRIPT_PATH, filePath, dateStr], {
      encoding: 'utf8',
      stdio: ['pipe', 'pipe', 'pipe']
    });
    return { stdout, stderr: '', exitCode: 0 };
  } catch (error) {
    return {
      stdout: error.stdout || '',
      stderr: error.stderr || '',
      exitCode: error.status || 1
    };
  }
}

describe('dm.js CLI tests', () => {
  // Verify test data file exists
  if (!fs.existsSync(TEST_DATA_FILE)) {
    console.error(`Test data file not found: ${TEST_DATA_FILE}`);
    process.exit(1);
  }

  // Test 1: File does not exist
  it('should fail when file does not exist', () => {
    const nonexistentFile = `nonexistent_file_${Date.now()}.json`;
    const result = runDm(nonexistentFile, '2026-12-04');

    assert.notStrictEqual(result.exitCode, 0, 'Expected script to fail when file does not exist');
    assert.match(result.stderr, /file not found/i, 'Expected "file not found" error message');
    assert.match(result.stderr, new RegExp(nonexistentFile), 'Expected filename in error message');
  });

  // Test 2: Date in wrong format
  it('should fail for dates in wrong format', () => {
    const invalidDates = [
      '12-04-2026',      // MM-DD-YYYY
      '2026/12/04',      // Wrong separator
      '2026-12-4',       // Missing leading zero
      '2026-1-04',       // Missing leading zero
      '20261204',        // No separators
      'December 4 2026', // Named month
      'not-a-date',      // Completely invalid
      '2026-12',         // Missing day
    ];

    invalidDates.forEach(dateStr => {
      const result = runDm(TEST_DATA_FILE, dateStr);

      assert.notStrictEqual(result.exitCode, 0,
        `Expected script to fail for invalid format: ${dateStr}`);
      assert.match(result.stderr, /date must be in YYYY-MM-DD format/i,
        `Expected format error for: ${dateStr}`);
    });
  });

  // Test 3: Date does not exist (e.g., 2026-02-30)
  it('should fail for invalid calendar dates', () => {
    const invalidDates = [
      '2026-02-30',  // February doesn't have 30 days
      '2026-02-29',  // 2026 is not a leap year
      '2026-04-31',  // April doesn't have 31 days
      '2026-13-01',  // Month 13 doesn't exist
      '2026-00-01',  // Month 0 doesn't exist
      '2026-01-00',  // Day 0 doesn't exist
      '2026-01-32',  // January doesn't have 32 days
    ];

    invalidDates.forEach(dateStr => {
      const result = runDm(TEST_DATA_FILE, dateStr);

      assert.notStrictEqual(result.exitCode, 0,
        `Expected script to fail for invalid date: ${dateStr}`);
      assert.match(result.stderr, /invalid calendar date/i,
        `Expected 'invalid calendar date' error for: ${dateStr}`);
    });
  });

  // Test 4: Two events for 2026-12-04
  it('should return exactly two events for 2026-12-04', () => {
    const result = runDm(TEST_DATA_FILE, '2026-12-04');

    assert.strictEqual(result.exitCode, 0,
      `Expected script to succeed\nStderr: ${result.stderr}`);

    const lines = result.stdout.trim().split('\n').filter(line => line);
    assert.strictEqual(lines.length, 2, 'Expected exactly 2 events for 2026-12-04');
    assert.ok(lines.includes('Event 1 on Dec 4'), 'Expected "Event 1 on Dec 4" in output');
    assert.ok(lines.includes('Event 2 on Dec 4'), 'Expected "Event 2 on Dec 4" in output');
  });

  // Bonus test: No events for a date
  it('should succeed with no output when no events found', () => {
    const result = runDm(TEST_DATA_FILE, '2026-12-01');

    assert.strictEqual(result.exitCode, 0,
      'Expected script to succeed even with no events');
    assert.strictEqual(result.stdout.trim(), '',
      'Expected no output when no events found');
  });

  // Bonus test: Wrong number of arguments
  it('should fail with wrong number of arguments', () => {
    // No arguments
    let result;
    try {
      execFileSync('node', [SCRIPT_PATH], { stdio: 'pipe' });
      assert.fail('Expected script to fail with no arguments');
    } catch (error) {
      assert.match(error.stderr.toString(), /expected exactly 2 arguments/i);
    }

    // One argument
    try {
      execFileSync('node', [SCRIPT_PATH, TEST_DATA_FILE], { stdio: 'pipe' });
      assert.fail('Expected script to fail with one argument');
    } catch (error) {
      assert.match(error.stderr.toString(), /expected exactly 2 arguments/i);
    }

    // Three arguments
    try {
      execFileSync('node', [SCRIPT_PATH, TEST_DATA_FILE, '2026-12-04', 'extra'], { stdio: 'pipe' });
      assert.fail('Expected script to fail with three arguments');
    } catch (error) {
      assert.match(error.stderr.toString(), /expected exactly 2 arguments/i);
    }
  });
});
