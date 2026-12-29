# Harper for AmigaOS 4

A grammar and spelling checker for English text by Automattic, ported to
AmigaOS 4 by Richard Gibbs with help from Claude, Anthropic's AI agent.

`harper-cli` is the command-line program of
[Harper](https://github.com/Automattic/harper) 3.4.0 and `harper-ls` its
language server. They work offline: the dictionary and the language models
are inside each program.

## Requirements

- AmigaOS 4.1 Final Edition.
- `clib4.library` 2.6 or newer in `LIBS:`.
- About 70 MB on disk for each program, and about 170 MB of free memory
  while one runs (measured with the Linux build). Tested on an AmigaOne X5000 and on QEMU (AmigaOne).

## Installation

Copy `harper-cli` to a drawer in your command path, such as `C:`.

## Use

From a Shell:

```
harper-cli lint letter.md
harper-cli lint --format compact letter.md notes.txt
harper-cli lint --dialect british source.c
harper-cli lint #?.md Work:Docs
harper-cli lint --help
```

`lint` checks Markdown and plain text, and the comments of source files in
more than 25 programming languages. It returns 0 when it finds nothing, 5 (WARN)
when it finds something and 20 when it fails, so a script can use `IF WARN`.
It takes files, drawers and AmigaDOS patterns; without a name it reads
standard input.

Text may be UTF-8 or ISO 8859-1, the character set of AmigaOS editors. That
holds for files, dictionaries, file names and text on the command line.

Other commands: `annotate`, `spans`, `metadata`, `nominal-phrases`, `words`.
`harper-cli help` lists them all.

Words you want accepted go in `ENVARC:Harper/dictionary.txt`, one word per
line.

## Notes

- Reports have no colour and are in ISO 8859-1, the character set of the
  Shell. Characters it lacks are shown in ASCII: a dash as `-`, curved quotes
  as straight ones, and anything else as `?`. JSON output is ASCII, with
  `\u` escapes.
- The program is large and takes a few seconds to start: checking a short
  file takes about 9 seconds on an X5000.
- Output to a file or a pipe is written when 32 KB have collected and when
  the program ends.

## The language server

`harper-ls --stdio` speaks the Language Server Protocol on standard input and
output; without `--stdio` it listens on 127.0.0.1, port 4000. An editor with
a client for that protocol starts it and shows its findings while you type.
It keeps its files in `ENVARC:Harper/` and shares the dictionary of
`harper-cli`. It has been tested with scripted sessions only.

## Licence

Harper is licensed under the Apache License 2.0; see `LICENSE`. The licences of
the other software in the program are in `THIRD-PARTY.txt`. Harper's logo was
designed by Lukas Werner.

## Gifts

The AmigaOS 4 port of Harper is free. If you would like to send a gift, please
use [paypal.me/derfsss](https://paypal.me/derfsss).

Thank you.
