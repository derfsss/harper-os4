#!/bin/bash
# Makes the compiler image tools/build.sh uses: clib4-dev:os4-gcc15 with its
# clib4 SDK replaced by the one in clib4.lha from OS4Depot, the archive users
# install clib4.library from. The static part of clib4 (libpthread.a, libc.a,
# the crt objects) must be of the same build as the installed library.
#
#     tools/sdk-image.sh <clib4.lha>
#
# Run it with the Docker engine that builds (WSL has its own). Needs lha.
set -euo pipefail
archive="$(readlink -f "$1")"
sha256=92f2c0673afe1c45b8333ce334beb87b58b165c1fc0331dfe077c9363e75d014
image=harper-os4:clib4-os4depot-2.6
echo "$sha256  $archive" | sha256sum -c -
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
(cd "$work" && lha xq "$archive" && mv clib4/include clib4/lib . && rm -rf clib4)
cat > "$work/Dockerfile" <<'D'
FROM clib4-dev:os4-gcc15
RUN rm -rf /opt/ppc-amigaos/ppc-amigaos/SDK/clib4/include \
           /opt/ppc-amigaos/ppc-amigaos/SDK/clib4/lib \
           /opt/ppc-amigaos/ppc-amigaos/SDK/clib4/clib4.library*
COPY include /opt/ppc-amigaos/ppc-amigaos/SDK/clib4/include
COPY lib /opt/ppc-amigaos/ppc-amigaos/SDK/clib4/lib
D
docker build -q -t "$image" "$work"
echo "== $image, libpthread.a:"
docker run --rm "$image" sha256sum /opt/ppc-amigaos/ppc-amigaos/SDK/clib4/lib/libpthread.a
