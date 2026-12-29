#!/bin/bash
# Compare harper-cli on AmigaOS with the host build of the same sources.
#
#   tests/run.sh prepare   run every case of tests/cases.txt with the host build
#                          and write the AmigaDOS script that runs them on the Amiga
#   tests/run.sh compare   compare the outputs fetched from the Amiga
#
# Files, under <out>/tests (<out> is $HARPER_OS4_BUILD, or build/):
#   host/<name>.out     host output (prepare)
#   run-tests           AmigaDOS script (prepare), in ISO 8859-1: copy it,
#                       tests/docs and harper-cli to SYS:Test/harper, then
#                       `Execute SYS:Test/harper/run-tests`
#   amiga/<name>.out    the Amiga's SYS:Test/harper/out, fetched back (by hand or DevHub)
# See tests/README.md.
set -euo pipefail

root="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
out="${HARPER_OS4_BUILD:-$root/build}"
t="$out/tests"
amiga_dir="${HARPER_AMIGA_DIR:-SYS:Test/harper}"
# A file whose name has a letter outside ASCII. It is made for the run on both
# sides, so that no tool has to carry the name across.
accent_name="café.md"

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
        echo "Copy errors.md $accent_name"
    } > "$t/run-tests.utf8"
    cp "$root/tests/docs/errors.md" "$root/tests/docs/$accent_name"
    trap 'rm -f "$root/tests/docs/$accent_name"' EXIT
    n=0
    while read -r name args; do
        n=$((n + 1))
        host_args="$args"
        case "$args" in
        *" || "*) host_args="${args#* || }"; args="${args%% || *}" ;;
        esac
        echo "== $(date +%H:%M:%S) host: $name"
        # lint exits 1 when it finds something: not a failure of the test.
        # eval: the arguments are written as a shell takes them (quotes, <).
        (cd "$root/tests/docs" && eval "HARPER_PLAIN_TEXT=1 \"\$host\" $host_args" \
            > "$t/host/$name.out" 2> "$t/host/$name.err") || true
        {
            echo "Echo \"== $name\""
            echo "$amiga_dir/harper-cli $args >$amiga_dir/out/$name.out *>$amiga_dir/out/$name.err"
        } >> "$t/run-tests.utf8"
    done < <(cases)
    {
        echo "Delete $accent_name QUIET"
        echo "Echo \"== done\""
    } >> "$t/run-tests.utf8"
    iconv -f UTF-8 -t ISO-8859-1 "$t/run-tests.utf8" > "$t/run-tests"
    rm "$t/run-tests.utf8"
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
    # Equal outputs do not show that the encoding is right, as both builds
    # convert. Output is ISO 8859-1, so it must hold no UTF-8 sequence; JSON
    # is ASCII.
    bad=0
    while read -r name args; do
        f="$t/amiga/$name.out"
        [ -f "$f" ] || continue
        case "$args" in
        *"--format json"*) pattern='[\x80-\xFF]'; what="a byte outside ASCII" ;;
        *) pattern='[\xC2-\xF4][\x80-\xBF]'; what="a UTF-8 sequence" ;;
        esac
        if LC_ALL=C grep -qP "$pattern" "$f"; then
            echo "ENCODING $name: $what"; bad=$((bad + 1))
        fi
    done < <(cases)
    echo "== encoding: $bad wrong"
    [ "$fail" = 0 ] && [ "$bad" = 0 ]
    ;;
*)
    echo "usage: tests/run.sh prepare|compare" >&2; exit 2
    ;;
esac
