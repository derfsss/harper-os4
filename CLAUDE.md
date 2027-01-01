# CLAUDE.md: harper-os4

The AmigaOS 4 port of Automattic's Harper. Goal (user, 2026-12-28): `harper-cli`
as a polished Shell command first; then (user, 2026-12-29) the full port,
which added `harper-ls`; then (user, 2026-12-29) the AmigaOS features:
`resident/` is `Harper`, the engine kept in memory behind an ARexx port, a
commodity and a window, built on rust-amigaos4-crate's branch
`harper-features` (local, unpushed; merged with the user at the end). A
dictionary cache comes after the features work. Public repo (user, 2026-12-30)
derfsss/harper-os4. Released: 1.42 (GitHub; OS4Depot has 1.31). The user allowed the push of the
open-count fix (2026-12-31); every other push and each release needs their
word.

## Rules

- `harper/` is upstream at a release tag. Change its files, then run
  `tools/refresh-patch.sh`; the change lives in `patches/harper-amigaos.patch`.
  Never commit inside the submodule. Keep changes behind
  `cfg(target_os = "amigaos")` or in `harper-cli/src/platform.rs`, so they
  could go upstream.
- Always `cargo +amigaos` (Harper's `rust-toolchain.toml` asks for stable; a
  plain `cargo` in `harper/` makes rustup update stable). Use `tools/build.sh`.
- Build under WSL: `MSYS_NO_PATHCONV=1 wsl -d Ubuntu -- bash -c 'export HARPER_OS4_BUILD=/mnt/h/Code/harper-os4; cd /mnt/c/.../harper-os4 && tools/build.sh'`.
  On this PC build output goes to `H:\Code\harper-os4` (`amigaos/`, `host/`, `tests/`), never `build/`.
  A release build takes about 10 minutes; never edit `tools/build.sh` or `harper/` while one runs.
- Machines only through DevHub. The test machine is `qemu-amigaone-rs`; the
  X5000 has clib4.library 2.6 in `LIBS:` since 2026-12-29 (user), tests there
  go in `Files:harper` (`HARPER_AMIGA_DIR=Files:harper tests/run.sh prepare`)
  (clib4.library 2.6 of 28.12.2026 in `LIBS:` since 2026-12-28).
- clib4 faults go to derfsss/clib4 as issues, and the clib4-dev session is told.
- Compare every output with a host build of the same sources
  (`tests/README.md`): the PowerPC build must match byte for byte.
- Do not push without the user's go-ahead (the first push of the private repo
  was approved 2026-12-28).

## Facts that cost time

- The clib4 SDK in the compiler image is linked into the program
  (`libpthread.a`, `libc.a`, crt objects), so it decides the pthread code,
  not the installed clib4.library. With the 2.5 SDK of os4-gcc15-3.6.1,
  `pthread_create` fails with EAGAIN in a program without an error stream
  (clib4 issue #647; a DevHub run has none): `lint` dies in rayon's pool,
  exit 20, "freed signals 00000001". The 2.6 SDK has the fix.
- The SDK must be of the same build as the clib4.library users have (OS4Depot,
  2.6 of 28.12.2026). Programs linked with the SDK of derfsss/clib4
  (`clib4-dev:os4-gcc15`, up to 1.29) hang on that library in
  `__pthread_exit_func` when they end while another thread lives:
  `harper-ls --version`, a panic. `tools/build.sh` uses
  `harper-os4:clib4-os4depot-2.6`, made by `tools/sdk-image.sh` in the
  engine that builds (WSL has its own Docker engine). DevHub's roll-outs put
  the fork's library on the machines (also "2.6"): check
  `Version LIBS:clib4.library FILE FULL` and test with the OS4Depot one.
- `harper-ls`: a Ctrl-C only sets a flag; the server looks at it four times
  a second and ends through `main`. In `--stdio` the runtime then waits for
  the thread that reads standard input, so the break takes effect at the next
  input or its end.
- Another compiler: `RUST_TOOLCHAIN_AMIGA=<toolchain> tools/build.sh`. Delete
  `<out>/amigaos/target` first: cargo does not notice a changed std and fails
  with "found possibly newer version of crate". With a compiler that has the
  struct-return fix also set `CFLAGS_powerpc_unknown_amigaos="-mcrt=clib4 -DHAVE_ENDIAN_H"`.
- cc-rs does not pass `-mcrt=clib4`: without the `CFLAGS` in
  `cargo/amigaos.toml` the C code is compiled against newlib.
- `strip = true` makes a file AmigaOS will not load; `"debuginfo"` works.
- The release build needs `RUST_TOOLCHAIN_AMIGA=amigaos-abi` (struct return
  and `patches/rust-std-no-dirfd.patch`); the std is rebuilt in the WSL
  worktree `~/amigaos-rust-abi` with `BOOTSTRAP_SKIP_TARGET_SANITY=1` and
  `amiga/bin` in `PATH`.
- clib4's `accept()` gives a blocking socket (by design, as Linux), and
  `dirfd()` gives 0 for a directory stream (clib4 issue 225).
- A `harper-ls` session on QEMU needs 40 s between messages; the server
  waits for the answer to its `workspace/configuration` request (id 0).
- With the PC under load a release build takes 25 minutes and cargo's lines
  do not reach a redirected log until the end.
- `Harper` is built with `tools/build.sh resident` (and `resident-host`);
  do not run a test of `<out>/host/Harper` while it builds: the copy fails
  with "Text file busy".
- ARexx: `CALL` sets `RESULT` too, so a script keeps a command's result
  before it calls a function. A ReadArgs value with spaces is
  `KEY="a b"`, not `"KEY=a b"` (DOS error 118).
- A std program started from Workbench has no arguments
  (`std::env::args().len() == 0`), and its first print opens a console.
- In a DevHub run the error stream goes where standard output goes.
- `exit()` from the SIGINT handler hangs the program while rayon's threads
  work (it then ignores Ctrl-C too). harper-cli's handler only sets a flag
  once `platform::defer_break()` was called; `end_if_interrupted()` ends it.
- A new Harper release: move the submodule, `tools/build.sh lock`, check that
  the versions in `patches/` still match `Cargo.lock.amigaos`. `lock` moves
  many crates to newer versions: keep the old lockfile and add by hand only
  what the patch needs (harper-core depends on `bincode`; `tools/build.sh
  host` adds that line to upstream's `Cargo.lock` with `sed`).
- The dictionary file (`harper-core/src/spell/stored.rs`): must be made on
  the machine that reads it (word ids are hashes that differ between PC and
  PowerPC); never under `ENVARC:` (ENV: copies it into RAM); an empty
  variable reads as unset in clib4, so `off` turns it off; a DevHub run
  hides the "Please insert volume" requester that `NoRequesters` prevents.
