#!/usr/bin/env python3
"""Write the messages of the harper-ls test session, one file each.

    make.py <docs folder> <output folder>

The session: initialize, open errors.md, answer the server's request for the
configuration (its first request, id 0), ask for the code actions of the
first line, shut down, exit. The configuration names lsdict.words as the
user dictionary, so the server must run in the docs folder; "grammer" is
in that dictionary and must not be reported. The document is sent in the message, so the URI
needs no file behind it and is the same on every machine.
"""
import json
import os
import sys

docs, out = sys.argv[1], sys.argv[2]
os.makedirs(out, exist_ok=True)
uri = "file:///RAM/harper-lsp/errors.md"
text = open(os.path.join(docs, "errors.md"), encoding="utf-8").read()

messages = [
    {"jsonrpc": "2.0", "id": 1, "method": "initialize",
     "params": {"processId": None, "rootUri": None, "capabilities": {}}},
    {"jsonrpc": "2.0", "method": "textDocument/didOpen",
     "params": {"textDocument": {"uri": uri, "languageId": "markdown", "version": 1, "text": text}}},
    {"jsonrpc": "2.0", "id": 0, "result": [{"harper-ls": {"userDictPath": "lsdict.words"}}]},
    {"jsonrpc": "2.0", "id": 2, "method": "textDocument/codeAction",
     "params": {"textDocument": {"uri": uri},
                "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 200}},
                "context": {"diagnostics": []}}},
    {"jsonrpc": "2.0", "id": 3, "method": "shutdown", "params": None},
    {"jsonrpc": "2.0", "method": "exit", "params": None},
]

for number, message in enumerate(messages, 1):
    body = json.dumps(message, ensure_ascii=True).encode("ascii")
    with open(os.path.join(out, "%d.msg" % number), "wb") as f:
        f.write(b"Content-Length: %d\r\n\r\n" % len(body))
        f.write(body)
print("%d messages in %s" % (len(messages), out))
