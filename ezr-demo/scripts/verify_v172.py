#!/usr/bin/env python3
"""v1.72 轮 PTY 验证（specifier 会话直接落地轮）：

HTTP 任务 Cookies 多行输入盒（phase-01 v1.60/FR-01-120/D111–D117；ezr-demo 同构，
产品端 ezr 实现归下一 coder 轮）：

A. 添加框几何（D111/D112）：74×18；Cookies 盒 = 代理之后末位，外框 5 行（边框
   标题 2 + 可视内容 3）、wrap、空内容无垂直滚动条；按钮行 [ 立即下载 ] [ 仅添加 ]
   [ 取消 ]（渲染 idx 8/9/10）。
B. Cookies 编辑（D113）：Tab×7 聚焦 Cookies 盒；键入 + ALT+ENTER 换行两行；
   bracketed paste 4 行自动分行 → 视口跟随末行（首行滚出可视、末行可见）+
   垂直滚动条出现；Esc 关闭。
C. 值语义与修改框预填（D113/D114/D115）：Cookies 两行 + Enter（盒内 Enter =
   确认对话框）→ 任务创建；按 m 打开修改框 74×16，Cookies 盒预填 joined 单串
   "k1=v1; k2=v2"；修改框按钮 [ 确定 ] [ 取消 ]（idx 6/7）在位；点击取消关窗。

※ 盒内容提取在原始网格空间定位框列（CONT 过滤串与原始列在 CJK 行错位——
  v1.64 同源的显示伪象族，沿 verify_v170 口径）。

用法：python3 scripts/verify_v172.py [program]
（默认 target/release 构建，缺失时回退 bin/ 随包预编译副本，与 verify_v170.py 同口径）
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

ROWS, COLS = 44, 120

BAD = 0


def check(name, cond, detail=""):
    global BAD
    BAD += not cond
    print(f"  [{'PASS' if cond else 'FAIL'}] {name}" + (f" —— {detail}" if detail and not cond else ""))


src = open('scripts/check_popup_integrity.py').read().replace(
    'if __name__ == "__main__":\n    main()', '')
mod = types.ModuleType('cpi')
exec(compile(src, 'cpi', 'exec'), mod.__dict__)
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

    def raw_rows(self):
        return ["".join(self.term.grid[y]) for y in range(ROWS)]

    def screen(self):
        return "\n".join(self.rows())

    def click(self, x, y, wait=0.4):
        self.send(f"\x1b[<0;{x + 1};{y + 1}M".encode(), 0.08)
        self.send(f"\x1b[<0;{x + 1};{y + 1}m".encode(), wait)

    def close(self):
        try:
            os.kill(self.pid, 9)
            os.waitpid(self.pid, 0)
        except ChildProcessError:
            pass


def proj(row):
    seq = [(x, c) for x, c in enumerate(row) if c != CONT]
    return "".join(c for _, c in seq), seq


def locate_box(raw_rows, title):
    """原始网格空间定位标题框 → (xl, yt, xr)；找不到返回 None。"""
    for y, r in enumerate(raw_rows):
        txt, seq = proj(r)
        i = txt.find(title)
        if i < 0:
            continue
        col = seq[i][0]
        xl = next((x for x in range(col, -1, -1) if r[x] == "╭"), None)
        if xl is None:
            continue
        xr = next((x for x in range(len(r) - 1, col, -1) if r[x] == "╮"), None)
        if xr is None:
            continue
        return xl, y, xr
    return None


def box_rows(s, title):
    """Cookies/trackers 盒内容行（框列内、CONT 过滤）：失败返回 None。"""
    raw = s.raw_rows()
    pos = locate_box(raw, title)
    if pos is None:
        return None
    xl, yt, xr = pos
    yb = None
    for y in range(yt + 1, ROWS):
        if raw[y][xl] == "╰":
            yb = y
            break
    if yb is None:
        return None
    body = ["".join(c for c in raw[y][xl + 1:xr] if c != CONT) for y in range(yt + 1, yb)]
    border = [(y, "".join(raw[y][xl:xr + 1])) for y in range(yt, yb + 1)]
    return body, border, (xl, yt, xr, yb)


def find_button(s, label):
    raw = s.raw_rows()
    for y, r in enumerate(raw):
        txt, seq = proj(r)
        needle = f"[ {label} ]"
        i = txt.find(needle)
        if i >= 0:
            center = min(i + len(needle) // 2, len(seq) - 1)
            return (seq[center][0], y)
    return None


def goto(s, key, up=False):
    keys = [b"\x1b[A", b"\x1b[B"] if up else [b"\x1b[B", b"\x1b[A"]
    for k in keys:
        for _ in range(25):
            if any("▌ " in r and key in r for r in s.rows()):
                return True
            s.send(k, 0.08)
    return any("▌ " in r and key in r for r in s.rows())


def open_add_dialog(s, url):
    s.send(b"a", 0.5)
    s.send(url.encode(), 0.2)
    s.send(b"\r", 0.8)


def main():
    _here = os.path.dirname(os.path.abspath(__file__))
    _build = os.path.join(_here, "..", "target", "release", "ezr-tui-demo")
    _fallback = os.path.join(_here, "..", "bin", "ezr-tui-demo")
    default_prog = _build if os.path.exists(_build) else _fallback
    program = sys.argv[1] if len(sys.argv) > 1 else default_prog

    s = Session(program)
    try:
        s.rd(1.5)

        print("== A. 添加框几何与 Cookies 盒（74×18，FR-01-120/D111/D112） ==")
        open_add_dialog(s, "http://fixture.local/v172-a.bin")
        scr = s.screen()
        check("A1 添加任务：HTTP(S) 对话框打开", "添加任务：HTTP(S)" in scr)
        got = box_rows(s, " Cookies ")
        check("A2 Cookies 盒标题渲染", got is not None)
        if got:
            body, border, (xl, yt, xr, yb) = got
            check("A3 Cookies 盒外框 5 行（边框标题 2 + 可视内容 3，D112）",
                  (yb - yt + 1) == 5, f"外框 {yb - yt + 1} 行")
            check("A4 可视内容 3 行", len(body) == 3, f"{len(body)} 行")
            track = [b for _, b in border]
            check("A5 空内容无垂直滚动条（按需显示，D112）",
                  not any(("║" in b or "═" in b) and "╭" not in b and "╰" not in b
                          for b in track),
                  str(track))
        btns = [find_button(s, t) for t in ("立即下载", "仅添加", "取消")]
        check("A6 按钮行三钮渲染在位（idx 8/9/10 顺延，D111）", all(btns), str(btns))
        check("A7 对话框标题不含「74×13 旧按钮序」残留断言（冒烟）", "Cookies" in scr)

        print("== B. Cookies 编辑（D113） ==")
        for _ in range(7):
            s.send(b"\t", 0.08)
        s.send(b"k1=v1", 0.2)
        s.send(b"\x1b\r", 0.3)  # ALT+ENTER 换行
        s.send(b"k2=v2", 0.2)
        got = box_rows(s, " Cookies ")
        body = got[0] if got else []
        check("B1 Tab×7 聚焦 Cookies 盒 + 键入落盒", any("k1=v1" in r for r in body), str(body))
        check("B2 ALT+ENTER 换行生效（两行分置，D113）",
              any("k1=v1" in r for r in body) and any("k2=v2" in r for r in body), str(body))
        # 粘贴 4 行：自动分行 + 视口跟随末行（首行滚出可视）+ 垂直滚动条出现
        s.send(b"\x1b[200~a=1\nb=2\nc=3\nd=4\x1b[201~", 0.5)
        got = box_rows(s, " Cookies ")
        if got:
            body, border, (xl, yt, xr, yb) = got
            check("B3 粘贴多行自动分行 + 视口跟随末行（a=1 滚出、d=4 可见，D113）",
                  any("d=4" in r for r in body) and not any("a=1" in r for r in body),
                  str(body))
            track = "".join(raw[y][xr] for y in range(yt + 1, yb)
                            for raw in [s.raw_rows()])
            check("B4 垂直滚动条出现（内容可视行 > 3，D112）",
                  ("║" in track or "═" in track or "▼" in track or "▲" in track), repr(track))
        else:
            check("B3 粘贴多行自动分行（盒丢失）", False)
            check("B4 垂直滚动条出现（盒丢失）", False)
        s.send(b"\x1b", 0.5)  # Esc 关闭
        check("B5 Esc 关闭对话框", "添加任务：HTTP(S)" not in s.screen())

        print("== C. 值语义与修改框预填（D113/D114/D115） ==")
        open_add_dialog(s, "http://fixture.local/v172-ck.bin")
        for _ in range(7):
            s.send(b"\t", 0.08)
        s.send(b"k1=v1", 0.2)
        s.send(b"\x1b\r", 0.3)
        s.send(b"k2=v2", 0.2)
        s.send(b"\r", 0.8)  # Enter 在 Cookies 盒 = 确认对话框（D113）
        scr = s.screen()
        check("C1 Cookies 盒内 Enter = 确认（对话框关闭，D113）",
              "添加任务：HTTP(S)" not in scr)
        check("C2 任务创建且选中（v172-ck.bin）", goto(s, "v172-ck.bin", up=True))
        s.send(b"m", 0.8)
        scr = s.screen()
        check("C3 修改任务：HTTP(S) 对话框打开", "修改任务：HTTP(S)" in scr)
        got = box_rows(s, " Cookies ")
        body = got[0] if got else []
        check("C4 修改框 Cookies 盒预填 joined 单串（k1=v1; k2=v2，D115）",
              any("k1=v1; k2=v2" in r for r in body), str(body))
        btns = [find_button(s, t) for t in ("确定", "取消")]
        check("C5 修改框按钮 [ 确定 ] [ 取消 ] 渲染在位（idx 6/7 顺延，D111）",
              all(btns), str(btns))
        if btns[1]:
            s.click(*btns[1], 0.6)
            check("C6 修改框点击 [ 取消 ] = 关窗", "修改任务：HTTP(S)" not in s.screen())
        else:
            check("C6 修改框点击 [ 取消 ] = 关窗（按钮缺失）", False)

        print()
        if BAD == 0:
            print("== v1.72 PTY 验证：全部通过 ==")
        else:
            print(f"== v1.72 PTY 验证：{BAD} 项失败 ==")
        sys.exit(1 if BAD else 0)
    finally:
        s.close()


if __name__ == "__main__":
    main()
