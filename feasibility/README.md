# Feasibility tests

Tests of whether planned features can be built, not parts of the port.
Nothing here is in a release.

- `harper-warm/`: Harper's engine and the `amigaos4` crate in one program;
  times each start-up phase and repeated checks inside one process.
- `feas/`: the AmigaOS features a resident Harper would use (ARexx port,
  commodity, clipboard, arguments, Ctrl-C, notification, window), with the
  `amigaos4` crate, raw calls where it has no safe wrapper.
- `build.sh`: `build.sh warm`, `build.sh warm-host`, `build.sh feas`.
  Output in `<out>/feasibility/`.
- `amiga/`: the AmigaDOS and ARexx scripts that ran the tests, for
  `SYS:Test/harper/feas`.

## Results (QEMU AmigaOne, clib4.library 2.6, 2026-12-29)

`feas`, with `amigaos4` at 3a9b015:

| Test | Result |
|---|---|
| `arexx` | An `rx` script addressed the port: `RC` 0 and `RESULT` for `CHECK`, `RC` 10 for an unknown command, `QUIT` ended the server. Raw calls; `RexxMsg` offsets as in `feas/layout.c`. |
| `cx`, `cxkill` | The broker was made, two presses of ctrl-alt-h arrived, `BrokerCommand` (kill) ended it. Raw calls; `NewBroker` as in `feas/layout.c`. |
| `clip` | 38 bytes of ISO 8859-1 text written with textclip.library and read back the same. Raw calls. |
| `args` | `ReadArgs` (crate wrapper) and `std::env::args` both saw the command line; the template's fields were filled as AmigaDOS defines. |
| `break` | Failed as written: in a loop that sleeps, clib4 ends the program with `***Break`, rc 20, before `signal::Cancel` sees the signal. |
| `arexx` and Ctrl-C | A server waiting in `signal::wait` with `Cancel::MASK` saw Ctrl-C and closed its port itself, rc 0. |
| `break2` | A SIGINT handler set with the C library's `signal()` saw Ctrl-C; the program ended by itself with rc 5. |
| `notify` | `NotifyA` returned 0 and Ringhio showed the title and text. Raw call on the crate's `Application`. |
| `gui` | A ReAction window with a list and a button (crate wrappers): a row click, an icon dropped on the window and the button were all reported. |
| `vars` | A global variable and an icon's tool types read (crate wrappers). |
| AmigaGuide | `amiga/harper.guide` opened in MultiView with its link button. |
| NotePad | Starting NotePad adds no public port: it has no ARexx interface. |

`harper-cli` 1.16 today: Ctrl-C ends it with rc 20; output already written
stays, the rest of the 32 KB buffer is lost. `harper-cli ?` is an unknown
command (rc 2).

`harper-warm` (averages of 3 runs; `docs/errors.md`):

| Phase | QEMU | Host |
|---|---|---|
| Dictionary | 16.19 s | 0.96 s |
| Lint group | 4.30 s | 0.26 s |
| First check (document and lints) | 1.83 s | 0.10 s |
| Each later check of the same text | 0.06 s | 0.002 s |
| A new lint group and its first check | 0.66 s | 0.02 s |
| In all | 23.17 s | 1.35 s |

The engine held 184 MB on QEMU. The host was under load from other work
during these runs.

The dictionary in two parts, and the rest (2026-12-31, averages of 3 runs,
`harper-warm` built with the fixed toolchain and OS4Depot's clib4 2.6; the
host column was taken with the PC idle):

| Phase | QEMU | Host |
|---|---|---|
| Word list read and expanded (`MutableDictionary::curated`) | 8.41 s | 0.25 s |
| Copied, sorted, FST built (`FstDictionary::curated`) | 5.82 s | 0.22 s |
| Lint group | 3.37 s | 0.13 s |
| First check (document and lints) | 1.59 s | 0.06 s |
| In all, with the later checks | 19.98 s | not taken |

`dict-split` takes the dictionary's steps one by one and tries a stored
dictionary: the sorted list of words with their metadata written to a file
(bincode), read back and made into a word map (QEMU, averages of 3 runs,
138436 words):

| Step | QEMU |
|---|---|
| Word list read and expanded | 5.63 s |
| The word map copied | 0.71 s |
| A list of words with their metadata | 0.89 s |
| The list sorted | 0.44 s |
| The FST built (2.5 MB) | 1.70 s |
| A second word map made from the list | 1.27 s |
| `FstDictionary::curated`, the five steps above together | 5.08 s |
| The list encoded (5.5 MB) and written, once | 0.37 s |
| Read from the file | 0.02 s |
| The list decoded | 1.03 s |
| A word map made from it | 1.27 s |

- With the list and the FST stored, the dictionary is ready after 2.3 s in
  place of 10.7 s. The lint group and the first check (5 s) stay.
- The first word map is used for nothing but making the second, and stays in
  memory.
- A word's id is a hash that differs between the PC and PowerPC
  (`harper`: 33f6a78d0fb53616 and 09396527be396a23), and the FST holds these
  ids: the stored data has to be made on the Amiga, not when building.
- One of the first three QEMU runs took 3.5 times as long with the PC under
  load; that set was repeated.

The dictionary file as built into harper-core (`spell/stored.rs`),
`harper-warm` with one document, averages of 3 runs (2026-12-31; X5000 and
QEMU with clib4.library 2.6 of OS4Depot, the A1222 with its own SPE build):

| | X5000 | A1222 | QEMU |
|---|---|---|---|
| Dictionary, no file (built and written) | 3.71 s | 7.24 s | 10.98 s |
| Dictionary, read from the file | 0.83 s | 1.33 s | 2.78 s |
| Lint group, with the file | 1.00 s | 2.11 s | not taken |
| First check, with the file (document and lints) | 0.42 s | 3.19 s | not taken |
| In all, no file | 5.46 s | 13.36 s | not taken |
| In all, with the file | 2.50 s | 7.28 s | not taken |
| Memory, no file | 130 MB | 130 MB | 130 MB |
| Memory, with the file | 105 MB | 105 MB | 105 MB |

The QEMU figures are from the build before the last one (the unfinished
file had another name), taken with the PC quiet. The last build was only
run there with the PC under load: 14.8 s and 5.1 s, and one of the three
no-file runs showed 63 MB.

`harper-warm serve`: the engine and an ARexx port in one process, driven by
`amiga/serve2.rexx` (six texts, each checked twice; averages of 3 runs, the
time the check took inside the server; the round trip seen by ARexx was at
most 0.03 s more):

| Check | Time |
|---|---|
| Engine ready | 24.90 s |
| 1st check (`errors.md`, 130 bytes) | 2.26 s |
| 2nd check (`demo.md`, 739 bytes) | 2.56 s |
| 3rd to 6th, each a new text (35 to 86 bytes) | 0.06 to 0.49 s |
| A text checked before | 0.02 to 0.25 s |

A missing file gave `RC` 10, `QUIT` ended the server. A commodity in the
same process was not tried.
