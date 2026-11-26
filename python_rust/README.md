# Python + Rust Hybrid Implementation

This implementation demonstrates calling Rust functions from Python for high-performance event processing.

## Architecture

- **Rust (src/lib.rs)**: Core logic implemented in Rust using PyO3 for Python bindings
- **Python (python/dm.py)**: CLI interface that validates inputs and calls Rust functions
- **Tests (python/test_dm.py)**: Same test suite as other implementations

## Setup

### Prerequisites

1. Install Rust:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. Install Python 3.8+

3. Install maturin (Python package builder for Rust):
   ```bash
   pip install maturin
   ```

### Build the Rust extension

```bash
# Development build (installs in current Python environment)
maturin develop

# Or build a wheel
maturin build --release
```

## Usage

```bash
# Run the script
python python/dm.py ../test_data/set_01.json 2026-12-04

# Run tests
python python/test_dm.py -v
```

## Why Rust?

- **Performance**: The event filtering logic runs at native speed
- **Memory Safety**: Rust's guarantees prevent common bugs
- **Easy Integration**: PyO3 makes Rust functions accessible from Python
- **Best of Both Worlds**: Python's ease of use with Rust's performance

## How It Works

1. Python CLI validates inputs (file existence, date format)
2. Core logic (`find_events`) is implemented in Rust for performance
3. PyO3 creates Python bindings automatically
4. Python code calls `daymark_rust.find_events()` seamlessly
