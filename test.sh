#!/bin/sh
# Compares the numbers with pvlib's, with rustc alone, on any system. Proves nothing.
set -eu
cd "$(dirname "$0")"
python3 tools/as_rust.py out/src
rustc --edition 2024 -O --crate-type rlib --crate-name pvlib_rattle out/src/lib.rs -o out/libpvlib_rattle.rlib
rustc --edition 2024 -O -D warnings --crate-name check check/src/main.rs --extern pvlib_rattle=out/libpvlib_rattle.rlib -o out/check
./out/check
