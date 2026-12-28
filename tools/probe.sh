#!/bin/bash
# Build one of the small test programs in probes/ for AmigaOS and for the host.
#   tools/probe.sh tsprobe   -> <out>/probes/tsprobe/{amigaos,host}/tsprobe
# RUST_TOOLCHAIN_AMIGA names another rustup toolchain than `amigaos`; its
# build then goes to <out>/probes/<name>/<toolchain>/.
set -euo pipefail
root="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
out="${HARPER_OS4_BUILD:-$root/build}"
name="${1:?usage: tools/probe.sh <name>}"
tc="${RUST_TOOLCHAIN_AMIGA:-amigaos}"
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
cd "$root/probes/$name"
step() { echo "== $(date +%H:%M:%S) $*"; }
d="$out/probes/$name"
step "$name: AmigaOS build with toolchain $tc"
CARGO_TARGET_DIR="$d/$tc/target" cargo "+$tc" --config "$root/cargo/amigaos.toml" build
cp "$d/$tc/target/powerpc-unknown-amigaos/debug/$name" "$d/$tc/$name"
step "$name: host build"
CARGO_TARGET_DIR="$d/host/target" cargo "+$tc" build
cp "$d/host/target/debug/$name" "$d/host/$name"
step "built $d/$tc/$name ($(stat -c %s "$d/$tc/$name") bytes) and $d/host/$name"
