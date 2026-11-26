#!/usr/bin/env python3
"""
Python CLI that calls Rust functions for event finding.
"""

import sys
import os
import re
from datetime import datetime

try:
    import daymark_rust
except ImportError:
    print("Error: daymark_rust module not found.", file=sys.stderr)
    print("Please build the Rust extension first:", file=sys.stderr)
    print("  maturin develop", file=sys.stderr)
    sys.exit(1)


def usage_and_exit(message=None):
    """Print usage information and exit with error code."""
    if message:
        print(f"Error: {message}", file=sys.stderr)
    print(f"Usage: {os.path.basename(sys.argv[0])} <path/to/existing/file> <date in format: YYYY-MM-DD>",
          file=sys.stderr)
    sys.exit(1)


def main():
    # 1. Exactly two arguments
    if len(sys.argv) != 3:
        usage_and_exit(f"expected exactly 2 arguments, got {len(sys.argv) - 1}")

    file_name, date_str = sys.argv[1], sys.argv[2]

    # 2. File exists
    if not os.path.isfile(file_name):
        usage_and_exit(f"file not found: {file_name}")

    # 3. Date is in YYYY-MM-DD format (and is a real calendar date)
    if not re.match(r'^\d{4}-\d{2}-\d{2}$', date_str):
        usage_and_exit(f"date must be in YYYY-MM-DD format, got: {date_str}")

    try:
        datetime.strptime(date_str, "%Y-%m-%d")
    except ValueError:
        usage_and_exit(f"invalid calendar date: {date_str}")

    # Find and print events using Rust function
    try:
        events = daymark_rust.find_events(file_name, date_str)
        for event in events:
            print(event.title)
    except Exception as e:
        print(f"Error: {e}", file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
