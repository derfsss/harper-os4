# Status

Released: 1.42 (2027-01-01), all three programs, built from tag `v1.42`; on
GitHub. OS4Depot has 1.31 (utility/text/misc/harper.lha).
What is on `main` after that tag is not released.
Release 1.9 was withdrawn: its programs held folder names of the build PC.

Harper v3.4.0: `harper-cli`, `harper-ls` and the resident program `Harper`
(`resident/`). Tested on AmigaOS 4.1 Final
Edition with clib4.library 2.6 of 28.12.2026 (SDK and library from clib4.lha
on OS4Depot) on QEMU AmigaOne and, as 1.30 from its installer, on an
AmigaOne X5000.

The builds that are tested use the compiler with two fixes that the shared
`amigaos` toolchain does not have yet: struct return (AmigaLabs/rust pull
request 4) and `patches/rust-std-no-dirfd.patch`
(`RUST_TOOLCHAIN_AMIGA=amigaos-abi`, no `-maix-struct-return`).

## Works

`harper-cli` (42 cases in `tests/cases.txt`, the same output as a host build
of the same sources, byte for byte, on QEMU, 2026-12-29, with the build
after 1.23):

- `lint` in all three formats, `annotate`, `spans`, `metadata`,
  `nominal-phrases`, `forms`, `config`, `words`, `compounds`,
  `case-variants`, `core-version`, `get-correct-capitalization-of`, on
  Markdown, plain text, C and Rust files.
- Input: files, drawers, AmigaDOS patterns (`#?.md`), standard input and text
  on the command line. Text that is not valid UTF-8 is read as ISO 8859-1,
  also in dictionaries, arguments and file names.
- Output: ISO 8859-1 without colour, ASCII for what it lacks, JSON with `\u`
  escapes. Output to a file or pipe is written in 32 KB pieces.
- `lint` returns 5 (WARN) when it finds lints, 0 when it finds none and 20
  when it fails. It runs with no error stream (needs the clib4 2.6 SDK at
  link time, clib4 issue 647: `tools/build.sh` uses the compiler image
  `harper-os4:clib4-os4depot-2.6`, made by `tools/sdk-image.sh`).
- The default dictionaries are in `ENVARC:Harper/`.
- Ctrl-C: the output collected so far is written, then `***Break`, return
  code 20. Tried with a lint of 160 files to a file: interrupted while the
  dictionary loads, with `--no-parallel` (978 whole lines, then `***Break`)
  and in the default parallel mode (228 lines, then `***Break`; the files
  being checked are finished first, the rest left out). No process is left.
- `harper-cli ?` prints the template `COMMAND/A,ARGUMENTS/F` and reads the
  command and its arguments from standard input.

`Harper`, the resident program (QEMU, 2026-12-29, with the build after 1.21;
it uses rust-amigaos4-crate's branch `harper-features`):

- ARexx port `HARPER`: the 48 commands of `tests/resident/commands.txt` give
  the same answers as the host build's `BATCH` mode, byte for byte, sent
  through the port and in `BATCH` mode on the Amiga; the report and the
  saved file are the same too. The findings for five documents are the same
  as `harper-cli lint --format json` gives (host).
- Commodity: the hot key (default and one set with `CX_POPKEY`) checks the
  clipboard, shows a notification and opens the window; a second start says
  "already running" and the first shows its window; Ctrl-C ends it, with the
  window open or hidden.
- Window: the list of findings, Check clipboard, Apply suggestion, Add word,
  Copy text and Hide.
- Started from Workbench (`WBRun`): no console window; the tool types
  `DIALECT`, `CX_POPUP` and `CX_POPKEY` of its icon take effect. The
  window's close gadget hides it. `Harper ?` shows the template.
- `doc/Harper.guide` opens in MultiView; its links work.
- Arguments `DIALECT`, `CX_POPUP`, `CX_POPKEY`, `PORTNAME`, `USERDICT`,
  `QUIET`, `BATCH`.
- Measured on QEMU, averages of 3 starts: 190.6 MB of memory while it runs
  (given back when it ends); the first check of a 7-line file takes 2.90 s,
  later checks of it 0.19 s, a short sentence 0.02 s or less.

`harper-ls` (`tests/lsp`, scripted sessions: initialize, open a document,
configuration, code actions, shutdown; the answers are the same JSON as the
host build's, on QEMU, 2026-12-29, with 1.16; over standard input and output
without the paths also with 1.15):

- Over standard input and output (`--stdio`) and over TCP (127.0.0.1:4000).
- The client's configuration is applied: a workspace root from the client, a
  dictionary relative to it, one given as `Volume:drawer/file`, and a
  dictionary in ISO 8859-1.
- Its default files are in `ENVARC:Harper/`, shared with `harper-cli`.

The dictionary file (new in 1.42; builds 1.37 and 1.40 of 2026-12-31 and
the release build 1.42 on QEMU with clib4.library 2.6 of OS4Depot; 1.42
repeated every check below but the two programs at once, the changed byte
and the timings). The first
program that starts writes `harper.dictionary` (7,958,052 bytes) beside
itself, or where the variable `HARPER_DICTIONARY_FILE` says; later starts
read it.

- `harper-cli`: the 42 cases the same as the host build, once with the file
  made by the first case and once with the file there from the start (both
  builds).
- `Harper`: `BATCH` (file made) and the ARexx session (file read) the same
  as the host build. `harper-ls`: the three sessions the same, the third
  making the file (1.37; `BATCH` also 1.40).
- The same output as the host build, and the file as expected by its size
  and time, when: two programs start at once with no file (one good file,
  read by the next start); a file made by `harper-cli` is read by `Harper`
  and by `harper-ls`; one byte of the file is changed (made again); an
  unfinished `harper.dictionary.new` is left behind (replaced); the
  variable names a drawer that does not exist (made), a path with spaces,
  or is `off` (no file).
- A file of that name that is not a dictionary file is left as it is
  (1.40); an empty one or a damaged dictionary file is replaced. 1.37
  replaced any file, also one protected against deletion: clib4 deletes
  those.
- A variable that names a volume that is not there raises no requester:
  `harper-cli` (files in parallel and one by one), `Harper BATCH` and a
  `harper-ls` session, started in a normal Shell (1.37).
- harper-core's own tests on the PC with the change: 7744 passed, 0 failed.
- Start-up of the engine, averages of 3 runs (`feasibility/README.md`):
  5.46 s to 2.50 s on the X5000, 13.36 s to 7.28 s on the A1222; memory
  130 MB to 105 MB. The A1222 ran it with its own SPE build of
  clib4.library (2.6 of 31.12.2026), not the one of OS4Depot.
- Not tested: a full or write-protected volume.

## Known problems

| Problem | State |
|---|---|
| rustc returns structs of up to 8 bytes differently from ppc-amigaos-gcc. | Fix proposed: AmigaLabs/rust pull request 4. The default build still uses the `amigaos` toolchain and compiles the C code with `-maix-struct-return` (`cargo/amigaos.toml`) until the toolchain has the fix. |
| clib4's `dirfd()` returns 0 for a stream from `opendir()` (derfsss/clib4 issue 225). Rust's std checks that descriptor, so a program without standard input aborts after reading a drawer. | `patches/rust-std-no-dirfd.patch` takes the call out of std; proposed as AmigaLabs/rust pull request 6. With the `amigaos` toolchain, `lint` of a drawer or a pattern needs an input stream. |
| Start-up: in 1.31 Harper builds its dictionary on every start: `lint` of a 7-line file takes 9.1 s on the X5000 (1.9) and about 20 s on QEMU; the host build takes 0.7 s. | 1.42 keeps the dictionary in a file: on the X5000 the same `lint` takes 9.08 s at the first start and 4.23 s after it; `Harper` holds 144 MB at the first start and 110 MB after it, 190 MB in 1.31 on QEMU (averages of 3 runs). The lint group and the first check are what is left (about 1.4 s of the engine's 2.5 s on the X5000). |
| The executables are 66 MB (`harper-cli`) and 71 MB (`harper-ls`): dictionary, models and 28 tree-sitter grammars. | Left as it is. |
| In a report, a character that becomes more than one (`...` for an ellipsis, `->` for an arrow) moves the marks under the rest of that line to the left. | Open. |

## Not done

- Left out of the tests: `parse` and `mine-words` (their output depends on
  the machine's word size), `summarize-lint-record`, `test`, `completion`
  (the last matched the host in a probe), and the commands that train models
  or edit Harper's own dictionary (`train-*`, `rename-flag`,
  `audit-dictionary`).
- `harper-ls` is tested with scripted sessions only. Pragtical 3.15.0 with
  its LSP plugin 0.20.1 starts it, but gets no answer: the editor's
  `process` functions pass neither input nor output of a program it starts
  (QEMU, 2026-12-30: `harper-ls --version` ends with 0 and nothing is read,
  a write gives "pipe error"; the same with `C:Version`). Its commands that
  write files (add to dictionary, ignore lint, statistics) and `HarperOpen`
  are not tested.
- Not part of the port: `harper-wasm`, `harper-desktop`, `packages/` (browser
  and editor plugins) and `fuzz`.
- 1.42 from its package (2027-01-01, clib4.library 2.6 of OS4Depot). QEMU:
  update from 1.31 in a drawer with a space in its name (own words kept,
  the variable set, the file made in the drawer and read by all three
  programs), new installation, uninstall from the Shell (drawer, file and
  variable gone; `harper-cli` and `harper-ls` stay in `C:` unless `REMOVE`
  is given). X5000: installation, `harper-cli` on a file four times,
  `Harper BATCH`, `harper-ls --version`, VERIFY, uninstall; outputs equal
  the host build. The X5000's first restart with that library stopped
  before the network started; after a second reset it ran. Cause not known.
- 1.42 from its package on an A1222 (2027-01-01), with that machine's own
  SPE build of clib4.library (2.6 of 31.12.2026; the OS4Depot one cannot
  be used there): installation from the Shell, the variable set, the file
  made in the drawer and left alone by later starts; the 42 `harper-cli`
  cases and `Harper BATCH` give the outputs of the QEMU run, byte for
  byte; `harper-ls --version`, VERIFY, uninstall with `REMOVE 1,2` (drawer,
  `C:` programs and variable gone). `harper-cli lint demo.md` takes
  29.63 s at the first start and 19.94 s after it (averages of 3 runs).
  Not tested there: the installer's window, `Harper`'s window and ARexx
  port, a `harper-ls` session.
- On the X5000 1.31 ran from its installer (2026-12-31): `harper-cli` on a
  file, `harper-ls --version`, `Harper` started by Workbench after a
  restart, its window and four ARexx commands. The comparisons with the
  host build ran on QEMU only.
- Started from the WBStartup preferences, `Harper`'s icon needs `DONOTWAIT`:
  without it Workbench stops and asks (QEMU, 2026-12-30).
- `Harper` 1.30 on QEMU (2026-12-30): the hot key, `CX_POPKEY` with another
  key, a file dropped on the window, Apply suggestion, and Exchange's Hide,
  Show, Inactive and Remove work. Characters outside ASCII are checked
  correctly but shown as `?` in the window. A wrong `CX_PRIORITY` ends it
  with 10; whether a priority takes effect is not tested. A hot key that
  commodities.library does not take is reported and Harper runs without one.
  Started without an icon from Workbench its messages open a console that
  stays until it is closed; the tool type `QUIET` avoids it.
- After `Harper` ends, no library or class is open more often than before
  (QEMU, 2026-12-31: three Shell starts ended with `QUIT`, `BATCH`, the 48
  ARexx commands, Ctrl-C). Up to 1.31 each run left one open count on
  application, commodities, icon, rexxsyslib and intuition and on the
  ReAction classes. The same after Exchange's Remove, and after a
  Workbench start once its console is closed: what stays then (one count
  each on workbench.library and space.gadget) also stays after any other
  program started with `WBRun`.
- `Harper` keeps the whole engine in memory; a cache of the dictionary on
  disk, to start faster, is not done.
- Stack: `lint` used 72 KB of the main task's 1 MB on the X5000 (1.9); other
  commands are not measured.
