#!/bin/bash
# Build Harper for AmigaOS 4 (powerpc-unknown-amigaos). Run under Linux or WSL.
#
#   tools/build.sh           release build of harper-cli -> <out>/amigaos/harper-cli
#   tools/build.sh check     cargo check of harper-cli for AmigaOS
#   tools/build.sh dev       unoptimised build, quick to link -> <out>/amigaos-dev/harper-cli
#   tools/build.sh host      the same sources for this computer -> <out>/host/harper-cli
#                            (the reference the tests compare the Amiga's output with)
#   tools/build.sh lock      write Cargo.lock.amigaos again from Harper's lockfile
#   tools/build.sh resident       the resident program -> <out>/amigaos/Harper
#   tools/build.sh resident-host  the same for this computer -> <out>/host/Harper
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
# installed, and it must be of the same build as that library. The image is
# made by tools/sdk-image.sh: the SDK of the clib4 2.6 archive on OS4Depot.
# The rustup toolchain for the AmigaOS build.
toolchain="${RUST_TOOLCHAIN_AMIGA:-amigaos}"
export AMIGA_GCC_IMAGE="${AMIGA_GCC_IMAGE:-harper-os4:clib4-os4depot-2.6}"
echo "== toolchain: $toolchain, compiler image: $AMIGA_GCC_IMAGE"
# The programs hold the names of source files (panic and assert messages).
# Without this they would name this computer's folders and its user.
maps="$HOME=/build $root=/harper-os4"
for map in $maps; do
    RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }--remap-path-prefix=$map"
    cmaps="${cmaps:+$cmaps }-ffile-prefix-map=$map"
done
export RUSTFLAGS
# As in cargo/amigaos.toml, which an environment variable replaces.
export CFLAGS_powerpc_unknown_amigaos="${CFLAGS_powerpc_unknown_amigaos:--mcrt=clib4 -DHAVE_ENDIAN_H -maix-struct-return} $cmaps"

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
        python3 "$root/tools/scrub.py" "$out/amigaos/$program" "$HOME" "$root"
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
    # harper-core's bincode (the stored dictionary) is not in Harper's lockfile.
    sed -i '/^name = "harper-core"$/,/^\]$/ s/^ "ammonia",$/ "ammonia",\n "bincode",/' harper/Cargo.lock
    step "cargo build --release -p harper-cli -p harper-ls (host)"
    alive
    (cd harper && CARGO_TARGET_DIR="$out/host/target" cargo +amigaos build --locked --release -p harper-cli -p harper-ls)
    for program in harper-cli harper-ls; do
        cp "$out/host/target/release/$program" "$out/host/$program"
        step "built $out/host/$program"
    done
    ;;
resident)
    # Harper's lockfile with the patched crates' versions, as a start.
    # Always: a host build writes a lockfile with newer, unpatched versions.
    cp Cargo.lock.amigaos resident/Cargo.lock
    step "cargo build --release, resident/ (AmigaOS)"
    alive
    CARGO_TARGET_DIR="$out/amigaos/resident-target" cargo "+$toolchain" --config "$root/cargo/amigaos.toml" \
        build --release --manifest-path resident/Cargo.toml
    cp "$out/amigaos/resident-target/powerpc-unknown-amigaos/release/Harper" "$out/amigaos/Harper"
    python3 "$root/tools/scrub.py" "$out/amigaos/Harper" "$HOME" "$root"
    step "built $out/amigaos/Harper ($(stat -c %s "$out/amigaos/Harper") bytes)"
    ;;
resident-host)
    cp harper/Cargo.lock resident/Cargo.lock
    step "cargo build --release, resident/ (host)"
    alive
    CARGO_TARGET_DIR="$out/host/resident-target" cargo +amigaos build --release --manifest-path resident/Cargo.toml
    cp "$out/host/resident-target/release/Harper" "$out/host/Harper"
    step "built $out/host/Harper"
    ;;
*)
    echo "usage: tools/build.sh [build|check|dev|host|lock|resident|resident-host]" >&2; exit 2
    ;;
esac
