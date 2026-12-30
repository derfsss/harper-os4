#!/usr/bin/env python3
"""Takes this computer's folder names out of a built program.

    python3 tools/scrub.py <program> <home> <repository>

tools/build.sh maps the home folder and the repository for everything it
compiles. The Rust standard library is built before that and still names the
home folder in the source paths of its own parts. Those are replaced here by
a name of the same length, so that nothing in the file moves. Then the file
is searched for the user's name and for the folders above the repository;
finding one is an error.
"""
import os, sys


def main():
    program, home, repository = sys.argv[1:4]
    data = open(program, 'rb').read()
    home = home.rstrip('/').encode()
    user = os.path.basename(home)
    plain = os.path.dirname(home) + b'/' + b'x' * len(user)
    count = data.count(home)
    data = data.replace(home, plain)
    # The names that must not be in a published file.
    names = {user}
    for part in os.path.dirname(repository.rstrip('/')).encode().split(b'/'):
        if len(part) >= 5 and part not in (b'Projects',):
            names.add(part)
    left = {name.decode(): data.count(name) for name in sorted(names) if name in data}
    if left:
        sys.exit(f'{program}: still names this computer: {left}')
    if count:
        open(program, 'wb').write(data)
    print(f'{os.path.basename(program)}: {count} paths of the standard library renamed; '
          f'none of {", ".join(sorted(n.decode() for n in names))} in it')


main()
