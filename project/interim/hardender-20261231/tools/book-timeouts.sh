#!/bin/bash
# 把 runtime timeout.txt 中未入账的行批量登记进权威 CSV（missed 不在此处理——需宽面复判）
set -u
CSV=/home/z/swarm-ezr2/project/interim/hardender-20261231/ledger/judged-worker-final.csv
TXT=/home/z/swarm-ezr2/.work/tmp/mo-worker/mutants.out/timeout.txt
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