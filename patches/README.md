# Patches

## Harper itself

`harper-amigaos.patch` holds every change to the `harper/` submodule, in
`harper-cli`, `harper-ls` and `harper-dictionary-wordlist`.

`harper-cli`:

- `src/platform.rs` (new): everything that differs on AmigaOS.
  - Default dictionary paths in `ENVARC:Harper/` (no home directory).
  - Output without colour in ISO 8859-1, ASCII for what it lacks, `\u`
    escapes in JSON; output to a file or pipe is written in 32 KB pieces.
  - Input that is not valid UTF-8 is read as ISO 8859-1: files, standard
    input, dictionaries, arguments and file names.
  - AmigaDOS patterns in the arguments are replaced by the files they match
    (dos.library, through clib4's `IDOS`).
  - The `$VER` string, and return code 5 (WARN) when `lint` finds lints.
- `main.rs`: `println!`, `print!` and `eprintln!` of its own, which send all
  output through `platform.rs`; `run()` so that collected output is written
  before the program ends; without colour, `nominal-phrases` puts each phrase
  in square brackets.
- `lint.rs`, `lint_engine.rs`, `lint_reporter.rs`, `annotate.rs`,
  `input/`: use the above.

`harper-ls`:

- `src/platform.rs` (new): settings and data in `ENVARC:Harper/`, the `$VER`
  string, and paths of the settings resolved for AmigaOS (`Volume:drawer` is
  absolute).
- `config.rs`, `main.rs`, `backend.rs`: use it. A file or dictionary that is
  not valid UTF-8 is read as ISO 8859-1 (`harper-dictionary-wordlist` too).

`tools/build.sh` applies it. After editing files in `harper/`, run
`tools/refresh-patch.sh` to write the patch again.

## Rust's std

`rust-std-no-dirfd.patch` is a change to the compiler's std (AmigaLabs/rust,
branch `amigaos-port`): it no longer calls `dirfd()` when a directory stream
is closed. clib4's `dirfd()` returns 0 for a stream from `opendir()`
(derfsss/clib4 issue 225), std checks that descriptor, and a program without
standard input aborts when it has read a drawer. The release build's compiler
has this change. Without it, `lint` of a drawer or a pattern needs an input
stream.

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
| `mio` 1.2.4 | For `harper-ls`. AmigaOS next to Haiku in every platform list: `poll(2)` selector, `fcntl` for non-blocking, BSD `sin_len`. An accepted socket is set non-blocking: clib4's `accept()` gives a blocking one. The waker is a loopback UDP socket connected to itself, not a pipe: clib4's `poll(2)` reports the read end of an empty pipe as readable at once. |
| `socket2` 0.6.5 | For `harper-ls`. AmigaOS next to Haiku, except: `IovLen` is `c_ulong`, `IP_TOS` is kept, `TCP_KEEPIDLE` is the keepalive option, and `tcp_mss` is left out. |
| `tokio` 1.54.1 | For `harper-ls`. Unix-socket peer credentials: AmigaOS in the "no process credentials" group. |
| `open` 5.4.5 | For `harper-ls`. AmigaOS launches URLs with `URLOpen`. |

The `libc`, `getrandom`, `mio`, `socket2`, `tokio` and `open` copies are the ones first made for the
`librespot-play` test program of rust-amigaos4-crate.

`Cargo.lock.amigaos` (in the repository root) is Harper's lockfile with `libc`
moved from 0.2.190 to the fork's 0.2.189, `tokio` to 1.54.1 and `open` to
5.4.5. `tools/build.sh lock` writes it again
after the `harper/` submodule moves to a new release; the patched crates'
versions must then match the new lockfile.
