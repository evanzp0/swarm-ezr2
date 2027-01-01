import sys, glob
o = sys.argv[1]
p = f'/home/z/my-project/swarm-ezr2/.work/tmp/{o}/judged.csv'
lines = open(p).read().splitlines()
targets = set()
for f in glob.glob(f'/home/z/my-project/swarm-ezr2/.work/ledger-snapshots/{o}-*/unviable.txt'):
    for l in open(f):
        l = l.strip()
        if l:
            targets.add(l)
n = 0
for i, l in enumerate(lines):
    name = l.split('|', 1)[1] if '|' in l else ''
    if name in targets and not l.startswith('unviable|'):
        lines[i] = 'unviable|' + name
        n += 1
open(p, 'w').write('\n'.join(lines) + '\n')
print(f"unviable restored: {n} (targets {len(targets)})")
