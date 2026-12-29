# Status

Released: 1.9 (2026-12-29), built from tag `v1.9` with the fixed compiler
(`RUST_TOOLCHAIN_AMIGA=amigaos-abi`, no `-maix-struct-return`).

Harper v3.4.0, `harper-cli` only. Tested on AmigaOS 4.1 Final Edition with
clib4.library 2.6 (SDK and library of derfsss/clib4 530ba0e0), on QEMU
AmigaOne and on an AmigaOne X5000 (2026-12-29).

## Works

- `harper-cli` builds for `powerpc-unknown-amigaos` and runs from the Shell.
- 19 commands (`tests/cases.txt`: lint, annotate, spans, metadata and
  nominal-phrases on Markdown, C and Rust files) give the same output as a host
  build of the same sources, byte for byte, on QEMU and on the X5000
  (2026-12-29).
- `lint` runs with no error stream and with only the output redirected
  (2026-12-29). That needs the clib4 2.6 SDK at link time (clib4 issue 647):
  `tools/build.sh` uses the compiler image `clib4-dev:os4-gcc15` for it. The
  program then needs clib4.library 2.6.
- `lint` returns 5 (WARN) when it finds lints and 0 when it finds none; a
  failure returns 20.
- Reports are ISO 8859-1 without colour (ASCII for what it lacks, JSON with
  `\u` escapes); the default dictionaries are in
  `ENVARC:Harper/`.

## Known problems

| Problem | State |
|---|---|
| rustc returns structs of up to 8 bytes differently from ppc-amigaos-gcc. | Fix proposed: AmigaLabs/rust pull request 4. A build with the fixed compiler and without the workaround passes all 19 comparisons (2026-12-29). The default build still uses the `amigaos` toolchain and compiles the C code with `-maix-struct-return` (`cargo/amigaos.toml`) until the toolchain has the fix. |
| The executable is 66 MB (dictionary, models and 28 tree-sitter grammars). `lint` of a 7-line file takes 9.1 s on the X5000 (average of 3 runs, 9.06 to 9.14 s) and about 20 s on QEMU. | Not looked into. |

## Not done yet

- A look at the output in a real Shell window.
- Stack: `lint` used 72 KB of the main task's 1 MB on the X5000 (the `$STACK`
  cookie of Rust's std); other commands are not measured.
- `harper-ls`, the language server: it compiles for the target with more
  patched crates, but is not part of this project yet.
