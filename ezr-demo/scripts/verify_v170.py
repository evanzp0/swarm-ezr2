#!/usr/bin/env python3
"""v1.70 轮 PTY 验证（specifier 会话直接落地轮）：

A. LT 零速 dash（FR-02-38 v1.23/D108）：下载任务显示速度为 0 B/s → LT '-'
   （不再 '--:--'/巨大预估时长）；正常速度 LT 仍为时长（回归基线）。
   观察窗 = 暂停全部下载任务腾空槽位 → 恢复目标任务：排队晋级后全部连接
   先进入拨号（Connecting）阶段，speed 恒 0.0 直到首个带进度的速度 tick
   （窗口 0.2–1.2s，紧轮询 + 至多 3 轮重试）；BT 臂（sintel）与 HTTP 臂
   （ubuntu）两窗。
B. 修改 BT 对话框文件树「下载进度」列（FR-02-03 v1.17/D109；v1.71/D109③⑤ 改判）：树行行尾
   百分比（列值 = 真实 done piece 分布——done piece ∩ 文件字节范围几何交集；目录行选中集
   聚合；磁盘态；添加框不渲染）。
   ※ 提取须在原始网格空间定位框列——CONT 过滤串与原始列在行内 CJK 存在时
   错位（v1.64 ttp] 同源的显示伪象族）。
C. BT 修改框按钮映射修复（D110）：点击 [ 取消 ] = 关窗无操作；
   点击 [ 确定 ] = 确认链生效（toast「BT 任务已更新」）。
   —— v1.53 按顺序下载/限速两字段顺延后旧映射 6·7 / 8·9·10 漂移修复。
D. HTTP 修改框同病排查（D110 排查组）：渲染 5·6 ↔ 激活 5·6 同源，
   点击 [ 取消 ] 正常关窗（无同病）。

用法：python3 scripts/verify_v170.py [program]
（默认 target/release 构建，缺失时回退 bin/ 随包预编译副本，与 verify_v153.py 同口径）
"""
import os
import pty
import re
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
        # CONT 过滤串（显示文本空间）
        return ["".join(c for c in self.term.grid[y] if c != CONT) for y in range(ROWS)]

    def raw_rows(self):
        # 原始网格（含 CONT 占位，列 = 真实终端列）
        return ["".join(self.term.grid[y]) for y in range(ROWS)]

    def screen(self):
        return "\n".join(self.rows())

    def click(self, x, y, wait=0.4):
        # SGR 鼠标：按下 + 抬起（列/行 1-based；x = 原始网格列）
        self.send(f"\x1b[<0;{x + 1};{y + 1}M".encode(), 0.08)
        self.send(f"\x1b[<0;{x + 1};{y + 1}m".encode(), wait)

    def close(self):
        try:
            os.kill(self.pid, 9)
            os.waitpid(self.pid, 0)
        except ChildProcessError:
            pass


def proj(row):
    """原始行 → (无 CONT 文本, 原始列映射表)。"""
    seq = [(x, c) for x, c in enumerate(row) if c != CONT]
    return "".join(c for _, c in seq), seq


def locate_box(raw_rows, title):
    """在原始网格空间定位标题框，返回 (xl, yt, xr)；找不到返回 None。"""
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


def item_l3(rows, name, badge):
    """任务条目行 3（速度/LT 行）：名称+协议徽标行（行 1）下方 2 行。"""
    for i, r in enumerate(rows):
        if name in r and badge in r:
            return rows[min(i + 2, ROWS - 1)]
    return ""


def poll_until(s, pred, timeout, step=0.03):
    """连续读取屏幕直到谓词成立（谓词无参，自取屏幕）；超时返回最后状态。"""
    end = time.time() + timeout
    ok = False
    while time.time() < end:
        ok = pred()
        if ok:
            return True
        s.rd(step)
    return pred()


def lt_value(l3):
    """行 3 的 LT 项值（LT 为列表行末项，值后即面板边框/空白）。"""
    m = re.search(r" LT (\S+)", l3)
    return m.group(1) if m else None


def zero_speed_l3(s, name, badge):
    """零速窗谓词：行 3 = ↓ 0 B/s 且 LT 项值恰为 '-'（D108 dash 臂）。
    ※ l3 为整屏行（含右侧详情面板边框与内容），不能 endswith 判定。"""
    l3 = item_l3(s.rows(), name, badge)
    return "↓ 0 B/s" in l3 and lt_value(l3) == "-"


def tree_rows_in_box(s, title):
    """提取标题框内部行（原始网格空间定位框列，CONT 过滤拼回文本）。"""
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
    return ["".join(c for c in raw[y][xl + 1:xr] if c != CONT) for y in range(yt + 1, yb)]


def find_button(s, label):
    """按钮中心（原始网格列）：渲染文本 [ label ] 全 1 列字符 + CJK 2 列。"""
    raw = s.raw_rows()
    for y, r in enumerate(raw):
        txt, seq = proj(r)
        needle = f"[ {label} ]"
        i = txt.find(needle)
        if i >= 0:
            # 中心字符的原始列 = seq 映射；label 含 CJK 时按显示列取中
            center = i + len(needle) // 2
            center = min(center, len(seq) - 1)
            return (seq[center][0], y)
    return None


def main():
    _here = os.path.dirname(os.path.abspath(__file__))
    _build = os.path.join(_here, "..", "target", "release", "ezr-tui-demo")
    _fallback = os.path.join(_here, "..", "bin", "ezr-tui-demo")
    default_prog = _build if os.path.exists(_build) else _fallback
    program = sys.argv[1] if len(sys.argv) > 1 else default_prog

    # 添加 BT 对话框入口 fixture（BⅡ 无进度列臂）
    with open("/tmp/v170-fixture.torrent", "wb") as f:
        f.write(b"d4:infod6:lengthi1eee")

    s = Session(program)
    try:
        s.rd(1.5)

        def goto(key, up=False):
            # 双向扫描：先按指定方向，未果反向（页签过滤视图中目标可能在
            # 光标任一侧；从末项向下找上邻项永不收敛）
            keys = [b"\x1b[A", b"\x1b[B"] if up else [b"\x1b[B", b"\x1b[A"]
            for k in keys:
                for _ in range(20):
                    if any("▌ " in r and key in r for r in s.rows()):
                        return True
                    s.send(k, 0.08)
            return any("▌ " in r and key in r for r in s.rows())

        print("== A. LT 显示（FR-02-38 v1.23/D108） ==")
        # 初始视口含 ubuntu（index 0）
        l3 = item_l3(s.rows(), "ubuntu-24.04.2", "[HTTPS]")
        check("A1 HTTP 下载臂正常速度 LT 显示时长（回归基线）",
              re.search(r" LT \d", l3) is not None, l3[:100])
        check("A2 光标移至 sintel（BT 下载任务）", goto("sintel-4k-2160p-x265"))
        l3 = item_l3(s.rows(), "sintel-4k-2160p-x265", "[BT]")
        check("A3 BT 下载臂正常速度 LT 显示时长（回归基线）",
              re.search(r" LT \d", l3) is not None, l3[:100])

        # 零速观察窗 = 暂停全部下载任务腾空槽位 → 恢复目标任务（排队晋级 →
        # 全连接拨号 → speed 恒 0.0）；槽位被占时恢复任务饿死在队列（排除法）
        def pause_downloading(key, up=False):
            if goto(key, up=up):
                cur = next((r for r in s.rows() if "▌ " in r and key in r), "")
                if "[下载中]" in cur:
                    s.send(b" ", 0.5)

        for key in ("sintel-4k", "ubuntu-24.04.2", "media-assets", "llama3-8b",
                    "feed-pack-24m"):
            pause_downloading(key, up=key != "sintel-4k")
        # 恢复 sintel：队列前位（rust/imagenet/tensorflow）吃满 3 槽后 sintel
        # 拿到第 4 槽（5 槽 − win11 重试可能占 1）
        check("A4 sintel 恢复进入等待队列", goto("sintel-4k") is True)
        s.send(b" ", 0.6)
        caught = poll_until(s, lambda: zero_speed_l3(s, "sintel-4k-2160p-x265", "[BT]"),
                            12, 0.03)
        if not caught:
            # 槽位竞态兜底：再暂停/恢复一轮（此时队列为空，sintel 独占）
            s.send(b" ", 0.5)
            s.send(b" ", 0.6)
            caught = poll_until(s, lambda: zero_speed_l3(s, "sintel-4k-2160p-x265", "[BT]"),
                                10, 0.03)
        l3 = item_l3(s.rows(), "sintel-4k-2160p-x265", "[BT]")
        check("A5 BT 下载中零速 → LT '-'（D108，拨号窗捕获）",
              caught and "↓ 0 B/s" in l3 and lt_value(l3) == "-",
              l3[:100] or "（两轮未捕获零速窗）")
        check("A6 零速行不再显示 '--:--'", "--:--" not in l3, l3[:100])
        back = poll_until(
            s,
            lambda: re.search(r" LT \d",
                              item_l3(s.rows(), "sintel-4k-2160p-x265", "[BT]")) is not None,
            15)
        check("A7 速度恢复后 LT 回时长（dash 臂不粘滞）", back)

        # HTTP 臂：暂停 sintel 腾槽 → 恢复 ubuntu（队列已空，独占槽位）
        check("A8 sintel 暂停腾槽", goto("sintel-4k") and True)
        s.send(b" ", 0.5)
        check("A9 ubuntu 恢复", goto("ubuntu-24.04.2", up=True))
        s.send(b" ", 0.6)
        caught = poll_until(s, lambda: zero_speed_l3(s, "ubuntu-24.04.2", "[HTTPS]"),
                            12, 0.03)
        if not caught:
            s.send(b" ", 0.5)
            s.send(b" ", 0.6)
            caught = poll_until(s, lambda: zero_speed_l3(s, "ubuntu-24.04.2", "[HTTPS]"),
                                10, 0.03)
        l3 = item_l3(s.rows(), "ubuntu-24.04.2", "[HTTPS]")
        check("A10 HTTP 下载中零速 → LT '-'（D108 两臂同口径）",
              caught and "↓ 0 B/s" in l3 and lt_value(l3) == "-",
              l3[:100] or "（两轮未捕获零速窗）")
        check("A11 零速行不再显示 '--:--'（HTTP 臂）", "--:--" not in l3, l3[:100])

        print("== B. 修改 BT 对话框「下载进度」列（FR-02-03 v1.17/D109） ==")
        check("B1 光标移至 sintel", goto("sintel-4k-2160p-x265"))
        s.send(b"m", 0.7)
        scr = s.screen()
        check("B2 修改任务：BT 对话框打开", "修改任务：BT" in scr)
        tree = tree_rows_in_box(s, "选择下载文件")
        vis = [t for t in (tree or []) if t.strip()]
        check("B3 文件树框在位且非空", len(vis) > 0, f"rows={len(vis)}")
        if vis:
            pct_rows = [t for t in vis if t.rstrip().endswith("%")]
            check("B4 可见树行行尾 = 下载进度百分比（右对齐）",
                  len(pct_rows) == len(vis) and len(vis) > 0,
                  f"vis={len(vis)} pct={len(pct_rows)} | " +
                  "|".join(t.strip()[-16:] for t in vis))
            check("B5 存在 100.0% 行（done 前缀覆盖满文件臂）",
                  any("100.0%" in t for t in vis),
                  "|".join(t.strip()[-16:] for t in vis))
            check("B6 存在非 100.0% 行（piece 交集边界可见）",
                  any(not t.rstrip().endswith("100.0%") for t in vis),
                  "|".join(t.strip()[-16:] for t in vis))
            check("B7 勾选列仍在位（[x]/[ ]/[-]）",
                  any(("[x]" in t or "[ ]" in t or "[-]" in t) for t in vis))
        s.send(b"\x1b", 0.4)

        print("== BⅡ. 添加 BT 对话框无进度列（D109①） ==")
        s.send(b"a", 0.6)
        s.send(b"/tmp/v170-fixture.torrent", 0.5)
        s.send(b"\r", 0.7)
        scr = s.screen()
        check("B8 添加任务：BT 对话框打开", "添加任务：BT" in scr)
        tree = tree_rows_in_box(s, "选择下载文件")
        vis = [t for t in (tree or []) if t.strip()]
        check("B9 添加对话框文件树在位", len(vis) > 0, f"rows={len(vis)}")
        check("B10 添加对话框树行无进度列（无 %，D109①）",
              vis and all("%" not in t for t in vis),
              "|".join(t.strip()[-16:] for t in vis))
        check("B11 勾选列仍在位", any("[x]" in t or "[ ]" in t for t in vis))
        s.send(b"\x1b", 0.4)

        def click_button(label, wait=0.8):
            pos = find_button(s, label)
            if pos is None:
                return False, "未找到按钮"
            s.click(*pos, wait=wait)
            return True, ""

        print("== C. BT 修改框按钮映射（D110） ==")
        check("C1 光标移至 sintel", goto("sintel-4k-2160p-x265"))
        s.send(b"m", 0.7)
        scr = s.screen()
        check("C2 修改任务：BT 对话框打开", "修改任务：BT" in scr)
        ok, why = click_button("取消", 0.6)
        check("C3 [ 取消 ] 按钮渲染在位", ok, why)
        scr = s.screen()
        check("C4 点击 [ 取消 ] = 关窗无操作（D110 修复）", "修改任务：BT" not in scr,
              next((r.strip()[:80] for r in s.rows() if "修改任务" in r), ""))
        s.send(b"m", 0.7)
        ok, why = click_button("确定", 1.0)
        scr = s.screen()
        check("C5 点击 [ 确定 ] = 确认链生效（toast「BT 任务已更新」，修复前误关窗）",
              ok and "BT 任务已更新" in scr,
              next((r.strip()[:80] for r in s.rows()
                    if "至少保留" in r or "协议" in r or "已更新" in r), why))
        check("C6 确认后对话框关闭", "修改任务：BT" not in scr,
              next((r.strip()[:80] for r in s.rows() if "修改任务" in r), ""))

        print("== D. HTTP 修改框同病排查（D110 排查组） ==")
        check("D1 光标移至 ubuntu", goto("ubuntu-24.04.2", up=True))
        s.send(b"m", 0.7)
        scr = s.screen()
        check("D2 修改任务：HTTP(S) 对话框打开", "修改任务：HTTP(S)" in scr)
        ok, why = click_button("取消", 0.6)
        check("D3 [ 取消 ] 按钮渲染在位", ok, why)
        scr = s.screen()
        check("D4 HTTP 修改框点击 [ 取消 ] = 关窗（映射 5·6 同源，无同病）",
              "修改任务：HTTP(S)" not in scr,
              next((r.strip()[:80] for r in s.rows() if "修改任务" in r), ""))

        print()
        if BAD == 0:
            print("== v1.70 PTY 验证：全部通过 ==")
        else:
            print(f"== v1.70 PTY 验证：{BAD} 项失败 ==")
        sys.exit(1 if BAD else 0)
    finally:
        s.close()


if __name__ == "__main__":
    main()
