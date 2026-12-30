#!/bin/bash
# The resident Harper's commands with the host build: writes host.out in
# <out>/tests/resident, the Amiga's command file next to it, and compares
# the findings with harper-cli's.
#
#     tests/resident/host.sh        (HARPER_OS4_BUILD names the build folder)
set -eo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
build=${HARPER_OS4_BUILD:-$root/build}
t=$build/tests/resident
docs=$root/tests/docs
mkdir -p "$t/tmp"
rm -f "$t/tmp/"*

echo "== commands"
python3 "$root/tests/resident/make.py" "$root/tests/resident/commands.txt" "$t/commands.batch" T:
python3 "$root/tests/resident/make.py" "$root/tests/resident/commands.txt" "$t/commands-host.batch" "$t/tmp/"

echo "== batch"
cd "$docs"
"$build/host/Harper" BATCH="$t/commands-host.batch" USERDICT="$t/tmp/harper-test-dict.txt" > "$t/host-raw.out"
# The commands as the Amiga has them, so that the two outputs can be compared.
LC_ALL=C sed "s|$t/tmp/|T:|" "$t/host-raw.out" > "$t/host.out"
# The file names the answers do not hold; the files themselves are compared.
cp "$t/tmp/harper-report.txt" "$t/host-report.txt"
cp "$t/tmp/harper-saved.txt" "$t/host-saved.txt"
cp "$t/tmp/harper-findings.txt" "$t/host-findings.txt"
echo "$(grep -c '^> ' "$t/host.out") commands, $(grep -c '^rc 0' "$t/host.out") with rc 0"

echo "== findings against harper-cli"
python3 "$root/tests/resident/oracle.py" "$build/host/Harper" "$build/host/harper-cli" "$docs" "$t/tmp" \
    errors.md demo.md accents.md typography.md latin1.txt
echo "== done"
