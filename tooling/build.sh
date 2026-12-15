#!/usr/bin/env bash
# Builds everything and packs it into one installer: dist/KelpSetup.exe
set -e; cd "$(dirname "$0")/.."
# Keeps this PC's folder names, and so the builder's user name, out of the programs.
H="$(cygpath -w "${CARGO_HOME:-$HOME/.cargo}")"; W="$(cygpath -w "$PWD")"; S="$(rustc --print sysroot)"
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$H=cargo"$'\x1f'"--remap-path-prefix=$W=kelp"$'\x1f'"--remap-path-prefix=$S=rust"
cargo build --release --target-dir target/ship -p kelp -p kelp-cli -p kelp-setup
R=target/ship/release
MSYS2_ARG_CONV_EXCL="*" "$R/KelpSetup.exe" /pack dist/KelpSetup.exe "Kelp.exe=$R/KelpApp.exe" "bin\\kelp.exe=$R/kelp.exe" "LICENSE.txt=LICENSE" "THIRD-PARTY.txt=THIRD-PARTY.txt"
ls -l dist
