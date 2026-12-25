#!/usr/bin/env bash
# 用法: mut_chunk.sh <ledger名> <源文件相对src> <build选择器目标> <测试滤选串> [块序号]
# 纪律: 每块前 rm scratch + touch 被测文件; 滚动 -E 排除已判位点; 账本并集自维护
set -u
SW=/home/z/my-project/swarm-ezr2
EZ=$SW/project/ezr
LEDGER=$SW/.work/tmp/mutants/$1
SRC=$2
CARGOSEL=$3
FILTER=$4
CHUNK=${5:-auto}
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export RUSTUP_TOOLCHAIN=nightly-2026-12-20
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_TARGET_DIR=$SW/.work/tmp/mutants-target

MO=$LEDGER/mutants.out
[ -d "$MO" ] || { echo "ledger 不存在: $MO"; exit 9; }

# judged-all 并集（持久清单，唯一权威账）= 上一轮 U ∪ 当前账 txt ∪ .old 账 txt
U=$LEDGER/judged-all.txt
UPREV=$LEDGER/judged-all.prev.txt
[ -f "$U" ] && cp "$U" "$UPREV"
{ [ -f "$UPREV" ] && cat "$UPREV"; } > "$U"
for D in "$MO" "$LEDGER/mutants.out.old"; do
  for f in caught missed timeout unviable previously_caught; do
    [ -f "$D/$f.txt" ] && cat "$D/$f.txt" >> "$U"
  done
done
sort -u -o "$U" "$U"
JUDGED=$(wc -l < "$U")

# 生成 -E 精确名正则（转义正则元字符，全名锚定）
DBG=$SW/.work/tmp/${1}-reggen-debug.txt
REG=$(python3 - "$U" 2>"$DBG" <<'PYEOF'
import re, sys
names = [l.rstrip('\n') for l in open(sys.argv[1]) if l.strip()]
esc = [re.escape(n) for n in names]
print('^(' + '|'.join(esc) + ')$' if esc else 'ZZZNOMATCHZZZ')
PYEOF
)
if [ -z "$REG" ]; then echo "REG 为空（python 失败），中止以免空正则排除一切"; cat "$DBG"; exit 8; fi
printf 'REG_LEN=%s U_LINES=%s PY_ERR=%s\n' "${#REG}" "$(wc -l < "$U")" "$(cat "$DBG")" > "$SW/.work/tmp/${1}-reggen-state.txt"

cd "$EZ"
rm -rf /tmp/cargo-mutants-ezr-*.tmp
touch "src/$SRC"
LOG=$SW/.work/tmp/${1}-chunk-${CHUNK}.log
if [ "${DRY_RUN:-0}" = 1 ]; then
  printf 'DRY: ' && printf '%q ' timeout 560 cargo mutants -j 1 --no-shuffle --iterate -o "$LEDGER" --file "$SRC" --cargo-arg=--bin --cargo-arg=$CARGOSEL --build-timeout 150 --timeout 120 -E "$REG" -- "$FILTER" && echo && exit 0
fi
timeout 560 cargo mutants -j 1 --no-shuffle --iterate \
  -o "$LEDGER" --file "src/$SRC" \
  --cargo-arg=--bin --cargo-arg=$CARGOSEL \
  --build-timeout 150 --timeout 120 \
  -E "$REG" \
  -- "$FILTER" > "$LOG" 2>&1
EC=$?
{ [ -f "$UPREV" ] && cat "$UPREV"; } > "$LEDGER/.union.tmp"
for D in "$MO" "$LEDGER/mutants.out.old"; do
  for f in caught missed timeout unviable previously_caught; do
    [ -f "$D/$f.txt" ] && cat "$D/$f.txt" >> "$LEDGER/.union.tmp"
  done
done
sort -u -o "$U" "$LEDGER/.union.tmp" && rm -f "$LEDGER/.union.tmp"
JUDGED2=$(wc -l < "$U")
echo "exit=$EC judged_before=$JUDGED judged_after=$JUDGED2 本块新判=$((JUDGED2-JUDGED))"
grep -E "MISSED|Caught" "$LOG" | tail -4
