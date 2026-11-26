# Daymark - Multi-Language Event Finder

A portfolio project demonstrating the same CLI application implemented in multiple languages, showcasing different approaches to systems programming and polyglot development.

## What is a Daymark?

A **daymark** is a navigational aid used by mariners during daylight hours - the daytime counterpart of a lighthouse. While lighthouses guide ships at night with their beacons, daymarks are distinctive structures or markers on the coast that help sailors identify their position and navigate safely during the day. They're typically painted in contrasting colors or unique patterns to stand out against the landscape.


## Overview

Daymark is a command-line tool that reads a JSON file containing calendar events and returns all events occurring on a specified date. Each implementation follows the same specification and passes an identical test suite.

**Common Interface:**
```bash
<program> <path/to/events.json> <YYYY-MM-DD>
```

**Example:**
```bash
ruby ruby/dm.rb test_data/set_01.json 2026-12-04
# Output:
# Event 1 on Dec 4
# Event 2 on Dec 4
```

## Implementations

### 1. 💎 Ruby
**Location:** `ruby/`

Pure Ruby implementation with classic scripting elegance.

```bash
# Run
ruby ruby/dm.rb test_data/set_01.json 2026-12-04

# Test
ruby ruby/dm_test.rb
```

**Files:**
- `dm.rb` - CLI with validation
- `logic.rb` - Event finding logic
- `dm_test.rb` - Minitest suite

---

### 2. 🐍 Python
**Location:** `python/`

Idiomatic Python with clear structure and type hints.

```bash
# Run
python3 python/dm.py test_data/set_01.json 2026-12-04

# Test
python3 python/test_dm.py -v
```

**Files:**
- `dm.py` - CLI with validation
- `logic.py` - Event finding logic
- `test_dm.py` - unittest suite

---

### 3. 📜 JavaScript (Node.js)
**Location:** `javascript/`

Modern Node.js implementation using ES6+ features.

```bash
# Run
node javascript/dm.js test_data/set_01.json 2026-12-04

# Test
node javascript/test_dm.js
```

**Files:**
- `dm.js` - CLI with validation
- `logic.js` - Event finding logic
- `test_dm.js` - Node.js test runner suite

**Requirements:** Node.js 18+ (uses built-in test runner)

---

### 4. 🔷 Go
**Location:** `go/`

Strongly-typed Go implementation with explicit error handling.

```bash
# Initialize (first time only)
cd go && go mod init daymark

# Run
go run go/. test_data/set_01.json 2026-12-04

# Test
cd go && go test -v

# Build binary
cd go && go build -o dm
./dm ../test_data/set_01.json 2026-12-04
```

**Files:**
- `dm.go` - Main CLI
- `logic.go` - Event finding logic
- `dm_test.go` - Testing package
- `go.mod` - Module definition

**Requirements:** Go 1.21+

---

### 5. 🦀 Rust
**Location:** `rust/`

High-performance Rust implementation with memory safety guarantees.

```bash
# Install Rust first
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Run
cd rust && cargo run ../test_data/set_01.json 2026-12-04

# Test
cd rust && cargo test

# Build optimized binary
cd rust && cargo build --release
./target/release/dm ../test_data/set_01.json 2026-12-04
```

**Files:**
- `src/main.rs` - CLI entry point
- `src/logic.rs` - Event finding logic
- `tests/integration_test.rs` - Integration tests
- `Cargo.toml` - Package configuration

**Requirements:** Rust 1.70+

---

### 6. 🔥 Python + Rust Hybrid
**Location:** `python_rust/`

Best of both worlds: Python's ease with Rust's performance. The core logic runs in native Rust code called from Python using PyO3.

```bash
# Setup (first time)
cd python_rust
python3 -m venv .venv
source .venv/bin/activate  # or use: source activate.sh
pip install maturin
maturin develop

# Or use the convenience script
source activate.sh

# Run
python python/dm.py ../test_data/set_01.json 2026-12-04

# Test
python python/test_dm.py -v
```

**Files:**
- `src/lib.rs` - Rust core logic with PyO3 bindings
- `python/dm.py` - Python CLI
- `python/test_dm.py` - Python test suite
- `Cargo.toml` - Rust configuration
- `pyproject.toml` - Python package configuration

**Requirements:** Python 3.8+, Rust 1.70+, maturin

**Architecture:**
- Input validation: Python
- Event filtering: Rust (native speed)
- Output formatting: Python

---

## Test Data

All implementations use the same test data: `test_data/set_01.json`

**Test Coverage (identical across all implementations):**
- ✅ File does not exist
- ✅ Date in wrong format (8 test cases)
- ✅ Invalid calendar dates (7 test cases, e.g., 2026-02-30)
- ✅ Two events for 2026-12-04
- ✅ No events for a date
- ✅ Wrong number of arguments

## Project Structure

```
daymark/
├── test_data/
│   └── set_01.json          # Shared test data
├── ruby/
│   ├── dm.rb
│   ├── logic.rb
│   └── dm_test.rb
├── python/
│   ├── dm.py
│   ├── logic.py
│   └── test_dm.py
├── javascript/
│   ├── dm.js
│   ├── logic.js
│   └── test_dm.js
├── go/
│   ├── dm.go
│   ├── logic.go
│   ├── dm_test.go
│   └── go.mod
├── rust/
│   ├── src/
│   │   ├── main.rs
│   │   └── logic.rs
│   ├── tests/
│   │   └── integration_test.rs
│   └── Cargo.toml
├── python_rust/
│   ├── src/
│   │   └── lib.rs           # Rust with PyO3 bindings
│   ├── python/
│   │   ├── dm.py
│   │   └── test_dm.py
│   ├── Cargo.toml
│   ├── pyproject.toml
│   └── activate.sh
└── README.md
```

## Language Comparison

| Language | Lines of Code* | Compilation | Type Safety | Memory Management |
|----------|---------------|-------------|-------------|-------------------|
| Ruby | ~90 | Interpreted | Dynamic | GC |
| Python | ~95 | Interpreted | Dynamic (hints) | GC |
| JavaScript | ~95 | JIT | Dynamic | GC |
| Go | ~140 | Compiled | Static | GC |
| Rust | ~150 | Compiled | Static, strict | Manual (safe) |
| Python+Rust | ~160 | Hybrid | Mixed | Mixed |

*Approximate, excluding tests

## Common Validation

All implementations perform the same validation:
1. Exactly 2 command-line arguments
2. File exists and is readable
3. Date matches `YYYY-MM-DD` format
4. Date is a valid calendar date (rejects 2026-02-30, etc.)

## Event Matching Logic

All implementations use the same algorithm:
```
For each event:
  if event.start <= query_date <= event.end:
    include event
```

## Development Notes

### Why Multiple Languages?

This project demonstrates:
- **Polyglot proficiency** - Same problem, different idioms
- **Language trade-offs** - Comparing ergonomics, performance, safety
- **Testing across languages** - Consistent test coverage in different frameworks
- **CLI development patterns** - Argument parsing, error handling, exit codes
- **FFI/interop** - Python calling Rust via PyO3

### Design Decisions

- **Shared test data**: Ensures consistency across implementations
- **Identical CLI interface**: Drop-in replacements for each other
- **Minimal dependencies**: Mostly standard libraries (except Rust Cargo crates)
- **Clear separation**: CLI validation vs. business logic
- **Comprehensive testing**: Same 6 test categories, 20+ assertions each

## Quick Start

Try all implementations with one command:

```bash
# Test everything (requires all runtimes installed)
for lang in ruby python javascript go rust; do
  case $lang in
    ruby) ruby ruby/dm.rb test_data/set_01.json 2026-12-04 ;;
    python) python3 python/dm.py test_data/set_01.json 2026-12-04 ;;
    javascript) node javascript/dm.js test_data/set_01.json 2026-12-04 ;;
    go) (cd go && go run . ../test_data/set_01.json 2026-12-04) ;;
    rust) (cd rust && cargo run -q ../test_data/set_01.json 2026-12-04) ;;
  esac
done
```

## License

MIT License - See LICENSE file

## Author

Portfolio project demonstrating multi-language development skills.
