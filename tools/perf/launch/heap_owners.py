#!/usr/bin/env python3
"""Live heap by owner from `malloc_history <pid> -allBySize` (run.py --malloc-stacks).

    python3 tools/perf/launch/heap_owners.py <run>/malloc_history.txt [depth] [top]

Each live allocation's stack is attributed to its innermost frame in the app's own code (quiet_md,
fdl_core, gpui) that is not generic plumbing (alloc, core, std, hashbrown, serde): with depth 2,
that frame and its caller. Prints MB and blocks per owner, largest first.
"""
import re, sys
from collections import defaultdict

GENERIC = re.compile(r'(alloc[0-9]|core[0-9]|std[0-9]|hashbrown|serde|smallvec|indexmap|_\$LT\$alloc|__rust|DYLD-STUB|'
                     r'malloc|calloc|realloc|operator new|Rc|Arc|clone|Clone|from_iter|FromIterator|extend|Extend|collect|to_owned|to_string|'
                     r'into_iter|IntoIter|SpecFrom|reserve|grow|insert|push|Vec|String|BTree|HashMap|RawTable|Entry)')
OWN = re.compile(r'(quiet_md|fdl_core|gpui)')


def short(frame):
    frame = re.sub(r'\s+\(in [^)]*\).*', '', frame).strip()
    m = re.findall(r'\d+([a-z][a-z_0-9]{2,})', frame)
    return '::'.join(m[-3:]) if m else frame[:80]


def main():
    path = sys.argv[1]
    depth = int(sys.argv[2]) if len(sys.argv) > 2 else 1
    top = int(sys.argv[3]) if len(sys.argv) > 3 else 25
    owners = defaultdict(lambda: [0, 0])
    total = 0
    for line in open(path, errors='replace'):
        m = re.match(r'\s*(\d+) calls? for ([\d,]+) bytes: (.*)', line)
        if not m:
            continue
        calls, size, stack = int(m.group(1)), int(m.group(2).replace(',', '')), m.group(3)
        total += size
        frames = [f for f in stack.split(' | ')]
        own = [i for i, f in enumerate(frames) if OWN.search(f)]
        key = '(system)'
        if own:
            pick = [i for i in own if not GENERIC.search(short(frames[i]))] or own
            i = pick[-1]
            key = ' < '.join(short(frames[j]) for j in range(i, max(-1, i - depth), -1))
        owners[key][0] += size
        owners[key][1] += calls
    print(f'live heap {total / 2**20:.1f} MB')
    for k, (b, n) in sorted(owners.items(), key=lambda x: -x[1][0])[:top]:
        print(f'{b / 2**20:8.1f} MB {n:9d}  {k}')


if __name__ == '__main__':
    main()
