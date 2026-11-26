#!/bin/bash
# Convenience script to activate the virtual environment
source "$(dirname "$0")/.venv/bin/activate"
source "$HOME/.cargo/env"
echo "✓ Virtual environment activated"
echo "✓ Rust/Cargo environment loaded"
echo ""
echo "You can now run:"
echo "  python python/dm.py ../test_data/set_01.json 2026-12-04"
echo "  python python/test_dm.py"
