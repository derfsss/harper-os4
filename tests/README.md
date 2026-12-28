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

The script sends each command's error stream to a file. A program started
without one cannot create threads yet (clib4 issue 647).

Only standard output is compared. The error stream differs by design (the
default dictionary paths).
