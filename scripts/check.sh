#!/bin/sh
set -eu

CDPATH= cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
unset HASHVAULT_WALLET

cargo fmt --all -- --check
cargo build --locked --offline
cargo build --release --locked --offline
cargo clippy --all-targets --locked --offline -- -D warnings
cargo test --locked --offline

printf '%s\n' 'Running PTY smoke tests in offline demo mode'
HASHVAULT_TUI_BINARY="$CARGO_TARGET_DIR/release/hashvault-tui" \
    HASHVAULT_TEST_GRAPHICS=cell \
    python3 tests/pty_shell.py
