#!/bin/bash
# 中面复判 runner（-- supervisor --skip wk44 = 84 测/99s；--timeout 150 > 面裸耗时 99s）
# 用法: medium-run.sh <src文件> <outdir名> <-F 圈定正则> <-E 排除正则或空> <日志名>
set -u
F="$1"; O="$2"; FF="$3"; EX="$4"; LOG="$5"
ROOT=/home/z/projects/draft-8471c5ec-c7fe-40df-b845-d4ada44aed4e/swarm-ezr2
rm -rf /tmp/cargo-mutants-ezr-*.tmp
touch "$ROOT/project/ezr/$F"
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
export RUSTUP_TOOLCHAIN=nightly-2026-12-20
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_TARGET_DIR="$ROOT/.work/tmp/mutants-target"
export CARGO="$HOME/.rustup/toolchains/nightly-2026-12-20-x86_64-unknown-linux-gnu/bin/cargo"
ARGS=(-f "$F" -o "$ROOT/.work/tmp/$O" -j 1 --no-shuffle --iterate --baseline skip --build-timeout 240 --timeout 150 --cargo-arg=--bin --cargo-arg=ezr -F "$FF")
if [ -n "$EX" ]; then ARGS+=(-E "$EX"); fi
cd "$ROOT/project/ezr" || exit 2
timeout 590 cargo mutants "${ARGS[@]}" ${FACEARGS:-"-- supervisor --skip wk44"} > "$ROOT/.work/$LOG" 2>&1
echo "exit=$? (124=块窗截断属正常,断点续跑)"
