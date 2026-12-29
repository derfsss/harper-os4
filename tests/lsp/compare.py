#!/usr/bin/env python3
"""Compare what harper-ls wrote in the test session on two machines.

    compare.py <host output> <Amiga output> [<word>...]

The messages are compared as JSON, in the order they were written. The words
("grammer" when none is given) are in the dictionaries the configuration
names: if the Amiga reports one, the configuration was not applied.
"""
import json
import sys


def messages(path):
    data = open(path, "rb").read()
    found = []
    at = 0
    while at < len(data):
        end = data.index(b"\r\n\r\n", at)
        length = None
        for line in data[at:end].split(b"\r\n"):
            name, _, value = line.partition(b":")
            if name.strip().lower() == b"content-length":
                length = int(value)
        if length is None:
            raise SystemExit("%s: a header without Content-Length at byte %d" % (path, at))
        body = data[end + 4:end + 4 + length]
        if len(body) != length:
            raise SystemExit("%s: the last message is cut off" % path)
        found.append(json.loads(body.decode("utf-8")))
        at = end + 4 + length
    return found


host, amiga = messages(sys.argv[1]), messages(sys.argv[2])
print("host: %d messages, Amiga: %d messages" % (len(host), len(amiga)))
wrong = 0
for number in range(max(len(host), len(amiga))):
    a = host[number] if number < len(host) else None
    b = amiga[number] if number < len(amiga) else None
    what = (a or b).get("method") or "answer %s" % (a or b).get("id")
    if a == b:
        print("same     %d %s" % (number + 1, what))
    else:
        wrong += 1
        print("DIFFERS  %d %s" % (number + 1, what))
        print("  host:  %s" % json.dumps(a, sort_keys=True)[:300])
        print("  Amiga: %s" % json.dumps(b, sort_keys=True)[:300])
diagnostics = sum(len(m.get("params", {}).get("diagnostics", [])) for m in amiga
                  if m.get("method") == "textDocument/publishDiagnostics")
words = sys.argv[3:] or ["grammer"]
ignored = not [word for word in words if word in json.dumps(amiga)]
print("== %d not the same; the Amiga sent %d diagnostics; configuration applied: %s"
      % (wrong, diagnostics, ignored))
sys.exit(1 if wrong or not diagnostics or not ignored else 0)
