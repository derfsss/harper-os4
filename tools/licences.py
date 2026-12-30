#!/usr/bin/env python3
"""Writes doc/THIRD-PARTY.txt: the licence texts of every crate linked into
harper-cli, harper-ls or Harper (resident/) for powerpc-unknown-amigaos. Run under Linux or WSL after a change
of Cargo.lock.amigaos or of the patched crates:

    python3 tools/licences.py

Of several licences the first of MIT, Apache 2.0 and the others is taken, if
the crate holds its text. A text with a copyright line is never made up:
without a file in the crate only a licence whose text is the same for everyone
(tools/licences/) can be used. Anything else is listed and stops the script.
"""
import json, os, re, shutil, subprocess, sys

root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
harper = os.path.join(root, 'harper')
TARGET = 'powerpc-unknown-amigaos'
CARGO = ['cargo', '+' + os.environ.get('RUST_TOOLCHAIN_AMIGA', 'amigaos'),
         '--config', os.path.join(root, 'cargo', 'amigaos.toml')]

# Words that are only in this licence's text.
SIGNS = {
    'MIT': 'Permission is hereby granted, free of charge',
    'Apache-2.0': 'Apache License',
    'BSD-3-Clause': 'Neither the name',
    'BSD-2-Clause': 'Redistributions in binary form',
    'ISC': 'Permission to use, copy, modify, and/or distribute',
    'Zlib': 'This software is provided \'as-is\'',
    'MPL-2.0': 'Mozilla Public License',
    'Unicode-3.0': 'UNICODE LICENSE V3',
    'BSL-1.0': 'Boost Software License',
    'CC0-1.0': 'CC0 1.0',
    'Unlicense': 'This is free and unencumbered software',
}
# Licences whose text is the same for everyone.
SAME = ['Apache-2.0', 'BSL-1.0', 'MPL-2.0', 'CC0-1.0', 'Unlicense']


def read(*path):
    text = open(os.path.join(*path), encoding='utf-8', errors='replace').read()
    return '\n'.join(l.rstrip() for l in text.strip().splitlines())


def run(args, cwd=harper):
    done = subprocess.run(CARGO + args, cwd=cwd, capture_output=True, text=True)
    if done.returncode:
        sys.exit(done.stderr)
    return done.stdout


def of(d, part, crate):
    """The licence that is taken, and its text."""
    own = os.path.join(root, 'tools', 'licences', 'crates', crate + '.txt')
    if os.path.isfile(own):
        # A crate published without its licence text: the text of its
        # repository at that version, or a note saying what there is.
        return part.strip('() '), read(own)
    files = [n for n in sorted(os.listdir(d))
             if re.match(r'(LICEN[CS]E|COPYING|UNLICENSE)', n, re.I) and os.path.isfile(os.path.join(d, n))]
    can = [l.strip() for l in re.split(r' OR |/', part.strip('() '))]
    for l in sorted(can, key=lambda l: list(SIGNS).index(l) if l in SIGNS else 99):
        hit = [n for n in files if l in SIGNS and SIGNS[l].lower() in ' '.join(read(d, n).split()).lower()]
        hit = [n for n in hit if l.split('-')[0].upper() in n.upper()] or hit
        if hit:
            return l, read(d, hit[0])
        if l in SAME:
            return l, read(root, 'tools', 'licences', l + '.txt')
    return None


def main():
    lock = os.path.join(harper, 'Cargo.lock')
    keep = lock + '.upstream'
    shutil.copy(lock, keep)
    shutil.copy(os.path.join(root, 'Cargo.lock.amigaos'), lock)
    try:
        meta = json.loads(run(['metadata', '--locked', '--format-version', '1',
                               '--filter-platform', TARGET]))
        tree = run(['tree', '--offline', '--locked', '-p', 'harper-cli', '-p', 'harper-ls', '-e', 'normal',
                    '--target', TARGET, '--prefix', 'none', '-f', '{p}|{l}|{r}'])
    finally:
        shutil.move(keep, lock)
    where = {(p['name'], p['version']): os.path.dirname(p['manifest_path']) for p in meta['packages']}
    # The resident program is a package of its own, with the lockfile
    # tools/build.sh gives it.
    resident = os.path.join(root, 'resident')
    shutil.copy(os.path.join(root, 'Cargo.lock.amigaos'), os.path.join(resident, 'Cargo.lock'))
    meta = json.loads(run(['metadata', '--format-version', '1', '--filter-platform', TARGET], resident))
    tree += run(['tree', '--offline', '-e', 'normal', '--target', TARGET, '--prefix', 'none',
                 '-f', '{p}|{l}|{r}'], resident)
    where.update({(p['name'], p['version']): os.path.dirname(p['manifest_path']) for p in meta['packages']})

    texts, missing = {}, []
    for line in sorted(set(re.sub(r' \(\*\)$', '', l) for l in tree.splitlines() if l)):
        what, licence, source = line.split('|')
        name, version = what.split()[:2]
        version = version[1:]
        d = where[name, version]
        if d.startswith(harper) or d == resident:
            continue  # Harper's own crates and the port's: the LICENSE of the package.
        got = [of(d, p, name + '-' + version) for p in licence.split(' AND ')]
        if None in got or not licence:
            missing.append(line)
            continue
        text = '\n\n'.join(dict.fromkeys(t for _, t in got))
        for n in sorted(os.listdir(d)):
            if n.upper().startswith('NOTICE'):
                text += '\n\n' + read(d, n)
        used = ' AND '.join(dict.fromkeys(l for l, _ in got))
        texts.setdefault(text, []).append(f'{name} {version}  ({used})  {source}')
    if missing:
        sys.exit('No licence text found for:\n' + '\n'.join(missing))

    parts = sum(map(len, texts.values()))
    more = [('Rust standard library  (MIT)  https://github.com/rust-lang/rust', 'rust-std.txt'),
            ('clib4 start-up code and link libraries  (BSD-3-Clause)  https://github.com/AmigaLabs/clib4', 'clib4.txt'),
            ('clib4 thread code (libpthread)  (Zlib)  https://github.com/AmigaLabs/clib4', 'clib4-pthread.txt')]
    for name, file in more:
        texts.setdefault(read(root, 'tools', 'licences', 'parts', file), []).append(name)
    out = read(root, 'tools', 'licences', 'HEAD.txt') + '\n'
    for text, users in sorted(texts.items(), key=lambda t: t[1]):
        out += '\n' + '=' * 78 + '\n' + '\n'.join(users) + '\n\n' + text + '\n'
    # AmigaOS text is ISO 8859-1: names keep their letters, a long dash becomes '-'.
    out = out.replace('\u2014', '-').replace('\u2013', '-').replace('\u2018', "'").replace('\u2019', "'").replace('\u201c', '"').replace('\u201d', '"')
    bad = sorted(set(c for c in out if ord(c) > 255))
    to = os.path.join(root, 'doc', 'THIRD-PARTY.txt')
    open(to, 'w', encoding='latin-1', newline='\n').write(out)
    print(f'doc/THIRD-PARTY.txt: {parts} crates, {len(texts)} texts, {len(out)} bytes, characters outside ISO 8859-1: {len(bad)}')


main()
