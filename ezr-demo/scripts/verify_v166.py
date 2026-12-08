#!/usr/bin/env python3
"""v1.66 轮 PTY 验证（pieces 分块显示轮，specifier 会话直接落地；v1.67/D105
块大小改判适配轮 20261208——元信息块大小断言 12 KiB → fmt(min_split) = 1.00 MiB，
其余四态网格行为判据不变）：

A. 下载中 HTTP pieces 弹窗：元信息 = 块大小 1.00 MiB（D104 v1.5/D105②）+ 计数「块」+
   网格四态 🟩🟦🟨⬜ 同屏可观察（D103）+ 图例四色
B. 弹窗为纯派生视图（D102）：关闭重开内容幂等 + 元信息行无「动态分段」口径
C. 暂停后 🟦 消失（🟨/🟩/⬜ 保留，D103 暂停臂）
D. 恢复后 🟦 回归（先删两个下载中任务释放槽位——demo 开机 5 槽满载）
E. 重启续传形态（demo 启动即模拟 sidecar 恢复）：暂停任务网格
   🟩/🟨/⬜ 正确重现且无 🟦（D103 重启臂）
F. BT pieces 块大小 256 KB 口径不变（BT 臂零接触）

用法：python3 scripts/verify_v166.py [program]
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

ROWS, COLS = 44, 120
BAD = 0
SEL_MARK = "\u258c"
PAUSED_BADGE = "\u5df2\u6682\u505c"
DL_BADGE = "\u4e0b\u8f7d\u4e2d"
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
        if os.environ.get("VERIFY_DEBUG"):
            mark = [r.encode("unicode_escape").decode()[:64] for r in s.rows() if SEL_MARK in r]
            print(f"    [dbg {i}] {mark}")
        s.send(key, wait)
    if os.environ.get("VERIFY_DEBUG"):
        for r in s.rows():
            if r.strip():
                print("    [tail] " + r.encode("unicode_escape").decode()[:100])
    return False


def scroll_both(s, frag, steps=16):
    """双向扫描选中 frag 行（v170 goto 同构：目标可能在光标任一侧，
    单向扫描永不收敛时反向补扫；删除序列后光标落在已删项原位置，
    剩余目标常在上方）。"""
    for k in (b"\x1b[B", b"\x1b[A"):
        for _ in range(steps):
            if selected_row_has(s.screen(), frag):
                return True
            s.send(k, 0.08)
    return selected_row_has(s.screen(), frag)


def legend_of(s):
    return next((r for r in s.rows() if LEGEND_D in r and LEGEND_P in r), "")


def grid_active_seen(s):
    lg = legend_of(s)
    return any("\U0001F7E6" in r and r != lg for r in s.rows())


def main():
    _here = os.path.dirname(os.path.abspath(__file__))
    _build = os.path.join(_here, "..", "target", "release", "ezr-tui-demo")
    _fallback = os.path.join(_here, "..", "bin", "ezr-tui-demo")
    default_prog = _build if os.path.exists(_build) else _fallback
    program = sys.argv[1] if len(sys.argv) > 1 else default_prog

    s = Session(program)
    try:
        s.rd(1.6)

        print("== A. 下载中 HTTP 弹窗（块大小 12 KiB + 四态网格） ==")
        check("A0 ubuntu 下载中任务在列", "ubuntu-24.04.2-desktop-amd64.iso" in s.screen())
        s.send(b"P", 0.7)
        scr = s.screen()
        check("A1 弹窗打开（分块状态）", "分块状态" in scr)
        check("A2 元信息 = 块大小 1.00 MiB（fmt(min_split) 二进制标签，D104 v1.5/D105②）",
              "块大小 1.00 MiB" in scr)
        check("A3 计数单位「块」（x/y 块 · 并发 N）", "块 · 并发 " in scr)
        meta_line = next((r for r in s.rows() if "块大小 1.00 MiB" in r), "")
        check("A4 元信息行无「动态分段」口径（v1.65 口径在弹窗面退役，D104；详情 D83 行不属弹窗面）",
              meta_line != "" and "动态分段" not in meta_line, meta_line[:80])
        check("A5 图例四色（🟩 已下载 🟦 正在下载 🟨 部分下载 ⬜ 未下载）",
              "已下载" in scr and LEGEND_D in scr and LEGEND_P in scr and "未下载" in scr)
        lg = legend_of(s)
        body = [r for r in s.rows() if r != lg]
        check("A6 网格含 🟩 已下载块（前沿上方）", any("\U0001F7E9" in r for r in body))
        check("A7 网格含 🟦 在传块（下载中）", any("\U0001F7E6" in r for r in body))
        print("       （A8 观察：下载中视口 🟩={} 🟦={} 🟨={} ⬜={}——🟨/⬜ 在下载中视口属瞬态/未领远区，"
              "稳定态由 C2/C4（暂停臂）与 E4/E5（重启续传臂）确定性验证；单元测试四态全覆盖）".format(
            any("\U0001F7E9" in r for r in body), any("\U0001F7E6" in r for r in body),
            any("\U0001F7E8" in r for r in body), any("\u2B1C" in r for r in body)))

        print("== B. 纯派生幂等（D102） ==")
        first_rows = [r for r in body if "\U0001F7E9" in r][:2]
        s.send(b"\x1b", 0.4)
        s.send(b"P", 0.7)
        scr2 = s.screen()
        lg2 = legend_of(s)
        body2 = [r for r in s.rows() if r != lg2]
        check("B1 重开弹窗元信息再次在位", "块大小 1.00 MiB" in scr2)
        first_rows2 = [r for r in body2 if "\U0001F7E9" in r][:2]
        check("B2 网格首行形态幂等（同任务同快照派生一致）", first_rows == first_rows2,
              f"{first_rows[:1]} vs {first_rows2[:1]}")
        s.send(b"\x1b", 0.4)

        print("== C. 暂停臂（🟦 消失） ==")
        s.send(b" ", 0.6)
        s.send(b"P", 0.7)
        lg3 = legend_of(s)
        body3 = [r for r in s.rows() if r != lg3]
        check("C1 暂停后网格无 🟦（D103 暂停臂）", not any("\U0001F7E6" in r for r in body3))
        check("C2 暂停后网格含 🟨 部分下载块", any("\U0001F7E8" in r for r in body3))
        check("C3 暂停后网格含 🟩 已下载块", any("\U0001F7E9" in r for r in body3))
        check("C4 暂停后网格含 ⬜ 未下载块（未领区间在暂停态显形）", any("\u2B1C" in r for r in body3))
        s.send(b"\x1b", 0.4)

        print("== D. 恢复臂（🟦 回归；先清空槽位竞争者） ==")
        # v1.71 修复（D1 恢复臂确定性重构）：MAX_DOWNLOAD_SLOTS=5，开机后 sim
        # 自动重试/校验完成使 win11/gpt4all/sintel/feed-pack 也占槽，加上等待
        # 任务瓜分（C 组暂停 ubuntu 释放的槽），ubuntu 恢复时恒 5/5 满载排队、
        # 网格永无 🟦。改为删除 ubuntu/blender 之外的全部任务（等待任务与下载
        # 中任务一并清除，消除瓜分与回流；保留 sintel（BT，F 组零接触载体）。
        # 删除后占用 = sintel 1/5，ubuntu 恢复立即获槽晋级。
        for _nm in [
            "rust-toolchain-nightly.tar.zst",
            "imagenet-mini-dataset.zip",
            "tensorflow-cuda-12.8.whl",
            "win11-24h2-x64.iso",
            "gpt4all-models-bundle.bin",
            "media-assets-2026-pack.zip",
            "llama3-8b-instruct-q4_k_m.gguf",
        ]:
            got = scroll_both(s, _nm)
            check(f"D0 删除槽位竞争者（{_nm.split('.')[0]}）", got)
            s.send(b"d", 0.4)
            s.send(b"\r", 0.5)
            s.rd(0.8)
        for _ in range(16):
            s.send(b"\x1b[A", 0.12)
        got = scroll_until(s, lambda t: selected_row_has(t, "ubuntu-24.04.2"), b"\x1b[B", 8)
        check("D0b 选中回 ubuntu（光标行锚定）", got)
        check("D0c ubuntu 行呈已暂停",
              any("ubuntu-24.04.2" in r and PAUSED_BADGE in r for r in s.rows()))
        s.send(b" ", 0.6)
        ok_d = False
        for _ in range(24):
            s.rd(0.45)
            s.send(b"P", 0.35)
            if grid_active_seen(s):
                ok_d = True
                s.send(b"\x1b", 0.25)
                break
            s.send(b"\x1b", 0.2)
        check("D1 恢复后网格 🟦 回归（获槽启动延迟轮询 ≤12s）", ok_d)
        if not ok_d:
            s.send(b"\x1b", 0.3)

        print("== E. 重启续传形态（sidecar 恢复：blender 暂停任务） ==")
        for _ in range(16):
            s.send(b"\x1b[A", 0.12)
        s.rd(0.3)
        got = scroll_until(s, lambda t: selected_row_has(t, "blender-4.5"), b"\x1b[B", 24)
        check("E0 选中 blender（光标行锚定）", got)
        check("E0b blender 行呈已暂停", any("blender-4.5" in r and PAUSED_BADGE in r for r in s.rows()))
        s.send(b"P", 0.7)
        scr5 = s.screen()
        check("E1 元信息含 1.00 MiB（ASCII 锚）", "1.00 MiB" in scr5)
        lg5 = legend_of(s)
        body5 = [r for r in s.rows() if r != lg5]
        check("E2 网格无 🟦（暂停态，重启续传窗口）", not any("\U0001F7E6" in r for r in body5))
        check("E3 已提交前缀 🟩 正确重现（sidecar 段游标恢复，D103）",
              any("\U0001F7E9" in r for r in body5))
        check("E4 部分下载 🟨 正确重现", any("\U0001F7E8" in r for r in body5))
        check("E5 未下载 ⬜ 正确重现", any("\u2B1C" in r for r in body5))
        s.send(b"\x1b", 0.4)

        print("== F. BT pieces 零接触（块大小 256 KB；sintel = BT，D 组保留） ==")
        for _ in range(16):
            s.send(b"\x1b[A", 0.12)
        s.rd(0.3)
        got = scroll_both(s, "sintel-4k-2160p-x265")
        check("F0 选中 sintel（BT 下载中）", got)
        s.send(b"P", 0.7)
        scr6 = s.screen()
        check("F1 BT 弹窗块大小 256 KB 口径不变", "256 KB" in scr6)
        s.send(b"\x1b", 0.4)
    finally:
        s.close()

    print(f"\n总计: {'全部通过' if BAD == 0 else f'{BAD} 项失败'}")
    sys.exit(1 if BAD else 0)


if __name__ == "__main__":
    main()
