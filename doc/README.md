# Harper for AmigaOS 4

A grammar and spelling checker for English text by Automattic, ported to
AmigaOS 4 by Richard Gibbs with help from Claude, Anthropic's AI agent.

`harper-cli` is the command-line program of
[Harper](https://github.com/Automattic/harper) 3.4.0. It works offline: the
dictionary and the language models are inside the program.

## Requirements

- AmigaOS 4.1 Final Edition.
- `clib4.library` 2.6 or newer in `LIBS:`.
- About 70 MB on disk. Tested on an AmigaOne X5000 and on QEMU (AmigaOne).

## Installation

Copy `harper-cli` to a drawer in your command path, such as `C:`.

## Use

From a Shell:

```
harper-cli lint letter.md
harper-cli lint --format compact letter.md notes.txt
harper-cli lint --dialect british source.c
harper-cli lint --help
```

`lint` checks Markdown and plain text, and the comments of source files in
more than 25 programming languages. It returns 0 when it finds nothing, 5 (WARN)
when it finds something and 20 when it fails, so a script can use `IF WARN`.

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
- The language server `harper-ls` is not part of this port yet.

## Licence

Harper is licensed under the Apache License 2.0; see `LICENSE`. The licences of
the other software in the program are in `THIRD-PARTY.txt`. Harper's logo was
designed by Lukas Werner.

## Gifts

The AmigaOS 4 port of Harper is free. If you would like to send a gift, please
use [paypal.me/derfsss](https://paypal.me/derfsss).

Thank you.
