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

1. `python3 tests/lsp/make.py tests/docs <out>/tests/lsp/msg` writes the six
   messages.
2. Host, in `tests/docs`:
   `python3 ../lsp/feed.py - 2 <msg>/1.msg ... | harper-ls --stdio > host.out`.
3. On the Amiga: copy `harper-ls`, `docs/`, and `lsp/` with `msg/` to
   `SYS:Test/harper`, then `Execute SYS:Test/harper/lsp/run-lsp` (standard
   input and output, through `PIPE:`) and `run-lsp-tcp` (TCP). They take about
   five minutes each on QEMU: the messages are sent 40 seconds apart.
4. Fetch `lsp/amiga.out` and `lsp/amiga-tcp.out`, then
   `python3 tests/lsp/compare.py host.out amiga.out`. It compares the messages
   as JSON, and fails when the dictionary of the configuration was not used.
