# Status

Released: 1.9 (2026-12-29), `harper-cli` only, built from tag `v1.9`.
Everything below that is newer than 1.9 is in the repository but not released.

Harper v3.4.0: `harper-cli` and `harper-ls`. Tested on AmigaOS 4.1 Final
Edition with clib4.library 2.6 (SDK and library of derfsss/clib4 530ba0e0),
on QEMU AmigaOne; 1.9 also on an AmigaOne X5000.

The builds that are tested use the compiler with two fixes that the shared
`amigaos` toolchain does not have yet: struct return (AmigaLabs/rust pull
request 4) and `patches/rust-std-no-dirfd.patch`
(`RUST_TOOLCHAIN_AMIGA=amigaos-abi`, no `-maix-struct-return`).

## Works

`harper-cli` (42 cases in `tests/cases.txt`, the same output as a host build
of the same sources, byte for byte, on QEMU, 2026-12-29, with 1.13; its
sources have not changed since):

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
  `clib4-dev:os4-gcc15`).
- The default dictionaries are in `ENVARC:Harper/`.

`harper-ls` (`tests/lsp`, scripted sessions: initialize, open a document,
configuration, code actions, shutdown; the answers are the same JSON as the
host build's, on QEMU, 2026-12-29, with 1.16; over standard input and output
without the paths also with 1.15):

- Over standard input and output (`--stdio`) and over TCP (127.0.0.1:4000).
- The client's configuration is applied: a workspace root from the client, a
  dictionary relative to it, one given as `Volume:drawer/file`, and a
  dictionary in ISO 8859-1.
- Its default files are in `ENVARC:Harper/`, shared with `harper-cli`.

## Known problems

| Problem | State |
|---|---|
| rustc returns structs of up to 8 bytes differently from ppc-amigaos-gcc. | Fix proposed: AmigaLabs/rust pull request 4. The default build still uses the `amigaos` toolchain and compiles the C code with `-maix-struct-return` (`cargo/amigaos.toml`) until the toolchain has the fix. |
| clib4's `dirfd()` returns 0 for a stream from `opendir()` (derfsss/clib4 issue 225). Rust's std checks that descriptor, so a program without standard input aborts after reading a drawer. | `patches/rust-std-no-dirfd.patch` takes the call out of std; not yet proposed to AmigaLabs/rust. With the `amigaos` toolchain, `lint` of a drawer or a pattern needs an input stream. |
| Start-up: Harper builds its dictionary on every start. `lint` of a 7-line file takes 9.1 s on the X5000 (1.9, average of 3 runs) and about 20 s on QEMU; the host build takes 0.7 s. Each program uses about 170 MB of memory (host builds; `harper-ls` 169 MB, average of 3 sessions). | In Harper's own code (`harper-core`); left as it is. |
| The executables are 66 MB (`harper-cli`) and 71 MB (`harper-ls`): dictionary, models and 28 tree-sitter grammars. | Left as it is. |
| In a report, a character that becomes more than one (`...` for an ellipsis, `->` for an arrow) moves the marks under the rest of that line to the left. | Open. |

## Not done

- Left out of the tests: `parse` and `mine-words` (their output depends on
  the machine's word size), `summarize-lint-record`, `test`, `completion`
  (the last matched the host in a probe), and the commands that train models
  or edit Harper's own dictionary (`train-*`, `rename-flag`,
  `audit-dictionary`).
- `harper-ls`: no editor on AmigaOS 4 is known here to speak the Language
  Server Protocol; it is tested with scripted sessions only. Its commands
  that write files (add to dictionary, ignore lint, statistics) and
  `HarperOpen` are not tested.
- `doc/THIRD-PARTY.txt` covers `harper-cli` only.
- Not part of the port: `harper-wasm`, `harper-desktop`, `packages/` (browser
  and editor plugins) and `fuzz`.
- 1.10 and later have not run on the X5000.
- Stack: `lint` used 72 KB of the main task's 1 MB on the X5000 (1.9); other
  commands are not measured.
