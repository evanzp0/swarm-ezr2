#!/usr/bin/env python3
# hardender 20261231 续跑轮适配版（ROOT 已更新到本会话树）
# 用法: harvest.py <outdir名> <src文件相对路径> <标签>
# 职责: 合并当前 mutants.out 与全部快照到 judged.csv;重建 missed+timeout 精确排除集;
#       对账 --list 差集;快照当前 mutants.out
import os, re, subprocess, sys
from collections import Counter

O = sys.argv[1]; SRC = sys.argv[2]
ROOT = '/home/z/projects/draft-8471c5ec-c7fe-40df-b845-d4ada44aed4e/swarm-ezr2'
B = f'{ROOT}/.work/tmp/{O}'
M = f'{B}/mutants.out'
S = f'{ROOT}/.work/ledger-snapshots'

rows = {}
def ingest(p, key):
    if os.path.exists(p):
        for l in open(p):
            l = l.strip()
            if l:
                rows[l] = key

KEYS = [('caught.txt','caught'),('previously_caught.txt','caught'),
        ('missed.txt','missed'),('timeout.txt','timeout'),('unviable.txt','unviable')]
for sd in sorted(os.listdir(S)) if os.path.isdir(S) else []:
    if sd.startswith(O):
        for fn, key in KEYS: ingest(f'{S}/{sd}/{fn}', key)
for fn, key in KEYS: ingest(f'{M}/{fn}', key)

with open(f'{B}/judged.csv','w') as f:
    for k,v in sorted(rows.items()): f.write(v+'|'+k+'\n')

mt = sorted(k for k,v in rows.items() if v in ('missed','timeout'))
open(f'{B}/excluded-ids.txt','w').write('\n'.join(mt)+'\n')
rx = '|'.join('^'+re.escape(i)+'$' for i in mt)
open(f'{B}/excluded-regex.txt','w').write(rx)

os.makedirs(S, exist_ok=True)
snap = f'{S}/{O}-{sys.argv[3] if len(sys.argv)>3 else "snap"}'
subprocess.run(['cp','-a',M,snap], check=False)

lst = subprocess.run(['cargo','mutants','--list'], cwd=f'{ROOT}/project/ezr', capture_output=True, text=True,
                     env={**os.environ,
                          'PATH': os.path.expanduser('~/.cargo/bin')+os.pathsep+os.path.expanduser('~/.local/bin')+os.pathsep+os.environ.get('PATH',''),
                          'RUSTUP_TOOLCHAIN':'nightly-2026-12-20'}).stdout
all_ids = set(l.strip() for l in lst.splitlines() if l.strip().startswith('src/'))
file_ids = set(i for i in all_ids if SRC in i)
judged_ids = set(rows.keys())
gap = sorted(file_ids - judged_ids)
with open(f'{B}/remaining.txt','w') as f: f.write('\n'.join(gap)+'\n')
print(f'{O}: judged={len(rows)} {dict(Counter(rows.values()))} | file total={len(file_ids)} remaining={len(gap)}')
