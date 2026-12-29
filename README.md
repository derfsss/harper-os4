# harper-os4

The AmigaOS 4 port of [Harper](https://github.com/Automattic/harper), the
offline grammar and spelling checker. It builds `harper-cli`, an AmigaOS
Shell command, the language server `harper-ls`, and `Harper`, a resident
program with an ARexx port, a hot key and a window, for
`powerpc-unknown-amigaos`.

Status: work in progress. See [STATUS.md](STATUS.md).

## Layout

| Path | What |
|---|---|
| `harper/` | Harper, a git submodule at release v3.4.0. Never committed to. |
| `amigaos4/` | rust-amigaos4-crate, a git submodule: the linker wrapper `tools/ppc-amigaos-gcc`, and the crate `resident/` uses for AmigaOS. |
| `resident/` | The resident program `Harper`: `harper-core` behind an ARexx port, a commodity and a ReAction window. |
| `doc/` | The user's documents: `README.md`, `Harper.guide`, `THIRD-PARTY.txt`. |
| `patches/` | The change to Harper (one patch file) and the patched crates. See [patches/README.md](patches/README.md). |
| `cargo/amigaos.toml` | Target, linker, C flags and `[patch.crates-io]`, passed with `cargo --config`. |
| `Cargo.lock.amigaos` | Harper's lockfile with the patched crates' versions. |
| `tools/` | `build.sh` (AmigaOS build, host reference build), `refresh-patch.sh`. |
| `tests/` | Test cases and documents; compares the Amiga's output with a host build. See [tests/README.md](tests/README.md). |
| `build/` | Build output (not in git); `HARPER_OS4_BUILD` names another folder. |

## Building

Under Linux or WSL, with the rustup toolchain `amigaos` and the cross-compiler
image set up as in rust-amigaos4-crate's `docs/getting-started.md`:

```bash
git submodule update --init
tools/build.sh           # -> build/amigaos/harper-cli and harper-ls
tools/build.sh check     # cargo check only
tools/build.sh host      # -> build/host/, the tests' reference
tools/build.sh resident       # -> build/amigaos/Harper
tools/build.sh resident-host  # -> build/host/Harper (BATCH mode only)
```

The release build takes about ten minutes.

## Running on AmigaOS 4

Needs clib4.library 2.6 or newer in `LIBS:`. See [doc/README.md](doc/README.md).

```
harper-cli lint Work:text/letter.md
harper-cli lint --format compact Work:src/#?.c
```

The user dictionary is `ENVARC:Harper/dictionary.txt`.

## Licence

Apache-2.0, as Harper. The crates in `patches/` keep their own licences.
