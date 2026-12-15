#!/usr/bin/env python3
"""v1.68 轮 PTY 验证（pieces 在传窗口 bug 修复轮，specifier 会话直接落地）：

bug：操作者 20261202「通过 ezr-demo 观察到 http 任务的 pieces 窗口中的块显示不符合逻辑，
比如『正在下载』的 block 和并发数不符」——根因 = demo 段快照 reserved 实现为整段
（未领段亦在传）且 cursor 不逐帧推进 → 下载中全网格 🟦 ≫ 并发数。修正（D106/D107）：
认领在写窗口 = 前沿所在显示块内（每活动连接至多点亮其前沿所在 1 块）+ cursor 逐帧
同步 + x/y 与网格 🟩 计数同源（含末块零头收口）。

G. 🟦 计数与并发数相符（D106）：
   G1 media（并发 1）网格 🟦 块数 == 1（逐块点亮，与元信息「并发 1」一致）
   G2 ubuntu（并发 8）网格视口 🟦 块数 ≤ 8（原 bug 形态为整屏 🟦 ≫ 并发）
   G3 ubuntu 元信息行「块 · 并发 8」在位（并发 = 实际连接数口径不变）
H. x/y 与网格同源（D107）：ffmpeg 完成任务 96.4 MB（非 1 MiB 整倍，y = 92）
   元信息 = 「92/92 块」且网格全 🟩（原 Σfloor 形态 x = 91/92 判废）
C. 暂停臂复核：暂停后网格 🟦 = 0（D103 暂停臂随本轮修正保持）

用法：python3 scripts/verify_v168.py [program]
（默认 target/release 构建，缺失时回退 bin/ 随包预编译副本）
"""
import os
import pty
import select
import fcntl
import struct
import sys
import termios
import time
import types
import re

ROWS, COLS = 44, 120
BAD = 0
SEL_MARK = "\u258c"
ACTIVE = "\U0001F7E6"
DONE = "\U0001F7E9"
PARTIAL = "\U0001F7E8"
EMPTY = "\u2B1C"
LEGEND_D = "\u6b63\u5728\u4e0b\u8f7d"
LEGEND_P = "\u90e8\u5206\u4e0b\u8f7d"


def check(name, cond, detail=""):
    global BAD
    BAD += not cond
    print(f"  [{'PASS' if cond else 'FAIL'}] {name}" + (f" —— {detail}" if detail and not cond else ""))


src = open("scripts/check_popup_integrity.py").read()
cut = src.find('if __name__ == "__main__":')
if cut > 0:
    src = src[:cut]
mod = types.ModuleType("cpi")
exec(compile(src, "cpi", "exec"), mod.__dict__)
mod.ROWS = ROWS
CONT = mod.CONT


class Session:
    def __init__(self, program):
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            os.environ["TERM"] = "xterm-256color"
            os.execvp(program, [program])
            os._exit(1)
        fcntl.ioctl(self.fd, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
        self.term = mod.MiniTerm(ghost=False, cols=COLS)

    def rd(self, sec):
        end = time.time() + sec
        while time.time() < end:
            r, _, _ = select.select([self.fd], [], [], 0.02)
            if self.fd in r:
                try:
                    data = os.read(self.fd, 1 << 16)
                except OSError:
                    return
                if not data:
                    return
                self.term.feed(data)

    def send(self, payload, wait=0.4):
        os.write(self.fd, payload)
        self.rd(wait)

    def rows(self):
        return ["".join(c for c in self.term.grid[y] if c != CONT) for y in range(ROWS)]

    def screen(self):
        return "\n".join(self.rows())

    def close(self):
        try:
            os.write(self.fd, b"\x03")
            self.rd(0.5)
        finally:
            os.close(self.fd)


def selected_row_has(scr, frag):
    return any(SEL_MARK in r and frag in r for r in scr.splitlines())


def scroll_until(s, pred, key, max_steps=24, wait=0.15):
    for i in range(max_steps):
        s.rd(0.15)
        if pred(s.screen()):
            return True
        s.send(key, wait)
    return False


def legend_of(s):
    return next((r for r in s.rows() if LEGEND_D in r and LEGEND_P in r), "")


def grid_body(s):
    lg = legend_of(s)
    return [r for r in s.rows() if r != lg]


def count_active(s):
    return sum(r.count(ACTIVE) for r in grid_body(s))


def meta_line_of(s, anchor):
    return next((r for r in s.rows() if anchor in r and "块 · 并发" in r), "")


def main():
    _here = os.path.dirname(os.path.abspath(__file__))
    _build = os.path.join(_here, "..", "target", "release", "ezr-tui-demo")
    _fallback = os.path.join(_here, "..", "bin", "ezr-tui-demo")
    default_prog = _build if os.path.exists(_build) else _fallback
    program = sys.argv[1] if len(sys.argv) > 1 else default_prog

    s = Session(program)
    try:
        s.rd(1.6)

        print("== G. 🟦 计数与并发数相符（D106） ==")
        got = scroll_until(
            s,
            lambda t: selected_row_has(t, "feed-pack-24m.zip"),
            b"\x1b[B",
            24,
        )
        check("G0 选中 feed-pack（HTTP 下载中，并发 4，24 块全网格单屏可视）", got)
        s.send(b"P", 0.7)
        scr = s.screen()
        check("G1a 弹窗打开且元信息「块 · 并发 4」", "分块状态" in scr and "块 · 并发 4" in scr,
              meta_line_of(s, "HTTP")[:80])
        counts = [count_active(s) for _ in range(6)]
        check("G1b 网格 🟦 块数 == 4（每活动连接点亮其前沿所在 1 块，D106）",
              all(c == 4 for c in counts), f"samples={counts}")
        s.send(b"\x1b", 0.4)

        for _ in range(24):
            s.send(b"\x1b[A", 0.1)
        s.rd(0.3)
        got = scroll_until(s, lambda t: selected_row_has(t, "ubuntu-24.04.2"), b"\x1b[A", 8)
        check("G2a 选中 ubuntu（HTTP 下载中，并发 8）", got)
        s.send(b"P", 0.7)
        check("G3 元信息行「块 · 并发 8」（实际连接数口径）", "块 · 并发 8" in s.screen(),
              meta_line_of(s, "1.00 MiB")[:80])
        counts2 = [count_active(s) for _ in range(8)]
        check("G2b 视口 🟦 块数 ≤ 并发 8（原 bug 全屏 🟦 ≫ 并发，D106 上界）",
              all(0 < c <= 8 for c in counts2), f"samples={counts2}")
        s.send(b" ", 0.6)
        s.send(b"P", 0.7)
        counts3 = [count_active(s) for _ in range(3)]
        check("C 暂停臂复核：暂停后网格 🟦 = 0（D103 保持）",
              all(c == 0 for c in counts3), f"samples={counts3}")
        s.send(b"\x1b", 0.4)

        print("== H. x/y 与网格同源（D107，完成态含末块零头） ==")
        s.send(b"]", 0.6)
        got = scroll_until(s, lambda t: selected_row_has(t, "ffmpeg-master-amd64"), b"\x1b[B", 8)
        check("H0 切「已完成」页签并选中 ffmpeg（HTTP 已完成，96.4 MB）", got)
        s.send(b"P", 0.7)
        scr3 = s.screen()
        meta3 = next((r for r in s.rows() if "块大小 1.00 MiB" in r), "")
        m = re.search(r"(\d+)/(\d+) 块", meta3)
        check("H1 元信息 = 92/92 块（⌈96400000/1048576⌉，完成态 x = y，D107）",
              m is not None and (m.group(1), m.group(2)) == ("92", "92"),
              meta3[:80])
        body3 = grid_body(s)
        greens = sum(r.count(DONE) for r in body3)
        check("H2 网格全 🟩（92 块已下载）且无 🟨/⬜",
              greens == 92 and not any(PARTIAL in r or EMPTY in r for r in body3),
              f"greens={greens}")
        s.send(b"\x1b", 0.4)
    finally:
        s.close()

    print(f"\n总计: {'全部通过' if BAD == 0 else f'{BAD} 项失败'}")
    sys.exit(1 if BAD else 0)


if __name__ == "__main__":
    main()
