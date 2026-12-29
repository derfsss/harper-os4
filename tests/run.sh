#!/bin/bash
# Compare harper-cli on AmigaOS with the host build of the same sources.
#
#   tests/run.sh prepare   run every case of tests/cases.txt with the host build
#                          and write the AmigaDOS script that runs them on the Amiga
#   tests/run.sh compare   compare the outputs fetched from the Amiga
#
# Files, under <out>/tests (<out> is $HARPER_OS4_BUILD, or build/):
#   host/<name>.out     host output (prepare)
#   run-tests           AmigaDOS script (prepare): copy it, tests/docs and
#                       harper-cli to SYS:Test/harper, then `Execute SYS:Test/harper/run-tests`
#   amiga/<name>.out    the Amiga's SYS:Test/harper/out, fetched back (by hand or DevHub)
# See tests/README.md.
set -euo pipefail

root="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
out="${HARPER_OS4_BUILD:-$root/build}"
t="$out/tests"
amiga_dir="${HARPER_AMIGA_DIR:-SYS:Test/harper}"

cases() { grep -v '^\s*#' "$root/tests/cases.txt" | grep -v '^\s*$'; }

case "${1:-}" in
prepare)
    host="$out/host/harper-cli"
    [ -x "$host" ] || { echo "no host build: run tools/build.sh host" >&2; exit 1; }
    rm -rf "$t/host"; mkdir -p "$t/host" "$t/amiga"
    {
        echo "FailAt 21"
        echo "MakeDir $amiga_dir/out"
        echo "CD $amiga_dir/docs"
    } > "$t/run-tests"
    n=0
    while read -r name args; do
        n=$((n + 1))
        echo "== $(date +%H:%M:%S) host: $name"
        # lint exits 1 when it finds something: not a failure of the test.
        (cd "$root/tests/docs" && HARPER_PLAIN_TEXT=1 "$host" $args \
            > "$t/host/$name.out" 2> "$t/host/$name.err") || true
        {
            echo "Echo \"== $name\""
            echo "$amiga_dir/harper-cli $args >$amiga_dir/out/$name.out *>$amiga_dir/out/$name.err"
        } >> "$t/run-tests"
    done < <(cases)
    echo "Echo \"== done\"" >> "$t/run-tests"
    echo "== $n cases; Amiga script: $t/run-tests"
    ;;
compare)
    pass=0; fail=0
    while read -r name args; do
        if [ ! -f "$t/amiga/$name.out" ]; then
            echo "MISSING  $name"; fail=$((fail + 1))
        elif cmp -s "$t/host/$name.out" "$t/amiga/$name.out"; then
            echo "same     $name ($(stat -c %s "$t/host/$name.out") bytes)"; pass=$((pass + 1))
        else
            echo "DIFFERS  $name"; fail=$((fail + 1))
            diff "$t/host/$name.out" "$t/amiga/$name.out" | head -6 | cut -c1-160 || true
            [ -s "$t/amiga/$name.err" ] && head -4 "$t/amiga/$name.err" | cut -c1-200
        fi
    done < <(cases)
    echo "== $pass the same, $fail not"
    [ "$fail" = 0 ]
    ;;
*)
    echo "usage: tests/run.sh prepare|compare" >&2; exit 2
    ;;
esac
