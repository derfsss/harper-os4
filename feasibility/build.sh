#!/bin/bash
# Build the feasibility tests. Run under Linux or WSL.
#
#   feasibility/build.sh warm        harper-warm for AmigaOS
#   feasibility/build.sh warm-host   harper-warm for this computer
#   feasibility/build.sh feas        feas for AmigaOS
#
# Output in <out>/feasibility/, <out> as for tools/build.sh.
set -euo pipefail
root="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
out="${HARPER_OS4_BUILD:-$root/build}/feasibility"
toolchain="${RUST_TOOLCHAIN_AMIGA:-amigaos}"
export AMIGA_GCC_IMAGE="${AMIGA_GCC_IMAGE:-clib4-dev:os4-gcc15}"
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
mkdir -p "$out"
step() { echo "== $(date +%H:%M:%S) $*"; }
alive() { while sleep 60; do echo "   $(date +%H:%M:%S) still building"; done & alive_pid=$!; }
alive_pid=
trap '[ -n "$alive_pid" ] && kill "$alive_pid" 2>/dev/null' EXIT

# cargo/amigaos.toml has paths relative to the repository root: run there.
cd "$root"
case "${1:-}" in
warm)
    # Harper's lockfile with the patched crates' versions, as a start.
    # Always: a host build writes a lockfile with newer, unpatched versions.
    cp Cargo.lock.amigaos feasibility/harper-warm/Cargo.lock
    step "harper-warm (AmigaOS, toolchain $toolchain)"; alive
    CARGO_TARGET_DIR="$out/warm-target" cargo "+$toolchain" --config cargo/amigaos.toml \
        build --release --manifest-path feasibility/harper-warm/Cargo.toml
    cp "$out/warm-target/powerpc-unknown-amigaos/release/harper-warm" "$out/harper-warm"
    step "built $out/harper-warm ($(stat -c %s "$out/harper-warm") bytes)"
    ;;
warm-host)
    step "harper-warm (host)"; alive
    CARGO_TARGET_DIR="$out/warm-host-target" cargo +amigaos \
        build --release --manifest-path feasibility/harper-warm/Cargo.toml
    cp "$out/warm-host-target/release/harper-warm" "$out/harper-warm-host"
    step "built $out/harper-warm-host"
    ;;
feas)
    step "feas (AmigaOS, toolchain $toolchain)"; alive
    CARGO_TARGET_DIR="$out/feas-target" cargo "+$toolchain" --config cargo/amigaos.toml \
        build --release --manifest-path feasibility/feas/Cargo.toml
    cp "$out/feas-target/powerpc-unknown-amigaos/release/feas" "$out/feas"
    step "built $out/feas ($(stat -c %s "$out/feas") bytes)"
    ;;
*)
    echo "usage: feasibility/build.sh warm|warm-host|feas" >&2; exit 2 ;;
esac
