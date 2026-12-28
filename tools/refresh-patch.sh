#!/bin/bash
# Write the changes made in harper/ to patches/harper-amigaos.patch.
# Run after editing Harper's files; the lockfile is left out (Cargo.lock.amigaos).
set -euo pipefail
root="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
cd "$root/harper"
git add -N .
git diff --binary -- . ':(exclude)Cargo.lock' > "$root/patches/harper-amigaos.patch"
git reset -q
echo "patches/harper-amigaos.patch: $(grep -c '^diff --git' "$root/patches/harper-amigaos.patch") files"
