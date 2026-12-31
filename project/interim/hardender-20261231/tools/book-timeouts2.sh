#!/bin/bash
# 用法: book-timeouts2.sh <outdir名> <权威csv路径>
set -u
O="$1"; CSV="$2"
TXT=/home/z/swarm-ezr2/.work/tmp/$O/mutants.out/timeout.txt
[ -f "$TXT" ] || exit 0
python3 - "$CSV" "$TXT" <<'EOF'
import sys
csvp, txtp = sys.argv[1], sys.argv[2]
have=set()
for l in open(csvp):
    l=l.strip()
    if l: have.add(l.split('|',1)[1])
new=[l.strip() for l in open(txtp) if l.strip() and l.strip() not in have]
if new:
    with open(csvp,'a') as f:
        for n in new: f.write('timeout|'+n+'\n')
    print("booked timeouts:",len(new))
else:
    print("no new timeouts")
EOF
sort -t'|' -k2 "$CSV" -o "$CSV.tmp" && mv "$CSV.tmp" "$CSV"
wc -l < "$CSV"