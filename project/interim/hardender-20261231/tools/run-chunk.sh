#!/bin/bash
# 用法: run-chunk.sh <src文件> <outdir名> <test滤选面> <chunk日志名>
# 前置: .work/tmp/<outdir>/excluded-regex.txt 存在则作为 -E 排除集
set -u
F="$1"; O="$2"; FACE="$3"; LOG="$4"
ROOT=/home/z/projects/draft-172c8295-aa05-4f43-a342-4c6304f3f6c4/swarm-ezr2
EX=""
if [ -f "$ROOT/.work/tmp/$O/excluded-regex.txt" ]; then
  EX=$(cat "$ROOT/.work/tmp/$O/excluded-regex.txt")
fi
rm -rf /tmp/cargo-mutants-ezr-*.tmp
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
export RUSTUP_TOOLCHAIN=nightly-2026-12-20
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_TARGET_DIR="$ROOT/.work/tmp/mutants-target"
export CARGO="$HOME/.rustup/toolchains/nightly-2026-12-20-x86_64-unknown-linux-gnu/bin/cargo"
ARGS=(-f "$F" -o "$ROOT/.work/tmp/$O" -j 1 --no-shuffle --iterate --baseline skip --build-timeout 240 --timeout 90 --cargo-arg=--bin --cargo-arg=ezr)
if [ -n "$EX" ]; then ARGS+=(-E "$EX"); fi
timeout 570 cargo mutants "${ARGS[@]}" -- "$FACE" > "$ROOT/.work/$LOG" 2>&1
echo "exit=$? (124=块窗截断属正常,断点续跑)"
