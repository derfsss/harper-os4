# Status

Harper v3.4.0, `harper-cli` only. Tested on QEMU AmigaOne, AmigaOS 4.1 Final
Edition, clib4.library 2.6 (SDK and library of derfsss/clib4 530ba0e0). Not yet run
on a real Amiga.

## Works

- `harper-cli` builds for `powerpc-unknown-amigaos` and runs from the Shell.
- 19 commands (`tests/cases.txt`: lint, annotate, spans, metadata and
  nominal-phrases on Markdown, C and Rust files) give the same output as a host
  build of the same sources, byte for byte (2026-12-28).
- `lint` runs with no error stream and with only the output redirected
  (2026-12-29). That needs the clib4 2.6 SDK at link time (clib4 issue 647):
  `tools/build.sh` uses the compiler image `clib4-dev:os4-gcc15` for it. The
  program then needs clib4.library 2.6.
- Reports are plain ASCII without colour; the default dictionaries are in
  `ENVARC:Harper/`.

## Known problems

| Problem | State |
|---|---|
| `lint` ends with return code 20 when it finds lints, the same code as a failure. | Not decided: AmigaOS programs usually return 5 (WARN) for this. |
| rustc returns structs of up to 8 bytes differently from ppc-amigaos-gcc. | Fix proposed for the compiler (derfsss/rust, branch `amigaos-small-struct-return`). Until the toolchain has it, the C code is built with `-maix-struct-return` (`cargo/amigaos.toml`). |
| The executable is 66 MB (dictionary, models and 30 tree-sitter grammars) and takes about 20 s per command on QEMU. | Not looked into. |

## Not done yet

- A run on real hardware, and a look at the output in a real Shell window.
- Stack use; the `$STACK` cookie is a guess of 2 MB.
- Timing (three runs each).
- `harper-ls`, the language server: it compiles for the target with more
  patched crates, but is not part of this project yet.
- A release archive with a readme and an icon.
