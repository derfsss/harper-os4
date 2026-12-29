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
  exit 20, "freed signals 00000001". `tools/build.sh` therefore uses the local
  image `clib4-dev:os4-gcc15` (SDK 2.6, made by the clib4 project). WSL has
  its own Docker engine: a new image is copied in with `docker save` on
  Windows and `docker load` in WSL.
- Another compiler: `RUST_TOOLCHAIN_AMIGA=<toolchain> tools/build.sh`. Delete
  `<out>/amigaos/target` first: cargo does not notice a changed std and fails
  with "found possibly newer version of crate". With a compiler that has the
  struct-return fix also set `CFLAGS_powerpc_unknown_amigaos="-mcrt=clib4 -DHAVE_ENDIAN_H"`.
- cc-rs does not pass `-mcrt=clib4`: without the `CFLAGS` in
  `cargo/amigaos.toml` the C code is compiled against newlib.
- `strip = true` makes a file AmigaOS will not load; `"debuginfo"` works.
- A new Harper release: move the submodule, `tools/build.sh lock`, check that
  the versions in `patches/` still match `Cargo.lock.amigaos`.
