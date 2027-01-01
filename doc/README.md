# Harper for AmigaOS 4

A grammar and spelling checker for English text by Automattic, ported to
AmigaOS 4 by Richard Gibbs with help from Claude, Anthropic's AI agent.

`harper-cli` is the command-line program of
[Harper](https://github.com/Automattic/harper) 3.4.0 and `harper-ls` its
language server. `Harper` is a resident program for AmigaOS: it stays in
memory and checks text by hot key, from its window and through ARexx. They
work offline: the dictionary and the language models are inside each program.

`Harper.guide` is the manual.

## Requirements

- AmigaOS 4.1 Final Edition. The installer needs Update 3 or newer.
- `clib4.library` 2.6 or newer in `LIBS:`.
- About 70 MB on disk for each of `harper-cli` and `harper-ls`, 18 MB for
  `Harper`, 8 MB for the dictionary file. About 150 MB of free memory at
  the first start and 110 MB after it (`Harper` on an X5000).
  Tested on QEMU (AmigaOne) and, as versions 1.30, 1.31 and 1.42, on an AmigaOne X5000; 1.42 also on an A1222.

## Installation

Start `Install_Harper`. It asks for a drawer for `Harper` and the manual, and
puts `harper-cli` and, if you want it, `harper-ls` in `C:`.

By hand: copy `Harper`, its icon and `Harper.guide` to one drawer, and
`harper-cli` and `harper-ls` to a drawer in your command path, such as `C:`.

`Harper` reads its tool types from the icon in its own drawer, so leave it
there. To start it with Workbench, add it in `SYS:Prefs/WBStartup`; its icon
needs the tool type `DONOTWAIT` for that, which the installed icon has.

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

`harper-cli ?` shows a template and reads the command from the next line.
Ctrl-C ends the program with `***Break` and return code 20; what it had
found so far is still written.

## The resident program

```
Run >NIL: Harper
```

`Harper` loads the dictionary once and stays, so a check takes a fraction of
a second.

- Hot key `ctrl alt h`: checks the text on the clipboard and lists what it
  found in a window. There you apply a suggestion, add a word to your
  dictionary and copy the changed text back to the clipboard. A text file
  dropped on the window is checked too.
- ARexx port `HARPER`: `CHECK <file>`, `CHECKTEXT <text>`, `CHECKCLIP`,
  `COUNT`, `FINDING <n>`, `MATCH <n>`, `SUGGESTION <n> [<k>]`,
  `APPLY <n> [<k>]`, `TEXT`, `SAVE <file>`, `TOCLIP`, `REPORT <file>`,
  `DIALECT [<name>]`, `ADDWORD <word>`, `SHOW`, `HIDE`, `VERSION`, `HELP`,
  `QUIT`.
- It is a commodity: Exchange shows, hides and removes it. A notification
  tells when it is ready and what a check by hot key found.

Settings, as tool types of its icon or arguments in a Shell: `DIALECT`,
`CX_POPKEY`, `CX_PRIORITY`, `CX_POPUP`, `PORTNAME`, `USERDICT`, `QUIET`.
`Harper.guide` describes them and every ARexx command.

## Notes

- Reports have no colour and are in ISO 8859-1, the character set of the
  Shell. Characters it lacks are shown in ASCII: a dash as `-`, curved quotes
  as straight ones, and anything else as `?`. JSON output is ASCII, with
  `\u` escapes.
- `Harper`'s window shows characters outside ASCII as `?`; the check itself
  and the text copied back are right.
- The program is large and takes a few seconds to start: checking a short
  file takes about 4 seconds on an X5000 (9 seconds the first time).
- Output to a file or a pipe is written when 32 KB have collected and when
  the program ends.
- At their first start the programs write `harper.dictionary` (8 MB) and
  read it at later starts, which is faster. It is kept beside the program, or
  where the variable `HARPER_DICTIONARY_FILE` says: the installer names one
  file in Harper's drawer for all three. Set the variable to `off` for no
  file. The file can be deleted at any time; it is made again. A file of
  that name that is not a dictionary file is left as it is.

## The language server

`harper-ls --stdio` speaks the Language Server Protocol on standard input and
output; without `--stdio` it listens on 127.0.0.1, port 4000. An editor with
a client for that protocol starts it and shows its findings while you type.
It keeps its files in `ENVARC:Harper/` and shares the dictionary of
`harper-cli`. Ctrl-C ends it with `***Break` and return code 20; with
`--stdio` only when the next input arrives or the input ends. It has been
tested with scripted sessions only. Pragtical 3.15.0 with its LSP plugin
gets no answer from it: the editor does not pass the input and output of a
program it starts.

## Licence

Harper is licensed under the Apache License 2.0; see `LICENSE`. The licences of
the other software in the program are in `THIRD-PARTY.txt`. Harper's logo was
designed by Lukas Werner.

## Gifts

The AmigaOS 4 port of Harper is free. If you would like to send a gift, please
use [paypal.me/derfsss](https://paypal.me/derfsss).

Thank you.
