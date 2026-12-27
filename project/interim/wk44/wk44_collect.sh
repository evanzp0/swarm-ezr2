#!/usr/bin/env bash
set -u
SW=/home/z/my-project/swarm-ezr2
LEDGER=$SW/.work/tmp/mutants/worker-wk44
SUM=$SW/.work/tmp/wk44-summary.txt
REGFILE=$SW/.work/tmp/reg/wk44-kill.txt
mkdir -p "$LEDGER/mutants.out"
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
export RUSTUP_TOOLCHAIN=nightly-2026-12-20
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_TARGET_DIR=$SW/.work/tmp/mutants-target
cd "$SW/project/ezr"
touch src/engine/supervisor/download/worker.rs
N=${WK44_START:-0}
i=0
while IFS= read -r REG; do
  [ -z "$REG" ] && continue
  i=$((i+1))
  if [ "$i" -le "$N" ]; then continue; fi
  echo "== [$i] $REG"
  rm -rf /tmp/cargo-mutants-ezr-*.tmp
  timeout 240 cargo mutants -j 1 --no-shuffle \
    -o "$LEDGER" --file src/engine/supervisor/download/worker.rs \
    -F "$REG" --cargo-arg=--bin --cargo-arg=ezr \
    --build-timeout 150 --timeout 200 --baseline skip \
    -- "supervisor::download::tests" > "$LEDGER/last.log" 2>&1
  V=unknown
  for f in caught missed timeout unviable; do
    L=$(wc -l < "$LEDGER/mutants.out/$f.txt" 2>/dev/null || echo 0)
    if [ "$L" -ge 1 ]; then V=$f; break; fi
  done
  printf '%s %s\n' "$V" "$REG" >> "$SUM"
  echo "   verdict=$V  (summary 共 $(wc -l < "$SUM") 行)"
done < "$REGFILE"
echo "DONE"
