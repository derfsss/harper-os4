# CLAUDE.md: harper-os4

The AmigaOS 4 port of Automattic's Harper. Goal (user, 2026-12-28): `harper-cli`
as a polished Shell command first. Private repo derfsss/harper-os4.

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
- Machines only through DevHub. The test machine is `qemu-amigaone-rs`
  (clib4.library 2.6 of 28.12.2026 in `LIBS:` since 2026-12-28).
- clib4 faults go to derfsss/clib4 as issues, and the clib4-dev session is told.
- Compare every output with a host build of the same sources
  (`tests/README.md`): the PowerPC build must match byte for byte.
- Do not push without the user's go-ahead (the first push of the private repo
  was approved 2026-12-28).

## Facts that cost time

- Without an error stream `pthread_create` fails with EAGAIN (clib4 issue
  #647, closed): `lint` then dies in rayon's thread pool, exit 20, "freed
  signals 00000001". The code is in `libpthread.a`, linked into the program
  from the compiler image's clib4 SDK (2.5 in os4-gcc15-3.6.1); a newer
  clib4.library does not change it, only relinking against SDK 2.6 does.
  A DevHub run has no error stream: add `*>file` to the command.
  `--no-parallel` does not avoid the pool.
- cc-rs does not pass `-mcrt=clib4`: without the `CFLAGS` in
  `cargo/amigaos.toml` the C code is compiled against newlib.
- `strip = true` makes a file AmigaOS will not load; `"debuginfo"` works.
- A new Harper release: move the submodule, `tools/build.sh lock`, check that
  the versions in `patches/` still match `Cargo.lock.amigaos`.
