# Status

Harper v3.4.0, `harper-cli` only. Tested on QEMU AmigaOne, AmigaOS 4.1 Final
Edition, clib4.library 2.6. Not yet run on a real Amiga.

## Works

- `harper-cli` builds for `powerpc-unknown-amigaos` and runs from the Shell.
- 19 commands (`tests/cases.txt`: lint, annotate, spans, metadata and
  nominal-phrases on Markdown, C and Rust files) give the same output as a host
  build of the same sources, byte for byte (2026-12-28).
- Reports are plain ASCII without colour; the default dictionaries are in
  `ENVARC:Harper/`.

## Known problems

| Problem | State |
|---|---|
| A program started without an error stream cannot create threads; `lint` then ends with return code 20 (clib4 issue 647, closed). | The fault is in the pthread code linked into the program from the clib4 2.5 SDK of the compiler image; SDK 2.6 has the fix. Not relinked yet. Until then start it from a Shell, or with `*>file`. |
| rustc returns structs of up to 8 bytes differently from ppc-amigaos-gcc. | Fix proposed for the compiler (derfsss/rust, branch `amigaos-small-struct-return`). Until the toolchain has it, the C code is built with `-maix-struct-return` (`cargo/amigaos.toml`). |
| The executable is 66 MB (dictionary, models and 30 tree-sitter grammars) and takes about 20 s per command on QEMU. | Not looked into. |

## Not done yet

- A run on real hardware, and a look at the output in a real Shell window.
- Stack use; the `$STACK` cookie is a guess of 2 MB.
- Timing (three runs each).
- `harper-ls`, the language server: it compiles for the target with more
  patched crates, but is not part of this project yet.
- A release archive with a readme and an icon.
