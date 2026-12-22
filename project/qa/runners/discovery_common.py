#!/usr/bin/env python3
"""discovery_common.py — qa/14/15/16/18 四套件共享助手（runner 臂专项轮 20261222）。

四套件（suite_dht / suite_pex_lsd / suite_bep10_fast / suite_trackers_discovery）
共用：BT 任务添加、并发连接面板旗标读取（含发现旗标 X/H/L 的扩集正则）、
trackers 窗口 sticky 三行读取、种子构造（含 private=1 注入）、扩展握手解析。

旗标集 = {D,d,U,u,O,I,K,?,X,H,L}（qBt 图例序，features/09 场景 18 期号 03）；
既有 suite_bt_engine._flags_of 的 [DdUuOI?K-]+ 正则是发现旗标轮之前的口径，
本模块按现行旗标集扩为 [DdUuOI?KXHL-]+（X=PeX / H=DHT / L=LSD）。
"""

from __future__ import annotations

import os
import re
import subprocess

from harness import EzrApp, Env, assert_in  # noqa: F401  re-export convenience

import hashlib

MKTORRENT = os.path.abspath(os.path.join(
    os.path.dirname(__file__), "..", "..", "ezr", "target", "debug", "ezr-mktorrent"))

FLAG_RE = re.compile(r"[DdUuOI?KXHL-]+")


# ---------------------------------------------------------------------------
# 并发连接面板
# ---------------------------------------------------------------------------

def conns_panel(app: EzrApp) -> str:
    rows = app.screen.display
    top = next((i for i, r in enumerate(rows) if "并发连接" in r), None)
    if top is None:
        return ""
    left = next((x for x in range(app.screen.columns)
                 if x < len(rows[top]) and rows[top][x] == "╭"), 64)
    return "\n".join(
        (row[left:] if len(row) > left else "").rstrip()
        for row in rows[top:top + 12])


def _flag_token(tok: str) -> bool:
    return bool(FLAG_RE.fullmatch(tok)) and tok != "-"


def flags_of(app: EzrApp, port: int) -> "str | None":
    """并发明细中地址含 :<port> 行的旗标 token（现行旗标集）。

    行形态：地址（127.0.0.1:<port> / [::1]:<port>）后随旗标列（v1.41 BT 八列，
    「标志」列紧跟地址）。地址后首个纯旗标 token 即旗标（客户端名含数字/字母
    不入旗标字符集，天然排除）。"""
    for line in conns_panel(app).splitlines():
        m = re.search(rf"[:/]{port}(?!\d)", line)
        if not m:
            continue
        after = re.sub(r"[─-╿]", " ", line[m.end():])
        for tok in after.split():
            if _flag_token(tok):
                return tok
        return ""
    return None


def all_flags(app: EzrApp) -> "list[str]":
    out = []
    for line in conns_panel(app).splitlines():
        for tok in re.sub(r"[─-╿]", " ", line).split():
            if _flag_token(tok):
                out.append(tok)
    return out


def conn_rows(app: EzrApp) -> "list[str]":
    """并发明细数据行（非表头、非空）。

    地址列渲染为掩码形态 `127.*.1/<port>`（本地隐私显示）或完整
    `<ip>:<port>` / `[::1]:<port>`——两形态都要识别。"""
    out = []
    for line in conns_panel(app).splitlines():
        s = line.strip()
        if not s or "并发连接" in s or ("地址" in s and "客户端" in s):
            continue
        if re.search(r"(\d+\.\d+\.\d+\.\d+|\[::1\]|127\.\*\.1)[:/]\d+", s):
            out.append(s)
    return out


def wait_flags(app: EzrApp, port: int, predicate, timeout: float = 20.0) -> "str | None":
    """轮询并发面板直至 port 行旗标满足 predicate（有界正探针）。"""
    import time
    deadline = time.time() + timeout
    while time.time() < deadline:
        app.pump(0.3)
        f = flags_of(app, port)
        if f is not None and predicate(f):
            return f
        time.sleep(0.1)
    return None


# ---------------------------------------------------------------------------
# trackers 窗口
# ---------------------------------------------------------------------------

def cell(app: EzrApp, y: int, x: int) -> str:
    return app.screen.buffer[y][x].data or ""


def row_text(app: EzrApp, y: int, x0: int = 0, x1: "int | None" = None) -> str:
    x1 = app.screen.columns if x1 is None else x1
    return "".join(cell(app, y, x) for x in range(x0, x1)).rstrip()


def open_trackers(app: EzrApp) -> "tuple[int, int, int, int]":
    app.send("t")
    if not app.wait_for(" Trackers ", 4):
        app.send("esc")
        app.pump(0.3)
        app.send("t")
        assert app.wait_for(" Trackers ", 8), "t 应打开 trackers 窗口"
    ty = app.find_row(" Trackers ")
    assert ty is not None
    l = next(x for x in range(app.screen.columns) if cell(app, ty, x) == "╭")
    r = next(x for x in range(l + 1, app.screen.columns)
             if cell(app, ty, x) == "╮")
    by = next(y for y in range(ty + 1, app.screen.lines)
              if cell(app, y, l) == "╰")
    return ty, l, r, by


def tracker_rows(app: EzrApp, ty: int, l: int, r: int, by: int) -> "list[str]":
    out = []
    for y in range(ty + 1, by):
        s = row_text(app, y, l + 3, r - 2).strip()
        if s:
            out.append(s)
    return out


def popup_raw_tail(app: EzrApp) -> str:
    raw = app.raw_text()
    tail = raw[raw.rfind("Trackers"):] if "Trackers" in raw else ""
    tail = re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", tail)
    return tail.replace("︎", "")


def wait_row_state(app: EzrApp, url_frag: str, state: str,
                   timeout: float = 15.0) -> bool:
    import time
    deadline = time.time() + timeout
    while time.time() < deadline:
        app.pump(0.3)
        ty = app.find_row(" Trackers ")
        if ty is None:
            app.send("t")
            app.pump(0.4)
        flat = popup_raw_tail(app)
        if url_frag in flat and state in flat:
            app.send("esc")
            app.pump(0.3)
            return True
        try:
            app.send("esc")
            app.pump(0.3)
        except OSError:
            pass
        time.sleep(0.5)
    return False


# ---------------------------------------------------------------------------
# BT 任务与种子构造
# ---------------------------------------------------------------------------

def add_bt_task(app: EzrApp, torrent: str) -> None:
    assert app.wait_for("下载槽位", 12), "应用应启动就绪"
    app.send("a")
    assert app.wait_for("请输入命令或链接", 5), "命令窗口未打开"
    app.type_text(torrent)
    app.send("enter")
    assert app.wait_for("添加任务：BT", 6), "BT 对话框未打开"
    tab_to_button(app, "立即下载")
    app.send("enter")
    if not app.wait_for("已添加任务", 6):
        assert app.wait_for("下载中", 4) or app.wait_for("做种", 4) \
            or app.wait_for("已暂停", 2) or _tab_count_grew(app), \
            "任务未创建（toast 与任务态均未观测）"


def _tab_count_grew(app: EzrApp) -> bool:
    """页签计数长驻锚：任一页签出现非零计数（正在下载/已完成 (n)）。

    快速完成场景 toast 被「已完成 (1)」顶替——页签计数是建任务的长驻证据。"""
    import re
    text = app.text()
    return bool(re.search(r"正在下载 \([1-9]", text)
                or re.search(r"已完成 \([1-9]", text))


def tab_to_button(app: EzrApp, want: str, max_tabs: int = 16) -> None:
    buf = app.screen
    for _ in range(max_tabs):
        y, label = _focused_btn(app)
        if label and want in label:
            app.pump(0.1)
            return
        app.send("tab")
        app.pump(0.15)
    raise AssertionError(f"未能聚焦按钮 {want!r}")


def _focused_btn(app: EzrApp) -> "tuple[int, str] | tuple[None, None]":
    buf = app.screen._screen.buffer
    for y in range(0, app.screen.lines):
        line = "".join(buf[y][x].data or "" for x in range(10, app.screen.columns - 4))
        if "[ 立即下载 ]" in line or "[ 仅添加 ]" in line or "[ 取消 ]" in line \
                or "[ 确定 ]" in line:
            segs: "dict[str, list[int]]" = {}
            for x in range(10, app.screen.columns - 4):
                segs.setdefault(str(buf[y][x].bg), []).append(x)
            hl = segs.get("00cdcd")
            if hl:
                txt = "".join(buf[y][x].data or "" for x in range(hl[0], hl[-1] + 1))
                return y, txt.strip()
    return None, None


def mk_torrent(out: str, src: str, piece_len: int = 262144,
               announces: "list[str] | None" = None,
               private: bool = False) -> str:
    """ezr-mktorrent 产种；private=1 时经 info 字典重编码注入（btih 随 info 变，
    piece 哈希仍对原文件内容有效——BEP-3 语义完整）。"""
    os.makedirs(os.path.dirname(out), exist_ok=True)
    args = [MKTORRENT, "--out", out, "--piece-len", str(piece_len)]
    for a in announces or []:
        args += ["--announce", a]
    args.append(src)
    r = subprocess.run(args, capture_output=True, text=True)
    assert r.returncode == 0, f"mktorrent 失败: {r.stderr.strip()}"
    if private:
        data = open(out, "rb").read()
        i = data.find(b"4:infod")
        assert i >= 0
        start = i + len(b"4:info")
        depth, j = 0, start
        while j < len(data):
            c = data[j:j + 1]
            if c in (b"d", b"l"):
                depth += 1
                j += 1
            elif c == b"i":
                j = data.index(b"e", j) + 1
            elif c == b"e":
                depth -= 1
                j += 1
                if depth == 0:
                    break
            else:
                k = data.index(b":", j)
                j = k + 1 + int(data[j:k])
        from suite_magnet_task import _bdecode, _bencode
        info, _ = _bdecode(data[start:j])
        info[b"private"] = 1
        new_info = _bencode(info)
        open(out, "wb").write(data[:start] + new_info + data[j:])
    return out


def btih_of(torrent: str) -> str:
    from suite_magnet_task import raw_info_bytes
    return hashlib.sha1(raw_info_bytes(torrent)).hexdigest()


def make_payload(fixture_root: str, tag: str, names: "tuple[str, ...]" = ("p.bin",),
                 fsize: int = 512 * 1024) -> "dict":
    """payload 铺盘 + mktorrent 产种 + 裸 info 切片（v1）。"""
    from suite_magnet_task import raw_info_bytes
    pay = os.path.join(fixture_root, tag)
    lay = os.path.join(pay, "root")
    os.makedirs(lay, exist_ok=True)
    for n in names:
        with open(os.path.join(lay, n), "wb") as f:
            f.write(os.urandom(fsize))
    torrent = os.path.join(pay, "t.torrent")
    cmd = [MKTORRENT, "--out", torrent, "--piece-len", "262144"]
    cmd += [os.path.join(lay, n) for n in names]
    r = subprocess.run(cmd, capture_output=True, text=True)
    assert r.returncode == 0, f"mktorrent 失败: {r.stderr.strip()}"
    info = raw_info_bytes(torrent)
    return {"pay": pay, "lay": lay, "torrent": torrent, "info": info,
            "btih": hashlib.sha1(info).hexdigest(), "names": names,
            "fsize": fsize}


def disk_file(save_dir: str, name: str) -> "str | None":
    for base, _dirs, fnames in os.walk(save_dir):
        for fn in fnames:
            if fn == name:
                return os.path.join(base, fn)
    return None


def bt_done(save_dir: str, lay: str, names: "tuple[str, ...]") -> bool:
    for n in names:
        f = disk_file(save_dir, n)
        if f is None:
            return False
        if open(f, "rb").read() != open(os.path.join(lay, n), "rb").read():
            return False
    return True


def poll_for(seconds: float, fn) -> bool:
    import time
    deadline = time.time() + seconds
    while time.time() < deadline:
        if fn():
            return True
        time.sleep(0.3)
    return False


def free_listen_port(prefer: "list[int]") -> int:
    import socket
    for port in prefer:
        with socket.socket() as s:
            try:
                s.bind(("127.0.0.1", port))
                return port
            except OSError:
                continue
    raise AssertionError("listen_port 候选端口全部被占")
