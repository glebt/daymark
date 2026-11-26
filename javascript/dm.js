#!/usr/bin/env node

const fs = require('fs');
const path = require('path');
const { findEvents } = require('./logic');

/**
 * Print usage information and exit with error code.
 */
function usageAndExit(message) {
  if (message) {
    console.error(`Error: ${message}`);
  }
  console.error(`Usage: ${path.basename(process.argv[1])} <path/to/existing/file> <date in format: YYYY-MM-DD>`);
  process.exit(1);
}

/**
 * Validate that a date string is in YYYY-MM-DD format.
 */
function isValidFormat(dateStr) {
  return /^\d{4}-\d{2}-\d{2}$/.test(dateStr);
}

/**
 * Validate that a date string represents a real calendar date.
 */
function isValidCalendarDate(dateStr) {
  const date = new Date(dateStr);

  // Check if date is valid
  if (isNaN(date.getTime())) {
    return false;
  }

  // Check if the date string matches the parsed date
  // (catches cases like 2026-02-30 which JS would parse as 2026-03-02)
  const isoString = date.toISOString().split('T')[0];
  return isoString === dateStr;
}

function main() {
  // 1. Exactly two arguments
  const args = process.argv.slice(2);
  if (args.length !== 2) {
    usageAndExit(`expected exactly 2 arguments, got ${args.length}`);
  }

  const [fileName, dateStr] = args;

  // 2. File exists
  if (!fs.existsSync(fileName) || !fs.statSync(fileName).isFile()) {
    usageAndExit(`file not found: ${fileName}`);
  }

  // 3. Date is in YYYY-MM-DD format
  if (!isValidFormat(dateStr)) {
    usageAndExit(`date must be in YYYY-MM-DD format, got: ${dateStr}`);
  }

  // 4. Date is a real calendar date
  if (!isValidCalendarDate(dateStr)) {
    usageAndExit(`invalid calendar date: ${dateStr}`);
  }

  // Find and print events
  const events = findEvents(fileName, dateStr);
  events.forEach(event => {
    console.log(event.title);
  });
}

if (require.main === module) {
  main();
}

module.exports = { main, usageAndExit, isValidFormat, isValidCalendarDate };
