import re, sys
o = sys.argv[1]
base = f'/home/z/my-project/swarm-ezr2/.work/tmp/{o}'
names = set()
for l in open(f'{base}/judged.csv'):
    l = l.strip()
    if l: names.add(l.split('|',1)[1])
rx = '|'.join('^'+re.escape(n)+'$' for n in sorted(names))
open(f'{base}/excluded-regex.txt','w').write(rx)
print(f'{o} excluded(judged)={len(names)}')
