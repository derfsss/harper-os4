# Tests

The AmigaOS build must print what a host build of the same sources prints,
byte for byte. `cases.txt` lists the commands; `docs/` holds their input.

1. `tools/build.sh` and `tools/build.sh host`.
2. `tests/run.sh prepare`: runs every case with the host build (with
   `HARPER_PLAIN_TEXT=1`, the output mode AmigaOS always uses) and writes the
   AmigaDOS script `<out>/tests/run-tests`.
3. On the Amiga: copy `harper-cli`, `run-tests` and `docs/` to
   `SYS:Test/harper`, then `Execute SYS:Test/harper/run-tests`.
4. Fetch `SYS:Test/harper/out/#?` into `<out>/tests/amiga`.
5. `tests/run.sh compare`.

The script sends each command's error stream to a file. Only standard output
is compared: the error stream differs by design (the default dictionary
paths). `compare` also checks that no output holds a UTF-8 sequence.

Cases that lint several files use `--no-parallel`: without it the order of
the files in the report changes from run to run.

## harper-ls

`lsp/` holds a scripted session: initialize, open `docs/errors.md`, the
configuration (`docs/lsdict.words` as the user dictionary), code actions,
shutdown, exit.

A second session, for paths, gives the root of the workspace
(`file:///SYS/Test/harper/docs`), `userdict.txt` (ISO 8859-1, relative to the
root) and `SYS:Test/harper/docs/lsdict2.words`; the server is started in
`RAM:`. The host's messages name the same folders in its own syntax, and
`lsdict.words` for `userdict.txt`.

1. `tests/lsp/host.sh` writes the messages (`msg/`, `msg-paths/` for the
   Amiga) and runs the three sessions with the host build: `host.out`,
   `host-tcp.out`, `host-paths.out` in `<out>/tests/lsp`.
2. On the Amiga: copy `harper-ls`, `docs/`, and `lsp/` with `msg/` and
   `msg-paths/` to `SYS:Test/harper`, then `Execute` each of
   `SYS:Test/harper/lsp/run-lsp` (standard input and output, through `PIPE:`),
   `run-lsp-tcp` and `run-lsp-paths`. They take about five minutes each on
   QEMU: the messages are sent 40 seconds apart.
3. Fetch `lsp/amiga#?.out`, then
   `python3 tests/lsp/compare.py host.out amiga.out`, the same for
   `amiga-tcp.out`, and
   `compare.py host-paths.out amiga-paths.out grammer becuase`. It compares
   the messages as JSON, and fails when a word of the configuration's
   dictionaries is reported.

## Harper, the resident program

`resident/commands.txt` lists commands of its ARexx port, with good and bad
arguments. `Harper BATCH=<file>` runs them without the port and prints each
with its return code and answer; that works on every system.

1. `tools/build.sh resident` and `tools/build.sh resident-host`.
2. `tests/resident/host.sh` writes the commands in ISO 8859-1
   (`commands.batch`), runs them with the host build (`host.out`,
   `host-report.txt`, `host-saved.txt` in `<out>/tests/resident`) and
   compares the findings of five documents with `harper-cli lint --format
   json` (`oracle.py`).
3. On the Amiga: copy `Harper` and `docs/` to `SYS:Test/harper`, and
   `commands.batch`, `run-batch`, `run-rexx` and `session.rexx` to
   `SYS:Test/harper/resident`. `Execute` `run-batch` (BATCH mode) and
   `run-rexx` (starts the resident program and sends the same commands to
   the port `HARPER` with `session.rexx`).
4. Fetch `resident/amiga-#?`. `amiga-batch.out` and `amiga-rexx.out` must be
   the same as `host.out`, byte for byte; the report and the saved file the
   same as the host's.

The hot key, the window and the start from Workbench are tested by hand.
