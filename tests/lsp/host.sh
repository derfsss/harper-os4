#!/bin/bash
# Run the harper-ls test sessions with the host build: standard input and
# output, TCP, and the session with paths. Writes host.out, host-tcp.out and
# host-paths.out next to the messages.
#
#     tests/lsp/host.sh        (HARPER_OS4_BUILD names the build folder)
set -eo pipefail
root=$(cd "$(dirname "$0")/../.." && pwd)
build=${HARPER_OS4_BUILD:-$root/build}
t=$build/tests/lsp
ls=$build/host/harper-ls
docs=$root/tests/docs
amiga=${HARPER_AMIGA_DIR:-SYS:Test/harper}
mkdir -p "$t"

files() { for n in 1 2 3 4 5 6; do echo "$1/$n.msg"; done; }

echo "== messages"
python3 "$root/tests/lsp/make.py" "$docs" "$t/msg"
# The Amiga's messages of the paths session: file:///Volume/drawer is the URI
# of Volume:drawer.
uri=file:///$(echo "$amiga" | sed 's|:|/|')/docs
python3 "$root/tests/lsp/make.py" "$docs" "$t/msg-paths" "$uri" userdict.txt "$amiga/docs/lsdict2.words"
# The host's: the same dictionaries, but lsdict.words for userdict.txt, which
# is ISO 8859-1 and only readable on AmigaOS.
python3 "$root/tests/lsp/make.py" "$docs" "$t/msg-paths-host" "file://$docs" lsdict.words "$docs/lsdict2.words"

echo "== standard input and output"
cd "$docs"
python3 "$root/tests/lsp/feed.py" - 2 $(files "$t/msg") | timeout 60 "$ls" --stdio > "$t/host.out" 2> "$t/host.err"
python3 "$root/tests/lsp/compare.py" "$t/host.out" "$t/host.out" | tail -1

echo "== TCP"
timeout 120 "$ls" > /dev/null 2> "$t/host-tcp.err" &
python3 "$root/tests/lsp/tcp.py" "$t/host-tcp.out" 3 $(files "$t/msg") | tail -1
wait || true
python3 "$root/tests/lsp/compare.py" "$t/host.out" "$t/host-tcp.out" | tail -1

echo "== paths (started outside the workspace)"
cd /tmp
python3 "$root/tests/lsp/feed.py" - 2 $(files "$t/msg-paths-host") | timeout 60 "$ls" --stdio > "$t/host-paths.out" 2> "$t/host-paths.err"
python3 "$root/tests/lsp/compare.py" "$t/host-paths.out" "$t/host-paths.out" grammer becuase | tail -1
cat "$t"/host*.err
echo "== done"
