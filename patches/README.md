# Patches

## Harper itself

`harper-amigaos.patch` holds every change to the `harper/` submodule. All of
it is in `harper-cli`:

- `src/platform.rs` (new): default dictionary paths in `ENVARC:Harper/`
  (AmigaOS has no home directory), reports without colour in ISO 8859-1 with
  ASCII for what it lacks and `\u` escapes in JSON (the console shows neither
  UTF-8 nor 24-bit colour), and the `$VER` cookie.
- `main.rs`: `println!`, `print!` and `eprintln!` of its own, which send all
  output through that conversion.
- `main.rs`, `annotate.rs`, `lint.rs`, `lint_reporter.rs`: use the above.
- `lint.rs`: on AmigaOS `lint` ends with return code 5 (WARN) when it found
  lints, where other systems get an error.
- `main.rs`: without colour, `nominal-phrases` puts each phrase in square
  brackets.

`tools/build.sh` applies it. After editing files in `harper/`, run
`tools/refresh-patch.sh` to write the patch again.

## Crates

Published crates that do not build for `powerpc-unknown-amigaos`. Each is the
published source with only the change below. `cargo/amigaos.toml` points
`[patch.crates-io]` at them.

| Crate | Change |
|---|---|
| `libc` (AmigaLabs fork, rev 4982c2db, 0.2.189) | The fork the toolchain's std uses, with clib4's socket constants, `msghdr`, `sendmsg` and `recvmsg` added. crates.io `libc` does not know the target. |
| `getrandom` 0.2.17 / 0.3.4 / 0.4.3 | A backend on `arc4random_buf`, the source Rust's std uses on this target. |
| `burn-core` 0.19.1 | `record/tensor.rs`: a record holds tensor elements in little-endian order and the crate read them raw. On a big-endian machine the bytes of each element are now swapped on load and save. Without it the noun-phrase model gives no phrases. |
| `cubecl-common` 0.8.1 | `stream_id.rs`: `portable_atomic::AtomicU64` (the target has no 64-bit atomics). |
| `typst-timing` 0.14.2 | `lib.rs`: `portable_atomic::AtomicU64`, as above. |

The `libc` and `getrandom` copies are the ones first made for the
`librespot-play` test program of rust-amigaos4-crate.

`Cargo.lock.amigaos` (in the repository root) is Harper's lockfile with `libc`
moved from 0.2.190 to the fork's 0.2.189. `tools/build.sh lock` writes it again
after the `harper/` submodule moves to a new release; the patched crates'
versions must then match the new lockfile.
