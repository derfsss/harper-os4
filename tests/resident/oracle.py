"""Compare the resident Harper's findings with harper-cli's for the same files.

    oracle.py <Harper> <harper-cli> <docs folder> <work folder> <file>...

Both are the host builds. For each file harper-cli's JSON report is the
reference: line, column, length, rule, kind, number of suggestions, message.
"""
import json
import os
import subprocess
import sys

harper, cli, docs, work = sys.argv[1:5]
files = sys.argv[5:]

ASCII = {0x2018: "'", 0x2019: "'", 0x201a: "'", 0x2032: "'", 0x2b9: "'",
         0x201c: '"', 0x201d: '"', 0x201e: '"', 0x2033: '"',
         0x2212: "-", 0x2500: "-", 0x2026: "...", 0x2192: "->", 0x2190: "<-", 0x2194: "<->"}


def amiga(text):
    """Text as Harper answers it: the table of engine.rs, amiga_bytes."""
    out = []
    for c in text:
        n = ord(c)
        if n < 0x80 or 0xa0 <= n <= 0xff:
            out.append(c)
        elif n in ASCII:
            out.append(ASCII[n])
        elif 0x2010 <= n <= 0x2015:
            out.append("-")
        elif n == 0x2022:
            out.append("\xb7")
        elif 0x2002 <= n <= 0x200a or n == 0x202f:
            out.append(" ")
        elif 0x200b <= n <= 0x200f or n in (0x2060, 0xfeff) or 0xfe00 <= n <= 0xfe0f:
            pass
        else:
            out.append("?")
    return "".join(out)


def answers(commands):
    batch = os.path.join(work, "oracle.batch")
    open(batch, "wb").write("\n".join(commands).encode("iso-8859-1") + b"\n")
    out = subprocess.run([harper, "BATCH=" + batch, "USERDICT=" + os.path.join(work, "no-dictionary")],
                         cwd=docs, capture_output=True, check=True).stdout.decode("iso-8859-1")
    result = []
    for block in out.split("> ")[1:]:
        lines = block.split("\n")
        rc = int(lines[1].split()[1])
        result.append((rc, lines[2][2:] if len(lines) > 2 and lines[2].startswith("= ") else None))
    return result


failed = 0
for name in files:
    report = subprocess.run([cli, "lint", "--format", "json", "--user-dict-path", os.path.join(work, "no-dictionary"), name],
                            cwd=docs, capture_output=True, env=dict(os.environ, HARPER_PLAIN_TEXT="1")).stdout
    lints = json.loads(report)[0]["lints"]
    want = sorted((l["line"], l["column"], l["span"]["char_end"] - l["span"]["char_start"], l["rule"], l["kind"].replace(" ", ""),
                   len(l["suggestions"]), amiga(l["message"]).replace("\n", " ")) for l in lints)
    count = int(answers(["CHECK " + name])[0][1])
    got = []
    for rc, text in answers(["CHECK " + name] + ["FINDING %d" % n for n in range(1, count + 1)])[1:]:
        f = text.split(" ", 6)
        got.append((int(f[0]), int(f[1]), int(f[2]), f[3], f[4], int(f[5]), f[6]))
    same = sorted(got) == want
    failed += not same
    print("%s %s: %d findings, harper-cli %d" % ("PASS" if same else "FAIL", name, len(got), len(want)))
    if not same:
        for item in sorted(set(want) ^ set(got)):
            print("   ", "only harper-cli:" if item in want else "only Harper:    ", item)
print("oracle: %d of %d files the same" % (len(files) - failed, len(files)))
sys.exit(1 if failed else 0)
