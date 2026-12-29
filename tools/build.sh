#!/bin/bash
# Build Harper for AmigaOS 4 (powerpc-unknown-amigaos). Run under Linux or WSL.
#
#   tools/build.sh           release build of harper-cli -> <out>/amigaos/harper-cli
#   tools/build.sh check     cargo check of harper-cli for AmigaOS
#   tools/build.sh dev       unoptimised build, quick to link -> <out>/amigaos-dev/harper-cli
#   tools/build.sh host      the same sources for this computer -> <out>/host/harper-cli
#                            (the reference the tests compare the Amiga's output with)
#   tools/build.sh lock      write Cargo.lock.amigaos again from Harper's lockfile
#
# <out> is $HARPER_OS4_BUILD, or build/ in the repository.
# Needs the rustup toolchain `amigaos` and ppc-amigaos-gcc (installed, or the
# Docker image named in amigaos4/tools/ppc-amigaos-gcc). See README.md.
set -euo pipefail

root="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
mode="${1:-build}"
out="${HARPER_OS4_BUILD:-$root/build}"
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
cd "$root"

step() { echo "== $(date +%H:%M:%S) $*"; }

# Cargo prints nothing during the last, long steps of a release build.
alive() {
    while sleep 60; do echo "   $(date +%H:%M:%S) still building"; done &
    alive_pid=$!
}

# The date in the program's $VER string.
HARPER_BUILD_DATE="$(date +%-d.%-m.%Y)"
export HARPER_BUILD_DATE
# The port's own version: 1.<number of commits of this repository>.
HARPER_PORT_VERSION="1.$(git rev-list --count HEAD)"
export HARPER_PORT_VERSION
echo "== version: $HARPER_PORT_VERSION ($HARPER_BUILD_DATE)"
# The compiler image the linker wrapper uses. The clib4 SDK in it is linked
# into the program, so it decides the pthread code, whatever clib4.library is
# installed. clib4-dev:os4-gcc15 is a local image with the clib4 2.6 SDK.
# The rustup toolchain for the AmigaOS build.
toolchain="${RUST_TOOLCHAIN_AMIGA:-amigaos}"
export AMIGA_GCC_IMAGE="${AMIGA_GCC_IMAGE:-clib4-dev:os4-gcc15}"
echo "== toolchain: $toolchain, compiler image: $AMIGA_GCC_IMAGE"

[ -f harper/Cargo.toml ] && [ -x amigaos4/tools/ppc-amigaos-gcc ] || {
    echo "submodules missing: run git submodule update --init" >&2; exit 1; }

# Harper's own files are changed only by patches/harper-amigaos.patch.
patch="$root/patches/harper-amigaos.patch"
if [ -s "$patch" ]; then
    if git -C harper apply --reverse --check "$patch" 2>/dev/null; then
        step "patches/harper-amigaos.patch is applied"
    elif git -C harper apply --check "$patch" 2>/dev/null; then
        step "applying patches/harper-amigaos.patch"
        git -C harper apply "$patch"
    else
        step "harper/ differs from patches/harper-amigaos.patch (run tools/refresh-patch.sh when done)"
    fi
fi

alive_pid=
cleanup() {
    [ -n "$alive_pid" ] && kill "$alive_pid" 2>/dev/null
    git -C "$root/harper" checkout -q Cargo.lock
}
trap cleanup EXIT

amiga_cargo() {
    (cd harper && CARGO_TARGET_DIR="$out/amigaos/target" \
        cargo "+$toolchain" --config "$root/cargo/amigaos.toml" "$@")
}

case "$mode" in
lock)
    step "pinning libc to the patched version"
    amiga_cargo update -p libc --precise 0.2.189
    step "pinning tokio and open to the patched versions"
    amiga_cargo update -p tokio --precise 1.54.1
    amiga_cargo update -p open --precise 5.4.5
    cp harper/Cargo.lock Cargo.lock.amigaos
    step "wrote Cargo.lock.amigaos"
    ;;
check)
    cp Cargo.lock.amigaos harper/Cargo.lock
    step "cargo check -p harper-cli -p harper-ls (AmigaOS)"
    amiga_cargo check --locked -p harper-cli -p harper-ls
    step "check passed"
    ;;
build)
    cp Cargo.lock.amigaos harper/Cargo.lock
    step "cargo build --release -p harper-cli -p harper-ls (AmigaOS)"
    alive
    amiga_cargo build --locked --release -p harper-cli -p harper-ls
    for program in harper-cli harper-ls; do
        cp "$out/amigaos/target/powerpc-unknown-amigaos/release/$program" "$out/amigaos/$program"
        step "built $out/amigaos/$program ($(stat -c %s "$out/amigaos/$program") bytes)"
    done
    ;;
dev)
    cp Cargo.lock.amigaos harper/Cargo.lock
    step "cargo build -p harper-cli (AmigaOS, unoptimised)"
    alive
    (cd harper && CARGO_TARGET_DIR="$out/amigaos-dev/target" \
        cargo "+$toolchain" --config "$root/cargo/amigaos.toml" --config 'profile.dev.debug="line-tables-only"' \
        build --locked -p harper-cli)
    cp "$out/amigaos-dev/target/powerpc-unknown-amigaos/debug/harper-cli" "$out/amigaos-dev/harper-cli"
    step "built $out/amigaos-dev/harper-cli ($(stat -c %s "$out/amigaos-dev/harper-cli") bytes)"
    ;;
host)
    # The same compiler and Harper's own lockfile; none of the AmigaOS settings.
    step "cargo build --release -p harper-cli -p harper-ls (host)"
    alive
    (cd harper && CARGO_TARGET_DIR="$out/host/target" cargo +amigaos build --locked --release -p harper-cli -p harper-ls)
    for program in harper-cli harper-ls; do
        cp "$out/host/target/release/$program" "$out/host/$program"
        step "built $out/host/$program"
    done
    ;;
*)
    echo "usage: tools/build.sh [build|check|dev|host|lock]" >&2; exit 2
    ;;
esac
