#!/bin/sh
# Builds the library and the check with rustc alone and runs it. Proves nothing.
set -eu
cd "$(dirname "$0")"
mkdir -p out
rustc --edition 2024 -O -D warnings --crate-type rlib --crate-name pvlib_rattle src/lib.rs -o out/libpvlib_rattle.rlib
rustc --edition 2024 -O -D warnings --crate-name check check/src/main.rs --extern pvlib_rattle=out/libpvlib_rattle.rlib -o out/check
./out/check
