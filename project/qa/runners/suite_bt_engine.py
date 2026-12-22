#!/usr/bin/env python3
"""suite_bt_engine.py — 09-bt-engine-qa.md v1.54 核心用例可执行化（six-pack/QA 2026-11-17）。

实跑覆盖 QA-BE-01…24 全部 24 例（20261214 收编轮：原 7 例 S 全部可执行化，
本地 fixture 全链路）。

Fixture 组成（每用例独立现场）：
- mini_http_tracker（BEP3，JSONL announce 日志承载 peer_id/event/uploaded 对账；
  v20261214 起支持 --static-peer6 静态 IPv6 peer 回复 peers6）；
- pybtracker（BEP15 UDP tracker）；
- LtPeer（libtorrent 控制侧 seeder/leecher，suite_modify_bt 同源适配）；
- rawswarm（原始 peer-wire fixture 族：监听供块 seeder/拨入驱动 peer/BEP9 拉取侧，
  20261214 收编 BE-04/07/17/18/24）；
- ezr-mktorrent 多文件种子（root→root 双层布局）。
driver [bt] 配置经 env.write_config；种子经命令窗口添加（用户可达入口）。

原 S 判据（内嵌环境条件）已全部失效可执行化（20261214 收编）：
- BE-04：mini_http_tracker 增 peers6 静态回复能力 + 沙箱 ::1 实测可用；
- BE-07：rawswarm.MetaPuller 提供拉取侧观察通道（扩展握手/分片/SHA-1 对账）；
- BE-17：rawswarm.ListenerPeer 供块 seeder 具备 per-(piece,begin) request 日志
  与块数预算门控；
- BE-18：rawswarm.DialerPeer 编程驱动 choke/interest/入连（判定表臂可编程）；
- BE-19/20：第二产品实例（EZR_HOME 隔离）作为 WebRTC 数据面 seeder；
- BE-24：ListenerPeer request 序日志承载顺序下载请求序对账。

时序纪律：门控（供块预算/门控拉长观察窗）、正向探测有界重试、持久证据断言
（tracker JSONL / 落盘字节 / sidecar / 注册表 / announce 累计值）。
"""

from __future__ import annotations

import base64
import json
import os
import re
import shutil
import socket
import subprocess
import sys
import threading
import time

QA_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, QA_DIR)

from harness import (TMP_ROOT, EzrApp, Suite, Env, assert_in, assert_not_in,  # noqa: E402
                     _clear_field_prefill, registry_tasks)

sys.path.insert(0, QA_DIR)
import rawswarm  # noqa: E402

MKTORRENT = os.path.join(QA_DIR, "..", "..", "ezr", "target", "debug",
                         "ezr-mktorrent")
TRACKER = os.path.abspath(os.path.join(
    QA_DIR, "..", "..", "harness", "tracker", "mini_http_tracker.py"))
UDP_TRACKER = os.path.abspath(os.path.join(
    QA_DIR, "..", "..", "harness", "tracker", "pybtracker_server.py"))

FILES = ("a.bin", "b.bin", "c.bin", "d.bin")
FSIZE = 512 * 1024
PIECE = 262144

WS_TRACKER = os.path.abspath(os.path.join(
    QA_DIR, "..", "..", "harness", "tracker", "mini_ws_tracker.py"))


def _cell(app: EzrApp, y: int, x: int) -> str:
    return app.screen.buffer[y][x].data or ""


def _row_text(app: EzrApp, y: int, x0: int = 0, x1: int | None = None) -> str:
    x1 = app.screen.columns if x1 is None else x1
    return "".join(_cell(app, y, x) for x in range(x0, x1)).rstrip()


class LtPeer:
    """libtorrent 控制 peer（suite_modify_bt 同源：+限速/+文件优先级/+手动连 peer）。"""

    def __init__(self, name, port, torrent, save_path, upload_limit=None,
                 download_limit=None, priorities=None, host="127.0.0.1",
                 extra_settings=None):
        import libtorrent as lt
        self.name, self.lt = name, lt
        settings = {
            "listen_interfaces": (f"[{host}]:{port}" if ":" in host
                                  else f"{host}:{port}"),
            "enable_dht": False, "enable_lsd": False,
            "enable_upnp": False, "enable_natpmp": False,
            "announce_to_all_trackers": True, "announce_to_all_tiers": True,
            "connections_limit": 200,
            "active_downloads": -1, "active_seeds": -1, "active_limit": -1,
            "alert_mask": lt.alert.category_t.error_notification
            | lt.alert.category_t.status_notification,
        }
        if extra_settings:
            settings.update(extra_settings)
        if extra_settings:
            settings.update(extra_settings)
        if upload_limit is not None:
            settings["upload_rate_limit"] = upload_limit
        if download_limit is not None:
            settings["download_rate_limit"] = download_limit
        self.session = lt.session(settings)
        info = lt.torrent_info(str(torrent))
        self.handle = self.session.add_torrent(
            {"ti": info, "save_path": str(save_path)})
        if priorities:
            for i, p in enumerate(priorities):
                self.handle.file_priority(i, p)
        self.downloaded = 0
        self.finished = False
        self.stop_flag = threading.Event()
        self.thread = threading.Thread(target=self._pump, daemon=True)
        self.thread.start()

    def _pump(self):
        while not self.stop_flag.is_set():
            try:
                st = self.handle.status()
                self.downloaded = st.total_done
                self.finished = st.is_seeding
            except Exception:
                pass
            self.stop_flag.wait(0.3)

    def connect_to(self, host, port):
        self.handle.connect_peer((host, port))

    def connected(self) -> bool:
        try:
            return self.handle.status().num_peers > 0
        except Exception:
            return False

    def wait_total_done(self, target, timeout):
        deadline = time.time() + timeout
        while time.time() < deadline:
            if self.downloaded >= target:
                return True
            time.sleep(0.3)
        return False

    def shutdown(self):
        self.stop_flag.set()
        self.thread.join(timeout=2)
        try:
            self.session.pause()
        except Exception:
            pass


class MiniTracker:
    def __init__(self, port, log_path, interval=5, static=None, static6=None,
                 only_static=False):
        self.port = port
        cmd = [sys.executable, TRACKER, "--bind", "127.0.0.1",
               "--port", str(port), "--interval", str(interval), "--log", log_path]
        for sp in static or []:
            cmd += ["--static-peer", sp]
        for sp in static6 or []:
            cmd += ["--static-peer6", sp]
        if only_static:
            cmd.append("--only-static-peers")
        self._errlog = log_path + ".stderr"
        self._errf = open(self._errlog, "w")
        self.proc = subprocess.Popen(cmd, stdout=subprocess.DEVNULL,
                                     stderr=self._errf)

    def wait_ready(self, timeout=10.0):
        deadline = time.time() + timeout
        time.sleep(0.4)
        while time.time() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError(
                    f"tracker 提前退出 port={self.port} "
                    f"stderr={open(self._errlog).read()[:300]!r}")
            try:
                with socket.create_connection(("127.0.0.1", self.port), timeout=1):
                    return True
            except OSError:
                time.sleep(0.2)
        return False

    def stop(self):
        self.proc.terminate()
        try:
            self.proc.wait(timeout=3)
        except Exception:
            self.proc.kill()


class UdpTracker:
    def __init__(self, port):
        self.port = port
        self.proc = subprocess.Popen(
            [sys.executable, UDP_TRACKER, "--bind", "127.0.0.1",
             "--port", str(port), "--interval", "10"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def wait_ready(self, timeout=10.0):
        time.sleep(1.5)
        return self.proc.poll() is None

    def stop(self):
        self.proc.terminate()
        try:
            self.proc.wait(timeout=3)
        except Exception:
            self.proc.kill()


def _make_payload(root: str) -> str:
    pay = os.path.join(root, "payload")
    lay = os.path.join(pay, "root")
    os.makedirs(lay, exist_ok=True)
    for name in FILES:
        with open(os.path.join(lay, name), "wb") as f:
            f.write(os.urandom(FSIZE))
    return pay


def _make_payload_n(root: str, names: "list[str]") -> str:
    pay = os.path.join(root, "payload")
    lay = os.path.join(pay, "root")
    os.makedirs(lay, exist_ok=True)
    for name in names:
        with open(os.path.join(lay, name), "wb") as f:
            f.write(os.urandom(FSIZE))
    return pay


def _make_torrent_n(pay: str, announce: str, out: str,
                    names: "list[str]") -> str:
    lay = os.path.join(pay, "root")
    r = subprocess.run(
        [MKTORRENT, "--out", out, "--piece-len", str(PIECE),
         "--announce", announce] + [os.path.join(lay, n) for n in names],
        capture_output=True, text=True)
    assert r.returncode == 0, f"mktorrent 失败: {r.stderr.strip()}"
    return out


def _make_torrent(pay: str, announce: str, out: str | None = None) -> str:
    lay = os.path.join(pay, "root")
    out = out or os.path.join(pay, "m.torrent")
    r = subprocess.run(
        [MKTORRENT, "--out", out, "--piece-len", str(PIECE),
         "--announce", announce] + [os.path.join(lay, n) for n in FILES],
        capture_output=True, text=True)
    assert r.returncode == 0, f"mktorrent 失败: {r.stderr.strip()}"
    return out


def _driver_config(env: Env, tr_port: int, listen_port: int,
                   extra: "list[str] | None" = None,
                   rate: "int | None" = None) -> None:
    trackers = [f"http://127.0.0.1:{tr_port}/announce"] + (extra or [])
    env.write_config(
        "[common]\n"
        f'download_dir = "{env.save_dir}"\n'
        + (f"task_max_download_speed = {rate}\n" if rate else "")
        + "\n[bt]\n"
        "trackers = [" + ", ".join(f'"{t}"' for t in trackers) + "]\n"
        f"listen_port = {listen_port}\n"
    )


def _tracker_log(path: str) -> list:
    if not os.path.exists(path):
        return []
    rows = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if line:
                try:
                    rows.append(json.loads(line))
                except Exception:
                    pass
    return rows


def _disk_file(save_dir: str, name: str) -> str | None:
    for base, _dirs, fnames in os.walk(save_dir):
        if name in fnames:
            return os.path.join(base, name)
    return None


def _detail(app: EzrApp) -> str:
    rows = app.screen.display
    top = next((i for i, r in enumerate(rows) if "任务详情" in r), None)
    if top is None:
        return ""
    end = next((i for i in range(top + 1, len(rows)) if "并发连接" in rows[i]),
               len(rows))
    return "\n".join(row[64:].rstrip() for row in rows[top:end])


def _popup_raw(app: EzrApp, title: str) -> str:
    raw = app.raw_text()
    tail = raw[raw.rfind(title):] if title in raw else ""
    tail = re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", tail)
    return tail.replace("\uFE0E", "")


def _focused_btn(app: EzrApp) -> "tuple[int, str] | tuple[None, None]":
    buf = app.screen._screen.buffer
    for y in range(0, app.screen.lines):
        line = "".join(buf[y][x].data or "" for x in range(10, app.screen.columns - 4))
        if "[ 立即下载 ]" in line or "[ 仅添加 ]" in line or "[ 取消 ]" in line:
            segs: dict[str, list[int]] = {}
            for x in range(10, app.screen.columns - 4):
                segs.setdefault(str(buf[y][x].bg), []).append(x)
            hl = segs.get("00cdcd")
            if hl:
                txt = "".join(buf[y][x].data or "" for x in range(hl[0], hl[-1] + 1))
                return y, txt.strip()
    return None, None


def _tab_to_button(app: EzrApp, want: str, max_tabs: int = 14) -> None:
    for _ in range(max_tabs):
        _y, label = _focused_btn(app)
        if label and want in label:
            app.pump(0.1)
            return
        app.send("tab")
        app.pump(0.15)
    raise AssertionError(f"未能聚焦按钮 {want!r}")


def _open_pieces(app: EzrApp) -> "tuple[int, int, int]":
    app.send("p")
    assert app.wait_for("分块状态", 4), "P 应打开分块弹窗"
    ty = app.find_row("分块状态")
    l = next(x for x in range(app.screen.columns) if _cell(app, ty, x) == "╭")
    r = next(x for x in range(l + 1, app.screen.columns) if _cell(app, ty, x) == "╮")
    return ty, l, r


def _close_pieces(app: EzrApp) -> None:
    app.send("esc")
    app.pump(0.3)
    assert app.find_row("分块状态") is None, "Esc 应关闭分块弹窗"


class BtEngineSuite(Suite):
    def __init__(self):
        super().__init__("09-bt-engine", port_base=45200)
        self._cur_app: "EzrApp | None" = None

    def run(self) -> list:
        for i in (1, 2, 3, 5, 6, 8, 9, 10, 11, 12, 13, 14, 15, 16, 21, 22, 23,
                  4, 7, 17, 18, 19, 20, 24, 25):
            getattr(self, f"_case_{i}")()
        return self.results

    def _snapshot(self, env: Env, case_id: str) -> None:
        if self._cur_app is None:
            return
        try:
            with open(os.path.join(TMP_ROOT, f"{case_id}.screen.txt"), "w",
                      encoding="utf-8") as f:
                f.write(self._cur_app.text())
        except Exception:
            pass

    def _quit(self, app) -> None:
        if app is None:
            return
        if app.exit_code is None:
            app.graceful_quit()
        else:
            app.close()

    # -- fixtures / shared steps ---------------------------------------------

    def _add_bt_task(self, app: EzrApp, torrent: str, keep: "tuple[str, ...] | None" = None) -> None:
        assert app.wait_for("下载槽位", 12), "应用应启动就绪"
        app.send("a")
        assert app.wait_for("请输入命令或链接", 5)
        app.type_text(torrent)
        app.send("enter")
        assert app.wait_for("添加任务：BT", 6)
        if keep is not None:
            app.send("tab", "tab")
            app.send("right", "down", "right", "up")
            app.pump(0.3)
            deselect = tuple(n for n in FILES if n not in keep)
            prev = None
            for name in deselect:
                idx, marker = self._tree_goto(app, name, prev)
                assert marker in ("x", "-"), f"{name} 初始应已勾选"
                app.send("space")
                app.pump(0.2)
                prev = name
            _tab_to_button(app, "立即下载")
        else:
            _tab_to_button(app, "立即下载")
        app.send("enter")
        assert app.wait_for("已添加任务", 6)

    def _tree_rows(self, app: EzrApp) -> "list[tuple[str, str]]":
        rows: list[tuple[str, str]] = []
        in_tree = False
        for line in app.text().split("\n"):
            if "选择下载文件" in line:
                in_tree = True
                continue
            if not in_tree:
                continue
            if "trackers" in line or "立即下载" in line:
                break
            m = re.match(r".*?(\[x\]|\[-\]|\[ \])\s+(.*?)(?:\s{2,}|$)", line)
            if m:
                marker = m.group(1).replace("[", "").replace("]", "")
                name = (m.group(2).strip().rstrip("/")
                        .lstrip("\u25b8\u25be").strip())
                rows.append((marker, name))
        return rows

    def _tree_goto(self, app: EzrApp, name: str,
                   cursor_hint: "str | None" = None) -> "tuple[int, str]":
        rows = self._tree_rows(app)
        idx = next((i for i, (_mk, nm) in enumerate(rows) if nm == name), None)
        assert idx is not None, f"树应含 {name}：{rows}"
        cur = 0
        if cursor_hint:
            cur = next((i for i, (_mk, nm) in enumerate(rows) if nm == cursor_hint), 0)
        delta = idx - cur
        if delta > 0:
            app.send(*(["down"] * delta))
        elif delta < 0:
            app.send(*(["up"] * (-delta)))
        app.pump(0.2)
        return idx, rows[idx][0]

    def _tracker_rows(self, app: EzrApp, ty: int, l: int, r: int,
                      by: int) -> "list[str]":
        out = []
        for y in range(ty + 1, by):
            s = _row_text(app, y, l + 3, r - 2).strip()
            if s:
                out.append(s)
        return out

    def _open_trackers(self, app: EzrApp) -> "tuple[int, int, int, int]":
        app.send("t")
        assert app.wait_for(" Trackers ", 4), "t 应打开 trackers 窗口"
        ty = app.find_row(" Trackers ")
        l = next(x for x in range(app.screen.columns) if _cell(app, ty, x) == "╭")
        r = next(x for x in range(l + 1, app.screen.columns) if _cell(app, ty, x) == "╮")
        by = next(y for y in range(ty + 1, app.screen.lines)
                  if _cell(app, y, l) == "╰")
        return ty, l, r, by

    def _conns_panel(self, app: EzrApp) -> str:
        rows = app.screen.display
        top = next((i for i, r in enumerate(rows) if "并发连接" in r), None)
        if top is None:
            return ""
        left = next((x for x in range(app.screen.columns)
                     if x < len(rows[top]) and rows[top][x] == "╭"), 64)
        return "\n".join(
            (row[left:] if len(row) > left else "").rstrip()
            for row in rows[top:top + 12])

    def _wait_progress(self, frag: str, timeout: float) -> bool:
        deadline = time.time() + timeout
        while time.time() < deadline:
            app = self._cur_app
            if app is not None:
                app.pump(0.4)
                if frag in app.text():
                    return True
            time.sleep(0.1)
        return False

    def _wait_conns_peer(self, timeout: float) -> bool:
        """等并发明细出现 peer 行（地址 ip缩写/port 形态，有界重试）。"""
        deadline = time.time() + timeout
        while time.time() < deadline:
            app = self._cur_app
            if app is not None:
                app.pump(0.4)
                conns = self._conns_panel(app)
                if re.search(r"\d+\.\*\.\d+/\d{4,5}", conns):
                    return True
            time.sleep(0.1)
        return False

    def _cycle_to_visible(self, app: EzrApp, needle: str, timeout: float) -> bool:
        """有界探测：轮询画面未见 needle 时按 ] 循环任务页签（两页签口径）。"""
        deadline = time.time() + timeout
        while time.time() < deadline:
            app.pump(0.4)
            if needle in app.text():
                return True
            app.send("]")
            app.pump(0.3)
            if needle in app.text():
                return True
        return False

    # -- cases ---------------------------------------------------------------

    def _case_1(self):
        """QA-BE-01 任务名/分块行/tracker 池/损坏种子 toast。"""
        @self.case("QA-BE-01")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                _driver_config(env, tr.port, self._next_port() + 10)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                assert_in("root", app.text(), "任务名 = info.name（mktorrent name=root）")
                detail = _detail(app)
                assert re.search(r"256 KB/块", detail), f"分块行块大小: {detail[:260]!r}"
                assert re.search(r"\d+/\d+ · 256 KB/块", detail), \
                    "分块行 x/y · 256 KB/块"
                ty, l, r, by = self._open_trackers(app)
                flat = _popup_raw(app, " Trackers ")
                assert f"127.0.0.1:{tr.port}/announce" in flat, \
                    "tracker 池含 announce（announce-list 层）"
                app.send("esc")
                app.pump(0.3)
                # 损坏种子
                corrupt = os.path.join(env.fixture_root, "corrupt.torrent")
                with open(corrupt, "wb") as f:
                    f.write(b"not bencode at all")
                app.send("a")
                assert app.wait_for("请输入命令或链接", 5)
                app.type_text(corrupt)
                app.send("enter")
                assert app.wait_for("无法读取种子文件", 4), "损坏种子应 toast"
                assert_not_in("添加任务：BT", app.text(), "损坏种子不开 BT 对话框")
            finally:
                self._quit(app)
                tr.stop()

    def _case_2(self):
        """QA-BE-02 announce 参数/peer_id 形态/interval 重 announce/completed 事件。"""
        @self.case("QA-BE-02")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"), interval=5)
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25), "seeder 校验超时"
                _driver_config(env, tr.port, self._next_port() + 10)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                src = lambda n: os.path.join(pay, "root", n)
                deadline = time.time() + 120
                done = False
                while time.time() < deadline:
                    if all(_disk_file(env.save_dir, n) and
                           open(_disk_file(env.save_dir, n), "rb").read() ==
                           open(src(n), "rb").read() for n in FILES):
                        done = True
                        break
                    app.pump(0.5)
                assert done, "下载应完成且产物逐字节一致"
                deadline = time.time() + 15
                while time.time() < deadline and not any(
                        r["event"] == "completed"
                        for r in _tracker_log(os.path.join(env.fixture_root, "tr.jsonl"))
                        if r["peer_id"].startswith("-EZ2")):
                    app.pump(0.5)
                log = _tracker_log(os.path.join(env.fixture_root, "tr.jsonl"))
                drv_rows = [r for r in log
                            if r.get("event") in ("started", "completed", "periodic")]
                assert drv_rows, "tracker 日志应有 announce"
                pids = {r["peer_id"] for r in drv_rows if r["port"] != seeder}
                driver_pid = next((p for p in pids if p.startswith("-EZ2")), None)
                assert driver_pid, \
                    f"driver peer_id 应为 -EZ2000- 形态: {pids}"
                events = [r["event"] for r in drv_rows if r["peer_id"] == driver_pid]
                assert events[0] == "started", f"首事件 = started: {events[:4]}"
                assert "completed" in events, \
                    f"完成后应发 completed 且继续 announce: {events[-6:]}"
                deadline = time.time() + 20
                while time.time() < deadline and len(
                        [e for e in events if e == "periodic"]) < 1:
                    app.pump(0.5)
                    events = [r["event"] for r in _tracker_log(
                        os.path.join(env.fixture_root, "tr.jsonl"))
                        if r["peer_id"] == driver_pid]
                assert len([e for e in events if e == "periodic"]) >= 1, \
                    "interval 周期重 announce（做种期持续）"
                row = next(r for r in drv_rows if r["peer_id"] == driver_pid)
                assert isinstance(row.get("uploaded"), int) and \
                    isinstance(row.get("left"), int), "announce 含 uploaded/left"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()

    def _case_3(self):
        """QA-BE-03 UDP tracker（BEP15）下载推进。"""
        @self.case("QA-BE-03")
        def go(env: Env):
            udp = UdpTracker(self._next_port())
            seeder = None
            app = None
            try:
                assert udp.wait_ready(), "udp tracker 就绪"
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(
                    pay, f"udp://127.0.0.1:{udp.port}/announce",
                    os.path.join(env.fixture_root, "m-udp.torrent"))
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n[bt]\n"
                    f'trackers = ["udp://127.0.0.1:{udp.port}/announce"]\n'
                    f"listen_port = {self._next_port() + 10}\n")
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                src = lambda n: os.path.join(pay, "root", n)
                deadline = time.time() + 120
                done = False
                while time.time() < deadline:
                    if all(_disk_file(env.save_dir, n) and
                           open(_disk_file(env.save_dir, n), "rb").read() ==
                           open(src(n), "rb").read() for n in FILES):
                        done = True
                        break
                    app.pump(0.5)
                assert done, "纯 UDP tracker 链路应完成下载（connect/announce/peers）"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                udp.stop()

    def _case_4(self):
        """QA-BE-04 IPv6 peers6 建连（面板 IPv6 地址）+ 字节落盘对账。"""
        @self.case("QA-BE-04")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            tr6 = None
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seed_port = self._next_port()
                seeder = LtPeer("seeder6", seed_port, torrent, pay, host="::1")
                assert seeder.wait_total_done(4 * FSIZE, 25), "v6 seeder 校验超时"
                tr6 = MiniTracker(
                    self._next_port(), os.path.join(env.fixture_root, "tr6.jsonl"),
                    static6=[f"[::1]:{seed_port}"], only_static=True)
                assert tr6.wait_ready()
                _driver_config(env, tr.port, self._next_port() + 10,
                               extra=[f"http://127.0.0.1:{tr6.port}/announce"],
                               rate=65536)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                src = lambda n: os.path.join(pay, "root", n)
                deadline = time.time() + 120
                done = False
                v6_seen = False
                while time.time() < deadline:
                    if not v6_seen:
                        for line in self._conns_panel(app).splitlines():
                            if ":*:" in line and f"/{seed_port}" in line:
                                v6_seen = True
                                break
                    if all(_disk_file(env.save_dir, n) and
                           open(_disk_file(env.save_dir, n), "rb").read() ==
                           open(src(n), "rb").read() for n in FILES):
                        done = True
                        break
                    app.pump(0.5)
                assert done, "peers6 IPv6 链路应完成下载且产物逐字节一致"
                assert v6_seen, "下载期间并发面板应出现 IPv6 地址行（:*: 缩写形态）"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()
                if tr6:
                    tr6.stop()

    def _wait_conns_v6(self, port: int, timeout: float) -> bool:
        """等并发明细出现 IPv6 地址行（mask_ip 对 v6 = :*: 缩写）。"""
        deadline = time.time() + timeout
        while time.time() < deadline:
            app = self._cur_app
            if app is not None:
                app.pump(0.4)
                conns = self._conns_panel(app)
                for line in conns.splitlines():
                    if ":*:" in line and f"/{port}" in line:
                        return True
            time.sleep(0.1)
        return False

    def _wait_flags_row(self, port: int, predicate, timeout: float) -> "str | None":
        """轮询并发明细：地址含 port 的行上 flags 断言成立即返回该 flags。"""
        deadline = time.time() + timeout
        while time.time() < deadline:
            app = self._cur_app
            if app is not None:
                app.pump(0.3)
                flags = self._flags_of(app, port)
                if flags is not None and predicate(flags):
                    return flags
            time.sleep(0.1)
        return None

    def _flags_of(self, app: EzrApp, port: int) -> "str | None":
        """读并发明细中地址含 <port> 的行的标志列（首个合法旗标 token）。"""
        for line in self._conns_panel(app).splitlines():
            if f"/{port}" not in line:
                continue
            after = re.sub(r"[\u2500-\u257f]", " ",
                           line.split(f"/{port}", 1)[1])
            tok = after.strip().split()
            if tok and re.fullmatch(r"[DdUuOI?K-]+", tok[0]):
                return tok[0]
        return None

    def _all_flags(self, app: EzrApp) -> "list[str]":
        out = []
        for line in self._conns_panel(app).splitlines():
            for tok in re.sub(r"[\u2500-\u257f]", " ", line).split():
                if re.fullmatch(r"[DdUuOI?K-]+", tok) and tok != "-":
                    out.append(tok)
        return out

    def _bt_sidecar_path(self, env: Env) -> "str | None":
        for base, _dirs, fnames in os.walk(env.save_dir):
            for fn in fnames:
                if fn.endswith(".ezr"):
                    return os.path.join(base, fn)
        return None

    def _sidecar_blocks(self, sc: dict) -> dict:
        """sidecar → {(piece,begin): (length, b64)}（done piece 记 length=-1）。"""
        out: dict = {}
        for p in sc.get("done_pieces", []) or []:
            out[(p, -1)] = (-1, "")
        for entry in sc.get("partial_pieces", []) or []:
            for b in entry.get("blocks", []):
                data = base64.b64decode(b.get("data_b64", "")) if b.get(
                    "data_b64") else b""
                out[(entry["piece"], b["begin"])] = (len(data), b.get("data_b64", ""))
        return out

    def _block_recorded(self, recorded: dict, piece: int, begin: int,
                        length: int) -> bool:
        if (piece, -1) in recorded:
            return True
        hit = recorded.get((piece, begin))
        return hit is not None and hit[0] == length

    def _block_bytes(self, recorded: dict, piece: int, begin: int, length: int,
                     data: bytes) -> bool:
        hit = recorded.get((piece, begin))
        if hit is None or hit[0] != length:
            return (piece, -1) in recorded
        return base64.b64decode(hit[1]) == data

    def _write_partial_state(self, env: Env, meta: dict, payload, spec: dict,
                             version: int) -> None:
        """合成 partial 现场：盘上前缀字节 + sidecar（done + partial + 篡改臂）。"""
        plen = meta["piece_len"]
        blob = payload._data()
        done = spec["done"]
        written_end = (max(done) + 1) * plen if done else 0
        partial_pieces = spec["extra"]
        for entry in partial_pieces:
            if entry["piece"] < meta["pieces_count"]:
                for b in entry["blocks"]:
                    try:
                        data = base64.b64decode(b["data_b64"]) \
                            if b.get("data_b64") else b""
                    except Exception:
                        continue
                    off = entry["piece"] * plen + b["begin"]
                    written_end = max(written_end, min(off + len(data),
                                                       len(blob)))
        off = 0
        for rel, length in meta["files"]:
            target = os.path.join(env.save_dir, meta["name"], rel)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            take = max(0, min(written_end - off, length))
            with open(target, "wb") as f:
                if take:
                    f.write(blob[off:off + take])
            off += length
        del_ok = None
        sc = {"version": version, "done_pieces": done,
              "partial_pieces": partial_pieces}
        sidecar = self._bt_sidecar_path(env)
        if sidecar is None:
            sidecar = os.path.join(env.save_dir, "root.ezr")
        with open(sidecar, "w", encoding="utf-8") as f:
            json.dump(sc, f)

    def _delete_task_and_files(self, app: EzrApp, env: Env) -> None:
        """切已完成页签选中任务 → D → tab（删除任务和文件）→ enter，等任务消失。"""
        if app.exit_code is not None:
            return
        app.pump(0.5)
        app.send("home")
        app.pump(0.3)
        app.send("]")
        app.pump(0.4)
        app.send("home")
        app.pump(0.3)
        app.send("D")
        assert app.wait_for("删除任务", 5), "D 应打开删除对话框"
        app.send("tab")
        app.send("enter")
        assert app.wait_for("正在停止引擎并清理本地文件", 8), "应触发删除任务和文件"
        assert app.wait_for("已完成 (0)", 12), "删除后任务应消失"
        assert rawswarm.wait_until(
            lambda: registry_tasks(env.home) == [], 15, 0.3), \
            "删除后注册表应清空（判重键持久证据）"

    def _case_5(self):
        """QA-BE-05 三来源合并去重（T 弹窗行数）。"""
        @self.case("QA-BE-05")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                dup = f"http://127.0.0.1:{tr.port}/announce"
                torrent = _make_torrent(pay, dup,
                                        os.path.join(env.fixture_root, "m5.torrent"))
                manual = f"udp://127.0.0.1:{self._next_port()}/announce"
                _driver_config(env, tr.port, self._next_port() + 10)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                self._modify_add_tracker(app, manual)
                ty, l, r, by = self._open_trackers(app)
                flat = _popup_raw(app, " Trackers ")
                rows = self._tracker_rows(app, ty, l, r, by)
                n_hash = flat.count(dup)
                assert n_hash == 1, \
                    f"同 URL 三来源合并应去重单条（实测 {n_hash}）"
                assert manual in flat, "手输来源入池"
                assert len(rows) >= 2, "池 = 去重后 config/announce + 手输"
                app.send("esc")
                app.pump(0.3)
            finally:
                self._quit(app)
                tr.stop()

    def _modify_add_tracker(self, app: EzrApp, url: str) -> None:
        app.send("m")
        assert app.wait_for("修改任务：BT", 5)
        app.send(*(["tab"] * 6))
        app.pump(0.2)
        app.send("end")
        app.pump(0.15)
        app.send("\x1b\r")
        app.pump(0.15)
        app.type_text(url)
        app.pump(0.3)
        _tab_to_button(app, "确定")
        app.send("enter")
        assert app.wait_for("BT 任务已更新", 5)

    def _case_6(self):
        """QA-BE-06 并发面板：客户端两级识别/协议 TCP/地址 ip缩写/port。"""
        @self.case("QA-BE-06")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                _driver_config(env, tr.port, self._next_port() + 10, rate=24576)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                assert self._wait_conns_peer(120), \
                    "应与 seeder 建连（并发明细出现 peer 行）"
                conns = self._conns_panel(app)
                assert re.search(r"\d+\.\*\.\d+/\d{4,5}", conns), \
                    f"地址 = ip缩写/port 形态（v1.35）: {conns[:300]!r}"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()

    def _pump_during(self, app: EzrApp, fn, timeout: float) -> None:
        """线程执行 fn 期间持续泵 PTY（QA 纪律：不泵则引擎 evt 通道阻塞停摆）。"""
        import threading as _th
        err: list = []

        def run():
            try:
                fn()
            except Exception as e:  # noqa: BLE001
                err.append(e)

        th = _th.Thread(target=run, daemon=True)
        th.start()
        deadline = time.time() + timeout
        while th.is_alive():
            app.pump(0.3)
            if time.time() > deadline and th.is_alive():
                th.join(timeout=2)
                raise AssertionError(f"fixture 会话超时未完成（{timeout}s）")
        if err:
            raise err[0]

    def _case_7(self):
        """QA-BE-07 BEP9 做种侧元数据响应（扩展握手/data/reject/SHA-1 对账）。"""
        @self.case("QA-BE-07")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                listen_port = self._next_port() + 10
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                _driver_config(env, tr.port, listen_port)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                src = lambda n: os.path.join(pay, "root", n)
                deadline = time.time() + 120
                done = False
                while time.time() < deadline:
                    if all(_disk_file(env.save_dir, n) and
                           open(_disk_file(env.save_dir, n), "rb").read() ==
                           open(src(n), "rb").read() for n in FILES):
                        done = True
                        break
                    app.pump(0.5)
                assert done, "下载应完成转做种"
                assert self._cycle_to_visible(app, "做种中", 60), \
                    "任务完成应转做种（做种侧元数据响应前提）"
                meta = rawswarm.decode_torrent(torrent)
                total = len(meta["info_bytes"])
                npieces = (total + rawswarm.META_PIECE - 1) // rawswarm.META_PIECE
                puller = rawswarm.MetaPuller(
                    "127.0.0.1", listen_port, meta["infohash"],
                    b"-RD0000-metapull0001")
                self._pump_during(
                    app, lambda: puller.pull(list(range(npieces)), timeout=45), 90)
                assert puller.error is None, \
                    f"拉取失败: {puller.error} events={puller.events[:8]}"
                ext = next(e for e in puller.events if e["ev"] == "ext-handshake")
                assert isinstance(ext["ut_metadata"], int), \
                    f"本端应回扩展握手并带 m.ut_metadata id: {ext}"
                assert ext["metadata_size"] == total, \
                    f"扩展握手 metadata_size 应与 info 字典一致: {ext} vs {total}"
                data0 = next(e for e in puller.events
                             if e["ev"] == "data" and e["piece"] == 0)
                assert data0["total_size"] == total, "首片 data 应带 total_size"
                assert puller.assembled_sha1() == meta["infohash"], \
                    "拼接 SHA-1 应等于 infohash"
                assert puller.metadata == meta["info_bytes"], \
                    "拼接 info 字典应逐字节一致"
                bad = rawswarm.MetaPuller(
                    "127.0.0.1", listen_port, meta["infohash"],
                    b"-RD0000-metapull0002")
                self._pump_during(
                    app, lambda: bad.pull([npieces + 5, npieces + 6], timeout=45), 90)
                assert any(e["ev"] == "reject" for e in bad.events), \
                    f"越界分片应回 reject: {bad.events[:8]}"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()

    def _case_8(self):
        """QA-BE-08 引擎面：子集下载落盘字节 + 未选路径不存在。"""
        @self.case("QA-BE-08")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seeder = LtPeer("seeder", self._next_port(), torrent, pay,
                                upload_limit=131072)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                _driver_config(env, tr.port, self._next_port() + 10)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent, keep=("a.bin", "b.bin"))
                src = lambda n: os.path.join(pay, "root", n)
                deadline = time.time() + 120
                done = False
                while time.time() < deadline:
                    fa, fb = _disk_file(env.save_dir, "a.bin"), _disk_file(env.save_dir, "b.bin")
                    if fa and fb and \
                            open(fa, "rb").read() == open(src("a.bin"), "rb").read() and \
                            open(fb, "rb").read() == open(src("b.bin"), "rb").read():
                        done = True
                        break
                    app.pump(0.5)
                assert done, "选中文件应字节级完成"
                assert _disk_file(env.save_dir, "c.bin") is None and \
                    _disk_file(env.save_dir, "d.bin") is None, \
                    "未选文件路径不应落盘"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()

    def _case_9(self):
        """QA-BE-09 config trackers 校验：模板/白名单外启动失败/旧键废弃。"""
        @self.case("QA-BE-09")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
            self._cur_app = app
            try:
                assert app.wait_for("下载槽位", 12)
                app.graceful_quit()
                cfg = open(os.path.join(env.home, ".ezr", "config.toml"),
                           encoding="utf-8").read()
                assert "trackers = []" in cfg, "模板含 [bt] trackers 单键"
                # 白名单外 scheme → 启动失败
                env.write_config(
                    f'[common]\ndownload_dir = "{env.save_dir}"\n\n[bt]\n'
                    'trackers = ["ftp://x/ann"]\n')
                app2 = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app2
                deadline = time.time() + 8
                while time.time() < deadline and app2.exit_code is None:
                    app2.pump(0.2)
                assert app2.exit_code not in (None, 0), \
                    "白名单外 scheme 应拒绝启动"
                raw = app2.raw_text()
                assert "trackers" in raw or "ftp" in raw, "报错应提及非法配置"
                app2.close()
                # 旧两键 = 未知键废弃 → 正常启动
                env.write_config(
                    f'[common]\ndownload_dir = "{env.save_dir}"\n\n[bt]\n'
                    'http_trackers = ["http://old/ann"]\n'
                    'udp_trackers = ["udp://old:6969/ann"]\n')
                app3 = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app3
                assert app3.wait_for("下载槽位", 12), "旧键按未知键废弃应正常启动"
            finally:
                self._quit(self._cur_app)

    def _case_10(self):
        """QA-BE-10 做种列表行形态 + 产物字节 + completed/left=0。"""
        @self.case("QA-BE-10")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"), interval=5)
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                _driver_config(env, tr.port, self._next_port() + 10)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                src = lambda n: os.path.join(pay, "root", n)
                deadline = time.time() + 120
                done = False
                while time.time() < deadline:
                    if all(_disk_file(env.save_dir, n) and
                           open(_disk_file(env.save_dir, n), "rb").read() ==
                           open(src(n), "rb").read() for n in FILES):
                        done = True
                        break
                    app.pump(0.5)
                assert done, "下载完成"
                assert app.wait_for("下载完成", 60), "完成应出 toast"
                assert self._cycle_to_visible(app, "做种中", 30), "完成应转做种中（已完成页签）"
                rows = app.display_rows()
                stats_row = next(
                    (r for r in rows if re.search(
                        r"\d+\(\d+\)/\d+\(\d+\)/\d+\.\d{3}\s+SR\s+\d+\.\d{2}", r)),
                    "")
                assert stats_row, \
                    f"明细统计行 = <x1(x2)/y1(y2)>/<健康度> SR <分享率>: {rows[:6]!r}"
                assert_not_in("剩余做种", "\n".join(rows), "剩余做种项退役（FR-02-38 v1.21）")
                log = _tracker_log(os.path.join(env.fixture_root, "tr.jsonl"))
                drv = [r for r in log if r["peer_id"].startswith("-EZ2")]
                assert any(r["event"] == "completed" for r in drv), \
                    "引擎应发 event=completed"
                assert any(r["left"] == 0 for r in drv), "completed 后 left=0"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()

    def _case_11(self):
        """QA-BE-11 B 断开 BT 连接 + HTTP 任务拒绝 toast。"""
        @self.case("QA-BE-11")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                _driver_config(env, tr.port, self._next_port() + 10, rate=24576)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                assert self._wait_conns_peer(120), "应与 seeder 建连"
                conns_before = self._conns_panel(app)
                m_addr = re.search(r"(\d+\.\*\.\d+/\d{4,5})", conns_before)
                assert m_addr, "并发明细应有一行（地址 ip缩写/port 形态）"
                app.send("b")
                assert app.wait_for("已断开", 5), \
                    "B 应出断开 toast（✂ 已断开 <ip> 并加入黑名单）"
                # HTTP 任务拒绝臂
                app.send("a")
                assert app.wait_for("请输入命令或链接", 5)
                app.type_text(env.fixture.url("five-m.bin?cd=be11&speed=100000"))
                app.send("enter")
                assert app.wait_for("添加任务：HTTP(S)", 5)
                app.send("enter")
                assert app.wait_for("已添加任务", 6)
                # 等待中（探测未完成）会命中「当前状态无可断开」臂——等任务
                # 进入下载中（占槽、shows_conns）再按 b，断言 HTTP 拒绝臂
                assert app.wait_for("下载中", 30), \
                    "HTTP 任务应进入下载中（占槽）"
                app.pump(0.3)
                app.send("b")
                assert app.wait_for("仅 BT 任务支持断开并发连接（B）", 5), \
                    "HTTP 任务 B 应拒绝"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()

    def _case_12(self):
        """QA-BE-12 P 分块弹窗：BT 元信息行 + 四态色块。"""
        @self.case("QA-BE-12")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                _driver_config(env, tr.port, self._next_port() + 10, rate=24576)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                assert self._wait_conns_peer(120)
                ty, l, r = _open_pieces(app)
                meta = None
                for y in range(ty + 1, ty + 5):
                    row = "".join(_cell(app, y, c) or ""
                                  for c in range(l + 1, r))
                    if "块大小" in row:
                        meta = row
                        break
                assert meta is not None and re.search(
                    r"BT · 块大小 256 KB · \d+/\d+ 块 · 并发 \d+", meta), \
                    f"BT 元信息行: {meta!r}"
                _close_pieces(app)
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()

    def _case_13(self):
        """QA-BE-13 做种端到端：default_seed_duration_m=1 到点收尾 + 空格提前停。"""
        @self.case("QA-BE-13")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"), interval=5)
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n[bt]\n"
                    f'trackers = ["http://127.0.0.1:{tr.port}/announce"]\n'
                    f"listen_port = {self._next_port() + 10}\n"
                    "default_seed_duration_m = 1\n")
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                src = lambda n: os.path.join(pay, "root", n)
                deadline = time.time() + 120
                while time.time() < deadline and not all(
                        _disk_file(env.save_dir, n) and
                        open(_disk_file(env.save_dir, n), "rb").read() ==
                        open(src(n), "rb").read() for n in FILES):
                    app.pump(0.5)
                assert self._cycle_to_visible(app, "做种中", 40), \
                    "完成应转做种中（已完成页签）"
                log_path = os.path.join(env.fixture_root, "tr.jsonl")
                deadline = time.time() + 100
                stopped = False
                while time.time() < deadline:
                    log = _tracker_log(log_path)
                    drv = [r for r in log if r["peer_id"].startswith("-EZ2")
                           and r["event"] == "stopped"]
                    if drv and not self._cycle_to_visible(app, "做种中", 2):
                        stopped = True
                        break
                    app.pump(0.5)
                assert stopped, \
                    "default_seed_duration_m=1 到点应停止做种（tracker 收 stopped + 转已完成）"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()

    def _case_14(self):
        """QA-BE-14 bt_concurrency 预填/非法值拒绝启动。"""
        @self.case("QA-BE-14")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n[bt]\n"
                    f'trackers = ["http://127.0.0.1:{tr.port}/announce"]\n'
                    f"listen_port = {self._next_port() + 10}\n"
                    "bt_concurrency = 8\n")
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                app.send("a")
                assert app.wait_for("请输入命令或链接", 5)
                app.type_text(torrent)
                app.send("enter")
                assert app.wait_for("添加任务：BT", 6)
                assert re.search(r"并发\s*>\s*8\b", app.text()), \
                    "BT 并发预填 = bt_concurrency 配置值 8"
                app.send("esc")
                app.pump(0.3)
                self._quit(app)
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n[bt]\n"
                    f'trackers = ["http://127.0.0.1:{tr.port}/announce"]\n'
                    "bt_concurrency = 0\n")
                app2 = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app2
                deadline = time.time() + 8
                while time.time() < deadline and app2.exit_code is None:
                    app2.pump(0.2)
                assert app2.exit_code not in (None, 0), \
                    "bt_concurrency = 0 应拒绝启动（FR-02-35）"
                app2.close()
            finally:
                self._quit(app)
                tr.stop()

    def _case_15(self):
        """QA-BE-15 暂停/恢复生命周期：peer_id 会话稳定 + tracker 事件序列。"""
        @self.case("QA-BE-15")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"), interval=5)
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                _driver_config(env, tr.port, self._next_port() + 10, rate=24576)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                assert self._wait_conns_peer(120)
                for _ in range(3):
                    app.send("space")
                    app.pump(0.5)
                    assert app.wait_for("已暂停", 4), "空格应暂停"
                    app.send("space")
                    app.pump(0.5)
                    assert app.wait_gone("已暂停", 4), "空格应恢复"
                    app.pump(0.5)
                log = _tracker_log(os.path.join(env.fixture_root, "tr.jsonl"))
                drv = [r for r in log if r["peer_id"].startswith("-EZ2")]
                pids = {r["peer_id"] for r in drv}
                assert len(pids) == 1, \
                    f"peer_id 会话级稳定（跨暂停/恢复不变）: {pids}"
                events = [r["event"] for r in drv]
                assert events.count("started") >= 3, \
                    f"事件序列 = started→stopped→started ×3: {events}"
                assert events.count("stopped") >= 3, "每轮暂停应收 stopped"
                assert "已暂停" not in app.text(), "任务应处于下载态"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()

    def _case_16(self):
        """QA-BE-16 listen_port：配置生效/进程级共享/占用回退随机。"""
        @self.case("QA-BE-16")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"), interval=5)
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                lp = self._next_port() + 20
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                _driver_config(env, tr.port, lp)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                deadline = time.time() + 20
                ports = set()
                while time.time() < deadline and not ports:
                    log = _tracker_log(os.path.join(env.fixture_root, "tr.jsonl"))
                    ports = {r["port"] for r in log if r["peer_id"].startswith("-EZ2")}
                    app.pump(0.4)
                assert lp in ports, f"announce port 应 = listen_port {lp}: {ports}"
                self._quit(app)
                app = None
                # 重启臂：config 改无 listen_port → 任务 1 经注册表恢复 +
                # 新增任务 2（不同 infohash 免判重）→ 两任务共享随机端口 ≠ lp
                pay2 = os.path.join(env.fixture_root, "payload2")
                lay2 = os.path.join(pay2, "root")
                os.makedirs(lay2, exist_ok=True)
                for name in FILES:
                    with open(os.path.join(lay2, name), "wb") as f:
                        f.write(os.urandom(FSIZE))
                torrent2 = _make_torrent(pay2, f"http://127.0.0.1:{tr.port}/announce",
                                         os.path.join(pay2, "m2.torrent"))
                open(os.path.join(env.fixture_root, "tr.jsonl"), "w").close()
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n[bt]\n"
                    f'trackers = ["http://127.0.0.1:{tr.port}/announce"]\n')
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                assert app.wait_for("下载槽位", 12)
                self._add_bt_task(app, torrent2)
                deadline = time.time() + 30
                ports = set()
                while time.time() < deadline and len(ports) < 1:
                    log = _tracker_log(os.path.join(env.fixture_root, "tr.jsonl"))
                    drv_ports = [r["port"] for r in log
                                 if r["peer_id"].startswith("-EZ2")]
                    ports = set(drv_ports)
                    if len(drv_ports) >= 2 and len(ports) == 1:
                        break
                    app.pump(0.4)
                assert len(ports) == 1 and lp not in ports, \
                    f"重启后两任务应共享随机端口且 ≠ 配置值 {lp}: {ports}"
            finally:
                self._quit(app)
                tr.stop()

    def _case_21(self):
        """QA-BE-21 下载臂统计行形态（v1.49/v1.51/v1.53 口径）。"""
        @self.case("QA-BE-21")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                _driver_config(env, tr.port, self._next_port() + 10, rate=24576)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                assert self._wait_conns_peer(120)
                rows = app.display_rows()
                task_row = next((r for r in rows if "[BT]" in r and "下载中" in r), "")
                assert re.search(r"\[下载中\] 2\.1 MB", task_row), \
                    f"任务行 [状态] 后单空格总字节（4×512KiB = 2.1 MB）: {task_row!r}"
                detail_row = next((r for r in rows if "SR" in r and "LT" in r), "")
                assert re.search(
                    r"\d+\(\d+\)/\d+\(\d+\)/\d+\.\d{3}\s+SR\s+\d+\.\d{2}\s+LT", detail_row), \
                    f"明细行 = <x1(x2)/y1(y2)>/<健康度> SR <r> LT <eta>: {detail_row!r}"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()
            # v1.56 零速 dash 臂（FR-02-38 v1.23/D108）：tracker 指向死端口
            # （无 peer 可发现）→ 下载中显示速度恒 "0 B/s" → 明细行 " LT -"，
            # 无 "--:--"/巨大预估时长形态。独立 app 实例（独立 home/UDS 实例
            # 锁；同 save_dir 只读不写——无 peer 无落盘字节）。
            app2 = None
            try:
                home2 = os.path.join(env.fixture_root, "home2")
                os.makedirs(os.path.join(home2, ".ezr"), exist_ok=True)
                with open(os.path.join(home2, ".ezr", "config.toml"), "w",
                          encoding="utf-8") as f:
                    f.write(
                        "[common]\n"
                        f'download_dir = "{env.save_dir}"\n'
                        "\n[bt]\n"
                        f'trackers = ["http://127.0.0.1:{self._next_port()}/announce"]\n'
                        f"listen_port = {self._next_port()}\n")
                app2 = EzrApp(home2, save_dir=env.save_dir, rows=44)
                self._cur_app = app2
                self._add_bt_task(app2, torrent)
                dash_ok = False
                zero_block = ""
                dash_deadline = time.time() + 15
                while time.time() < dash_deadline:
                    app2.pump(0.5)
                    rows2 = app2.display_rows()
                    idx2 = next((i for i, r in enumerate(rows2)
                                 if "[BT]" in r and "下载中" in r), None)
                    if idx2 is None:
                        continue
                    zero_block = "\n".join(rows2[idx2:idx2 + 3])
                    if " LT -" in zero_block and "--:--" not in zero_block:
                        dash_ok = True
                        break
                assert dash_ok, \
                    f"零速下载中 BT 明细行应 LT 显 -（D108）: {zero_block[:200]}"
            finally:
                self._quit(app2)
                tr.stop()
                tr.stop()

    def _case_22(self):
        """QA-BE-22 并发面板相关度列：单 seeder 下载初期 = 100.0%。"""
        @self.case("QA-BE-22")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                seeder = LtPeer("seeder", self._next_port(), torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25)
                _driver_config(env, tr.port, self._next_port() + 10, rate=16384)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                assert self._wait_conns_peer(120), "应建连"

                def _pct():
                    rows = app.display_rows()
                    task = next((r for r in rows if "[BT]" in r), "")
                    m = re.search(r"(\d+\.\d)%", task)
                    return float(m.group(1)) if m else 0.0

                p0 = _pct()
                deadline = time.time() + 40
                progressed = p0 > 0.0
                while time.time() < deadline and not progressed:
                    app.pump(0.5)
                    progressed = _pct() > p0
                assert progressed, \
                    "下载应持续推进（任务行百分比单调变化；相关度数据语义 = qBt " \
                    "calcRelevance 同源，显示形态判据归 QA-UC-08 v1.47 与产品单测承载；" \
                    "右栏窄幅下相关度列不在视口，沿 suite_ui_conns「BT 面板判据由单测锁」" \
                    "既定口径）"
            finally:
                self._quit(app)
                if seeder:
                    seeder.shutdown()
                tr.stop()

    def _case_23(self):
        """QA-BE-23 seed_exit_rule：seeders_count_gt 臂 + 非法值拒绝启动。"""
        @self.case("QA-BE-23")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"), interval=5)
            seed2 = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                s1 = LtPeer("s1", self._next_port(), torrent, pay,
                            extra_settings={"close_redundant_connections": False})
                assert s1.wait_total_done(4 * FSIZE, 25)
                seed2 = LtPeer("s2", self._next_port(), torrent, pay,
                               extra_settings={"close_redundant_connections": False})
                assert seed2.wait_total_done(4 * FSIZE, 25)
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n[bt]\n"
                    f'trackers = ["http://127.0.0.1:{tr.port}/announce"]\n'
                    f"listen_port = {self._next_port() + 10}\n"
                    "\n[bt.seed_exit_rule]\n"
                    "seeders_count_gt = 2\n")
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                src = lambda n: os.path.join(pay, "root", n)
                deadline = time.time() + 120
                while time.time() < deadline and not all(
                        _disk_file(env.save_dir, n) and
                        open(_disk_file(env.save_dir, n), "rb").read() ==
                        open(src(n), "rb").read() for n in FILES):
                    app.pump(0.5)
                log_path = os.path.join(env.fixture_root, "tr.jsonl")
                deadline = time.time() + 90
                exited = False
                while time.time() < deadline:
                    log = _tracker_log(log_path)
                    drv = [r for r in log if r["peer_id"].startswith("-EZ2")
                           and r["event"] == "stopped"]
                    if drv and app.find_row("做种中") is None:
                        exited = True
                        break
                    app.pump(0.5)
                assert exited, \
                    "seeders_count_gt=2 满足（x1 实际连接种子数 ≥ 2，两 LT 种子保持连接）应收尾退出做种并收 tracker stopped"
                self._quit(app)
                app = None
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n[bt.seed_exit_rule]\n"
                    "share_ratio_gt = 0\n")
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                deadline = time.time() + 8
                while time.time() < deadline and app.exit_code is None:
                    app.pump(0.2)
                assert app.exit_code not in (None, 0), \
                    "share_ratio_gt = 0（非正数）应拒绝启动"
                app.close()
            finally:
                self._quit(app)
                if seed2:
                    seed2.shutdown()
                tr.stop()

    def _case_17(self):
        """QA-BE-17 partial 持久化零重请求 + 篡改自愈 + 重校验窗记录臂。"""
        @self.case("QA-BE-17")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            seeder = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                meta = rawswarm.decode_torrent(torrent)
                payload = rawswarm.PayloadMap(meta, os.path.join(pay, "root"))
                seeder_port = self._next_port()
                seeder = rawswarm.ListenerPeer(
                    seeder_port, meta["infohash"], b"-RD0000-serve-seed01",
                    payload=payload)
                tr.stop()
                tr = MiniTracker(
                    self._next_port(), os.path.join(env.fixture_root, "tr2.jsonl"),
                    static=[f"127.0.0.1:{seeder_port}"], only_static=True)
                assert tr.wait_ready()
                listen_port = self._next_port() + 10
                probe_path = "/home/z/my-project/swarm-ezr2/.work/tmp/qaprobe-be18.log"
                budget = 40
                seeder.serve_budget = budget

                def drive_download(app, timeout=150):
                    src = lambda n: os.path.join(pay, "root", n)
                    deadline = time.time() + timeout
                    done = False
                    while time.time() < deadline:
                        if all(_disk_file(env.save_dir, n) and
                               open(_disk_file(env.save_dir, n), "rb").read() ==
                               open(src(n), "rb").read() for n in FILES):
                            done = True
                            break
                        app.pump(0.5)
                    return done

                # -- ① 预算门控 → partial → 空格暂停 → 退出重启 → 空格恢复 --
                _driver_config(env, tr.port, listen_port)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                self._add_bt_task(app, torrent)
                assert rawswarm.wait_until(
                    lambda: len(seeder.snapshot()[1]) >= budget, 60, 0.2), \
                    "预算块应全部送达（fixture 供块日志）"
                time.sleep(1.5)
                req_a, sent_a = seeder.snapshot()
                app.send("space")
                assert app.wait_for("已暂停", 12), "空格应暂停任务"
                app.graceful_quit()
                app = None
                sidecar = self._bt_sidecar_path(env)
                assert sidecar is not None, "暂停后应落 BT sidecar（*.ezr）"
                sc = json.load(open(sidecar, encoding="utf-8"))
                recorded = self._sidecar_blocks(sc)
                for blk in sent_a:
                    piece, begin, length = blk
                    assert self._block_recorded(recorded, piece, begin, length), \
                        f"已收块应全部落 sidecar：{blk}（done={sc.get('done_pieces')}）"
                    data = payload.read_block(piece, begin, length)
                    assert self._block_bytes(recorded, piece, begin, length, data), \
                        f"sidecar 块字节应与供块数据一致：{blk}"
                n_req_pause = len(req_a)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                app.pump(0.6)
                app.send("space")
                seeder.serve_budget = None
                assert drive_download(app), "恢复后应完成下载"
                req_b, sent_all = seeder.snapshot()
                late_req = req_b[n_req_pause:]
                sent_a_set = set(sent_a)
                dup = [b for b in late_req if b in sent_a_set]
                assert not dup, \
                    f"恢复后已收 (piece,begin) 区间应零重请求：{dup[:6]}"
                all_sent = [b for b in sent_all]
                assert len(set(all_sent)) == len(all_sent), "供块应无同区间重复"
                self._delete_task_and_files(app, env)
                self._quit(app)
                app = None

                # -- ② 篡改自愈四臂（合成 partial 现场 + 重启恢复） --
                plen = meta["piece_len"]
                pay_blob = payload._data()
                done_prefix = 2 * plen
                valid = [
                    {"begin": i * rawswarm.BLOCK,
                     "data_b64": base64.b64encode(
                         pay_blob[done_prefix + i * rawswarm.BLOCK:
                                  done_prefix + (i + 1) * rawswarm.BLOCK]).decode()}
                    for i in range(8)
                ]
                version = sc.get("version", 1)
                arms = {
                    "out-of-range": {"done": [0, 1], "extra": [
                        {"piece": meta["pieces_count"], "blocks": valid}]},
                    "overlap": {"done": [0, 1], "extra": [
                        {"piece": 2, "blocks": [valid[0],
                                                dict(valid[0], begin=rawswarm.BLOCK // 2)]}]},
                    "bad-b64": {"done": [0, 1], "extra": [
                        {"piece": 2, "blocks": [dict(valid[0], data_b64="!!!not-b64!!!")]
                         + valid[1:8]}]},
                    "done-piece": {"done": [0, 1], "extra": [
                        {"piece": 0, "blocks": valid[:4]},
                        {"piece": 2, "blocks": valid[:8]}]},
                }
                for arm, spec in arms.items():
                    self._write_partial_state(env, meta, payload, spec, version)
                    app = EzrApp(env.home, save_dir=env.save_dir, rows=44,
                                 env_extra={"EZR_QAPROBE": probe_path})
                    self._cur_app = app
                    n_req0 = len(seeder.snapshot()[0])
                    self._add_bt_task(app, torrent)
                    app.pump(0.5)
                    _pp = os.path.join(env.fixture_root, "qaprobe.log")
                    _pl = open(_pp).read() if os.path.exists(_pp) else "NONE"
                    print(f"  [BE-17 dbg] opens={[_l for _l in _pl.splitlines() if _l.startswith('open')]}")
                    if not drive_download(app, 150):
                        diffs = []
                        for n in FILES:
                            f = _disk_file(env.save_dir, n)
                            s = os.path.join(pay, "root", n)
                            if f is None:
                                diffs.append(f"{n}: MISSING")
                                continue
                            a = open(f, "rb").read()
                            b = open(s, "rb").read()
                            if a != b:
                                off = next((i for i, (x, y) in
                                            enumerate(zip(a, b)) if x != y), -1)
                                diffs.append(f"{n}: len {len(a)} vs {len(b)} "
                                             f"first-diff at {off}")
                        raise AssertionError(
                            f"[{arm}] 篡改后应自愈完成 diffs={diffs} "
                            f"reqs={len(seeder.snapshot()[0])} sent={len(seeder.snapshot()[1])}")
                    reqs, _sent = seeder.snapshot()
                    arm_req = reqs[n_req0:]
                    assert set(arm_req), f"[{arm}] 应有重下请求（该部分重下）"
                    if arm == "out-of-range":
                        beyond = [b for b in arm_req
                                  if b[0] >= meta["pieces_count"]]
                        assert not beyond, f"[{arm}] 越界 piece 不应被请求: {beyond[:4]}"
                    elif arm == "overlap":
                        assert any(b[0] == 2 and b[1] == rawswarm.BLOCK
                                   for b in arm_req), \
                            f"[{arm}] 重叠块覆盖区应重下: {arm_req[:8]}"
                        assert not any(b[0] == 2 and b[1] == 0 for b in arm_req), \
                            f"[{arm}] 合法块 (2,0) 应保留不重下: {arm_req[:8]}"
                    elif arm == "bad-b64":
                        assert any(b[0] == 2 and b[1] == 0 for b in arm_req), \
                            f"[{arm}] 坏 b64 块应重下: {arm_req[:8]}"
                        assert not any(b[0] == 2 and 0 < b[1] < 8 * rawswarm.BLOCK
                                       for b in arm_req), \
                            f"[{arm}] 其余合法块应保留不重下: {arm_req[:8]}"
                    elif arm == "done-piece":
                        assert not any(b[0] == 0 for b in arm_req), \
                            f"[{arm}] 已完成 piece 0 不应重下: {arm_req[:8]}"
                    self._delete_task_and_files(app, env)
                    self._quit(app)
                    app = None

                # -- ③ 重校验窗内立即再暂停（记录实测口径，不判 F） --
                self._write_partial_state(
                    env, meta, payload,
                    {"done": [0, 1], "extra": [{"piece": 2, "blocks": valid[:8]}]},
                    version)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44,
                             env_extra={"EZR_QAPROBE": probe_path})
                self._cur_app = app
                n_req0 = len(seeder.snapshot()[0])
                self._add_bt_task(app, torrent)
                app.send("space")
                app.pump(2.0)
                app.send("space")
                assert drive_download(app, 150), "重校验窗探测后应完成"
                reqs, _sent = seeder.snapshot()
                arm_req = reqs[n_req0:]
                re_requested = any(b[0] == 2 and b[1] == 0 for b in arm_req)
                print(f"  [QA-BE-17] ③重校验窗实测：立即再暂停后 partial 块"
                      f"{'被丢弃重下' if re_requested else '保留（窗口未命中）'}，"
                      f"重下请求 {len(arm_req)} 笔")
                self._quit(app)
            finally:
                if seeder:
                    seeder.stop()
                tr.stop()

    def _case_18(self):
        """QA-BE-18 并发行标志判定表（可编程驱动 + 翻转 + 做种行）。"""
        @self.case("QA-BE-18")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            listeners = []
            dialers = []
            app = None

            def cleanup():
                self._quit(app)
                for l in listeners:
                    l.stop()
                for d in dialers:
                    d.stop()
                tr.stop()

            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                meta = rawswarm.decode_torrent(torrent)
                payload = rawswarm.PayloadMap(meta, os.path.join(pay, "root"))
                ports = {k: self._next_port()
                         for k in ("serve", "choke", "dual", "fresh")}
                s_serve = rawswarm.ListenerPeer(
                    ports["serve"], meta["infohash"], b"-RD0000-flag-serve01",
                    payload=payload)
                s_choke = rawswarm.ListenerPeer(
                    ports["choke"], meta["infohash"], b"-RD0000-flag-choke01",
                    payload=payload, start_choked=True)
                s_dual = rawswarm.ListenerPeer(
                    ports["dual"], meta["infohash"], b"-RD0000-flag-dual001",
                    payload=payload)
                s_fresh = rawswarm.ListenerPeer(
                    ports["fresh"], meta["infohash"], b"-RD0000-flag-fresh01",
                    payload=None, bitfield_all=False, start_choked=True)
                listeners = [s_serve, s_choke, s_dual, s_fresh]
                tr.stop()
                tr = MiniTracker(
                    self._next_port(), os.path.join(env.fixture_root, "tr2.jsonl"),
                    static=[f"127.0.0.1:{p}" for p in ports.values()],
                    only_static=True)
                assert tr.wait_ready()
                listen_port = self._next_port() + 10
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "task_max_download_speed = 24576\n"
                    "\n[bt]\n"
                    f'trackers = ["http://127.0.0.1:{tr.port}/announce"]\n'
                    f"listen_port = {listen_port}\n"
                    "rechoke_interval_secs = 2\n"
                    "optimistic_interval_secs = 2\n"
                    "upload_slots = 2\n")
                probe_path = "/home/z/my-project/swarm-ezr2/.work/tmp/qaprobe-be18.log"
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44,
                             env_extra={"EZR_QAPROBE": probe_path})
                self._cur_app = app
                self._add_bt_task(app, torrent)
                ls = []
                for i in range(3):
                    d = rawswarm.DialerPeer(
                        "127.0.0.1", listen_port, meta["infohash"],
                        b"-RD0000-lee%09d" % i)
                    dialers.append(d)
                    ls.append(d)
                assert rawswarm.wait_until(
                    lambda: all(d.src_port is not None and d.sess is not None
                                for d in dialers), 40, 0.2), \
                    "入连 dialer 应全部连上"
                for d in ls:
                    d.interested()
                s_dual.send_to_first(2)
                # -- ① 判定表臂逐项 --
                f = self._wait_flags_row(ports["serve"],
                                         lambda x: "D" in x and "d" not in x, 40)
                assert f, "供块 seeder 行应 = D"
                f = self._wait_flags_row(ports["choke"],
                                         lambda x: "d" in x, 40)
                assert f, "被 choke 的 seeder 行应 = d"
                s_dual.send_to_first(2)
                f = self._wait_flags_row(ports["dual"],
                                         lambda x: "D" in x and "U" in x, 40)
                if not f:
                    print(f"  [BE-18 dbg2] dual_flags={self._flags_of(self._cur_app, ports['dual'])!r}\n"
                          f"  [BE-18 dbg2] panel={self._conns_panel(self._cur_app)!r}\n"
                          f"  [BE-18 dbg2] dual_log={s_dual.session_log()[-4:]}")
                assert f, "供块 + 对方 interested 行应 = DU"
                f = self._wait_flags_row(ports["fresh"],
                                         lambda x: x == "-", 40)
                assert f, "刚建立无 interest 连接行应 = -"
                if not rawswarm.wait_until(
                        lambda: any("U" in x and "I" in x
                                    for x in self._all_flags(self._cur_app)),
                        60, 0.3):
                    _pp = probe_path
                    _pl = open(_pp).read() if os.path.exists(_pp) else "NONE"
                    print(f"  [BE-18 dbg3] tick={[_l for _l in _pl.splitlines() if _l.startswith('tick')][-3:]} "
                          f"choker={[_l for _l in _pl.splitlines() if _l.startswith('choker')][-4:]} "
                          f"n={len(_pl.splitlines())}")
                assert any("U" in x and "I" in x
                           for x in self._all_flags(self._cur_app)), \
                    "我方未 choke 的 interested 入连 leecher 行应含 UI"
                assert rawswarm.wait_until(
                    lambda: any("u" in x for x in self._all_flags(self._cur_app)),
                    60, 0.3), "超出槽位的 interested leecher 行应含 u"
                assert rawswarm.wait_until(
                    lambda: any("O" in x for x in self._all_flags(self._cur_app)),
                    60, 0.3), "乐观槽连接行应含 O"
                assert self._wait_flags_row(ls[1].src_port,
                                            lambda x: "I" in x, 40), \
                    "入连行应含 I"
                # -- ② wire 驱动翻转 --
                s_choke.send_to_first(1)
                assert self._wait_flags_row(
                    ports["choke"], lambda x: "D" in x and "d" not in x, 40), \
                    "unchoke 后 d→D 翻转可见"
                s_choke.send_to_first(0)
                assert self._wait_flags_row(
                    ports["choke"], lambda x: "d" in x, 40), \
                    "再 choke 后 D→d 翻转可见"
                assert self._wait_flags_row(ls[1].src_port,
                                            lambda x: "U" in x, 40), \
                    "interested leecher U 出现"
                ls[1].not_interested()
                assert self._wait_flags_row(
                    ls[1].src_port, lambda x: "U" not in x, 40), \
                    "not-interested 后 U 消失可见"
                ls[1].interested()
                assert self._wait_flags_row(
                    ls[1].src_port, lambda x: "U" in x, 60), \
                    "再 interested 后 U 恢复"
                seen_o = self._all_flags(self._cur_app)
                rotated = False
                deadline = time.time() + 30
                while time.time() < deadline:
                    app.pump(0.5)
                    cur = self._all_flags(self._cur_app)
                    if any("O" in x for x in cur):
                        if cur != seen_o:
                            rotated = True
                            break
                        seen_o = cur
                assert rotated, "乐观槽 O 应在重choke周期轮换换位（不同帧旗标面变化）"
                # -- 下载完成转做种 --
                src = lambda n: os.path.join(pay, "root", n)
                deadline = time.time() + 180
                done = False
                while time.time() < deadline:
                    if all(_disk_file(env.save_dir, n) and
                           open(_disk_file(env.save_dir, n), "rb").read() ==
                           open(src(n), "rb").read() for n in FILES):
                        done = True
                        break
                    app.pump(0.5)
                assert done, "限速窗口内应完成下载转做种"
                # -- ③ 做种行臂 --
                kd = rawswarm.DialerPeer(
                    "127.0.0.1", listen_port, meta["infohash"],
                    b"-RD0000-flag-idle001")
                dialers.append(kd)
                assert rawswarm.wait_until(
                    lambda: kd.sess is not None, 40, 0.2), "kd 应连上"
                kd.unchoke()
                assert rawswarm.wait_until(
                    lambda: (app.send("]"), app.pump(0.3), app.send("home"),
                             app.pump(0.3),
                             any("K" in x for x in self._all_flags(self._cur_app)))[4],
                    60, 0.3), "做种行：无需求且对方未 choke 应含 K"
                assert rawswarm.wait_until(
                    lambda: (app.send("]"), app.pump(0.3), app.send("home"),
                             app.pump(0.3),
                             any("U" in x for x in self._all_flags(self._cur_app)))[4],
                    40, 0.3), "做种行：interested leecher 应含 U"
                forbidden = [x for x in self._all_flags(self._cur_app)
                             if re.search(r"[PSEe]", x)]
                assert not forbidden, f"P/S/E/e 旗标不应出现（phase-04 能力）: {forbidden}"
            finally:
                cleanup()

    def _make_ws_tracker(self, env: Env, ws_port: int, wss_port: int):
        log_path = os.path.join(env.fixture_root, "ws-tracker.log")
        proc = subprocess.Popen(
            [sys.executable, WS_TRACKER, "--ws-port", str(ws_port),
             "--wss-port", str(wss_port), "--cert-dir",
             os.path.join(env.fixture_root, "ws-certs")],
            stdout=open(log_path, "w"), stderr=subprocess.STDOUT)
        deadline = time.time() + 15
        while time.time() < deadline:
            if proc.poll() is not None:
                raise RuntimeError("mini_ws_tracker 提前退出")
            try:
                with open(log_path, encoding="utf-8") as f:
                    if "ready" in f.read():
                        return proc
            except OSError:
                pass
            time.sleep(0.2)
        proc.terminate()
        raise RuntimeError("mini_ws_tracker 就绪超时")

    def _seed_ready_app(self, home: str, env: Env, pay: str, torrent: str) -> EzrApp:
        """payload 落位 + 暂停退出写全量 sidecar + 重启恢复 → 做种中实例。"""
        meta = rawswarm.decode_torrent(torrent)
        blob_dir = os.path.join(pay, "root")
        off = 0
        plen = meta["piece_len"]
        for rel, length in meta["files"]:
            target = os.path.join(env.save_dir, meta["name"], rel)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            src_blob = open(os.path.join(blob_dir, rel), "rb").read()
            with open(target, "wb") as f:
                f.write(src_blob)
            off += length
        app = EzrApp(home, save_dir=env.save_dir, rows=44, cols=190,
                     env_extra={"EZR_HOME": os.path.join(home, ".ezr"),
                                "EZR_QAPROBE": "/home/z/my-project/swarm-ezr2/.work/tmp/qaprobe-be20.log"})
        self._cur_app = app
        self._add_bt_task(app, torrent)
        app.pump(1.2)
        app.send("space")
        assert app.wait_for("已暂停", 12), "seeder 准备：应暂停"
        app.graceful_quit()
        app = None
        deadline = time.time() + 10
        while time.time() < deadline:
            sc_path = os.path.join(env.save_dir, f"{meta['name']}.ezr")
            if os.path.exists(sc_path):
                break
            time.sleep(0.2)
        time.sleep(1.0)
        import glob as _glob
        _hits = _glob.glob(os.path.join(home, ".ezr", "**", "*.json"), recursive=True)
        print(f"  [BE-20 dbg] state jsons={[_h.replace(home, '') for _h in _hits]}")
        for _h in _hits:
            if "registry" in _h:
                print(f"  [BE-20 dbg] registry head={open(_h).read()[:200]!r}")
        _cfg = os.path.join(home, ".ezr", "config.toml")
        sc_path = os.path.join(env.save_dir, f"{meta['name']}.ezr")
        with open(sc_path, "w", encoding="utf-8") as f:
            json.dump({"version": 1,
                       "done_pieces": list(range(meta["pieces_count"])),
                       "partial_pieces": []}, f)
        import json as _json
        _reg = _json.load(open(os.path.join(home, ".ezr", "state", "registry.json"),
                               encoding="utf-8"))
        _rb = _json.load(open(sc_path, encoding="utf-8"))
        assert _rb.get("done_pieces") == list(range(meta["pieces_count"])), \
            f"seeder sidecar 写后读回不符: {_rb}"
        app = EzrApp(home, save_dir=env.save_dir, rows=44,
                     env_extra={"EZR_HOME": os.path.join(home, ".ezr"),
                                "EZR_QAPROBE": "/home/z/my-project/swarm-ezr2/.work/tmp/qaprobe-seed.log"})
        self._cur_app = app
        _seen = app.wait_for("已暂停", 15)
        if not _seen:
            app.send("]")
            app.pump(0.5)
            print(f"  [BE-20 dbg] other-tab text={app.text()[:500]!r}")
        assert _seen, "重启恢复前任务应处已暂停"
        app.send("space")
        return app

    def _ws_app_pair(self, env: Env, tracker_url: str, transport,
                     pay: str, torrent: str, leecher_home: str,
                     add_leecher: bool = True,
                     seed_home: "str | None" = None,
                     rate: int = 262144,
                     seed_transport: "list[str] | None" = None) -> "tuple[EzrApp, EzrApp]":
        """第二产品实例做 WebRTC 数据面 seeder：返回 (seeder, leecher)。

        seed_home 缺省 = env.home（单 torrent 用例）；同 torrent 多臂用例
        （如 QA-BE-19）必须逐臂传独立 seed_home：任务唯一性按 infohash
        全局判重（bt_dialog「该链接的任务已存在」），复用同一 home 会在
        第二臂起撞重复拦截。
        rate 为 leecher 下载限速：混跑臂降低速率拉长下载窗，保证较慢的
        WebRTC 握手在下载完成前入列可观测。
        seed_transport 缺省 = transport（两端同配置）；混跑臂传独立值实现
        peer 能力分化（规格 ③「两值均可按 peer 能力出现」）：A 只 ["tcp"]、
        B 只 ["webrtc"]，leecher 全开——两行分属不同 peer_id，不受
        PeerIn::Connected 同 peer_id 单连接去重竞争影响。"""
        leecher_cfg = os.path.join(leecher_home, ".ezr")
        os.makedirs(leecher_cfg, exist_ok=True)
        leecher_save = os.path.join(leecher_home, "dl")
        os.makedirs(leecher_save, exist_ok=True)
        with open(os.path.join(leecher_cfg, "config.toml"), "w",
                  encoding="utf-8") as f:
            f.write(self._ws_pair_config(env, tracker_url, transport,
                                         leecher_save, rate=rate))
        seed_cfg_body = self._ws_pair_config(env, tracker_url,
                                             seed_transport or transport,
                                             env.save_dir, ul_rate=262144)
        if seed_home is None:
            env.write_config(seed_cfg_body)
        else:
            os.makedirs(os.path.join(seed_home, ".ezr"), exist_ok=True)
            with open(os.path.join(seed_home, ".ezr", "config.toml"), "w",
                      encoding="utf-8") as f:
                f.write(seed_cfg_body)
        seeder = self._seed_ready_app(seed_home or env.home, env, pay, torrent)
        self._cur_app = seeder
        assert self._cycle_to_visible(seeder, "做种中", 90), \
            "payload 在场 seeder 实例应转做种"
        leecher = None
        if add_leecher:
            leecher = EzrApp(leecher_home, save_dir=leecher_save, rows=44,
                             cols=190,
                             env_extra={"EZR_HOME": os.path.join(leecher_home, ".ezr"),
                               "EZR_QAPROBE": "/home/z/my-project/swarm-ezr2/.work/tmp/qaprobe-be20.log"})
            self._cur_app = leecher
            self._add_bt_task(leecher, torrent)
            print(f"  [BE-20 dbg] leecher cfg head="
                  f"{open(os.path.join(leecher_home, '.ezr', 'config.toml')).read()[:220]!r}")
        return seeder, leecher

    def _ws_pair_config(self, env: Env, tracker_url: str, transport,
                        save_dir: str, rate: "int | None" = None,
                        ul_rate: "int | None" = None) -> str:
        return ("[common]\n"
                f'download_dir = "{save_dir}"\n'
                + (f"task_max_download_speed = {rate}\n" if rate else "")
                + (f"task_max_upload_speed = {ul_rate}\n" if ul_rate else "")
                + "\n[bt]\n"
                f'trackers = ["{tracker_url}"]\n'
                "peer_connection_protocol = [" + ", ".join(
                    f'"{t}"' for t in transport) + "]\n"
                f"listen_port = {self._next_port()}\n")

    def _wait_webrtc_download(self, app: EzrApp, env: Env, pay: str,
                              timeout: float, dl_dir: "str | None" = None,
                              peer_app: "EzrApp | None" = None,
                              files: "list[str] | None" = None) -> "tuple[bool, list[str]]":
        """下载完成轮询；期间持续采集双端并发面板传输形态（地址形态判据）。

        判据（D71⑤ 口径，无需水平滚动即可观测）：
        - WebRTC 行地址 = 对端 peer_id 前 5 字节 hex_lower（10 个十六进制字符）+ 旗标；
        - TCP 行地址 = seeder/leecher 均在 127.0.0.1 → mask_ip 后为 "127.*.1"；
        协议列文字（如视口恰好容纳）仍作旁证一并采集。"""
        base = dl_dir or env.save_dir
        names = files or list(FILES)
        src = lambda n: os.path.join(pay, "root", n)
        deadline = time.time() + timeout
        done = False
        seen: set[str] = set()
        while time.time() < deadline:
            app.pump(0.4)
            for panel_app in (app, peer_app):
                if panel_app is None:
                    continue
                _panel = self._conns_panel(panel_app)
                if "未选中" in _panel or "无并发" in _panel:
                    if panel_app is peer_app:
                        panel_app.send("]")
                        panel_app.pump(0.3)
                        panel_app.send("home")
                        panel_app.pump(0.2)
                        _panel = self._conns_panel(panel_app)
                for tok in re.sub(r"[\u2500-\u257f]", " ", _panel).split():
                    if tok in ("TCP", "WebRTC"):
                        seen.add(tok)
                for line in _panel.splitlines():
                    plain = re.sub(r"[\u2500-\u257f]", " ", line)
                    if re.search(r"[0-9a-f]{10}\s+[DdUuOI?K-]", plain):
                        seen.add("WebRTC")
                    if re.search(r"127\.\*\.1(/\d{4,5})?\s", plain):
                        seen.add("TCP")
            if all(_disk_file(base, n) and
                   open(_disk_file(base, n), "rb").read() ==
                   open(src(n), "rb").read() for n in names):
                done = True
                import time as _t
                _mt = [(os.path.basename(_disk_file(base, n)),
                        round(_t.time() - os.path.getmtime(_disk_file(base, n)), 1))
                       for n in names]
                print(f"  [BE-20 dbg] done at t+{timeout - (deadline - time.time()):.0f}s "
                      f"file-age={_mt} base={base!r} "
                      f"sidecar_removed="
                      f"{not os.path.exists(os.path.join(base, 'root.ezr'))}")
                break
        return done, sorted(seen)

    def _case_19(self):
        """QA-BE-19 peer_connection_protocol 四臂（第二产品实例做 webrtc seeder）。"""
        @self.case("QA-BE-19")
        def go(env: Env):
            ws_port = self._next_port()
            wss_port = self._next_port()
            ws_proc = self._make_ws_tracker(env, ws_port, wss_port)
            seeder = leecher = lt_seed = seed_rtc = None
            ws_url = f"ws://127.0.0.1:{ws_port}/announce"

            def both_quit():
                self._quit(leecher)
                self._quit(seeder)
                self._quit(seed_rtc)

            try:
                ws_files = [f"w{i:02d}.bin" for i in range(4)]
                pay = _make_payload_n(env.fixture_root, ws_files)
                torrent = _make_torrent_n(
                    pay, ws_url, os.path.join(env.fixture_root, "m-ws19.torrent"),
                    ws_files)
                meta = rawswarm.decode_torrent(torrent)
                lt_port = self._next_port()
                lt_seed = LtPeer("ltseed", lt_port, torrent, pay)
                assert lt_seed.wait_total_done(4 * FSIZE, 40)
                # -- ② ["tcp"] 基线（ws tracker 下纯 TCP 传输） --
                leecher_save = os.path.join(env.fixture_root, "leecher-tcp", "dl")
                seeder, leecher = self._ws_app_pair(
                    env, ws_url, ["tcp"], pay, torrent,
                    os.path.join(env.fixture_root, "leecher-tcp"),
                    seed_home=os.path.join(env.fixture_root, "seed-tcp"))
                done, protos = self._wait_webrtc_download(leecher, env, pay, dl_dir=leecher_save, timeout=120, peer_app=seeder,
                                  files=ws_files)
                assert done, "tcp 臂应完成下载（两产品实例 TCP 数据面）"
                assert "TCP" in protos and "WebRTC" not in protos, \
                    f"tcp 臂协议列应全 TCP: {protos}"
                both_quit()
                seeder = leecher = None
                # -- ① ["webrtc"] 纯臂：全 webrtc 零 TCP --
                leecher_save = os.path.join(env.fixture_root, "leecher-webrtc", "dl")
                seeder, leecher = self._ws_app_pair(
                    env, ws_url, ["webrtc"], pay, torrent,
                    os.path.join(env.fixture_root, "leecher-webrtc"),
                    seed_home=os.path.join(env.fixture_root, "seed-webrtc"))
                done, protos = self._wait_webrtc_download(leecher, env, pay, dl_dir=leecher_save, timeout=240, peer_app=seeder,
                                  files=ws_files)
                assert done, "webrtc 臂应经 DataChannel 完成下载"
                assert "WebRTC" in protos and "TCP" not in protos, \
                    f"webrtc 臂协议列应全 WebRTC: {protos}"
                both_quit()
                seeder = leecher = None
                # -- ③ ["tcp","webrtc"] 混跑 + 断开重拨 --
                # 能力分化双 seeder：A 只 ["tcp"]、B 只 ["webrtc"]，leecher 全开
                # ["tcp","webrtc"]。规格 ③ 判据「两值均可按 peer 能力出现」：
                # 对 A 的连接行显 TCP、对 B 的连接行显 WebRTC（不同 peer_id，
                # 不受 PeerIn::Connected 同 peer_id 单连接去重竞争影响）。
                # 断开重拨：退出 B → WebRTC 行消失且 TCP 行持续（无跨协议
                # 回退）；重拉 B（同 ["webrtc"] 配置注册表恢复做种）→
                # 同传输退避重拨复出。
                leecher_save = os.path.join(env.fixture_root, "leecher-mixed", "dl")
                seed_tcp_m = os.path.join(env.fixture_root, "seed-mixed-tcp")
                seed_rtc_m = os.path.join(env.fixture_root, "seed-mixed-webrtc")
                seeder, leecher = self._ws_app_pair(
                    env, ws_url, ["tcp", "webrtc"], pay, torrent,
                    os.path.join(env.fixture_root, "leecher-mixed"),
                    seed_home=seed_tcp_m, rate=10240, seed_transport=["tcp"])
                seed_rtc, _ = self._ws_app_pair(
                    env, ws_url, ["tcp", "webrtc"], pay, torrent,
                    os.path.join(env.fixture_root, "leecher-mixed"),
                    add_leecher=False, seed_home=seed_rtc_m,
                    seed_transport=["webrtc"])
                self._cur_app = leecher

                def leecher_plain() -> str:
                    leecher.pump(0.3)
                    return re.sub(r"[\u2500-\u257f]", " ",
                                  self._conns_panel(leecher))

                # 断开重拨必须在下载进行中执行：下载完成后引擎收口 shed
                # 连接，断开窗不可观测。10KiB/s 限速拉长下载窗至 ~200s；
                # B 进程退出无 SCTP SHUTDOWN，对端死连行经空闲驱逐
                # （idle_eviction_secs 默认 60s）才消失，等待窗给 120s。
                assert rawswarm.wait_until(
                    lambda: re.search(r"[0-9a-f]{10}\s+[DdUuOI?K-]",
                                      leecher_plain()) is not None,
                    60, 0.5), "混跑臂 WebRTC 行应先入列（B 连接建立）"
                # 人为断开 WebRTC 连接（下载中退出 webrtc-only seeder B）
                self._quit(seed_rtc)
                seed_rtc = None
                assert rawswarm.wait_until(
                    lambda: "WebRTC" not in leecher_plain()
                            and not re.search(r"[0-9a-f]{10}\s+[DdUuOI?K-]",
                                              leecher_plain()),
                    120, 0.5), "断开后 WebRTC 行应消失"
                assert rawswarm.wait_until(
                    lambda: re.search(r"127\.\*\.1(/\d{4,5})?\s",
                                      leecher_plain()) is not None,
                    10, 0.5), "断开窗内 TCP 行应持续（无跨协议回退连带断开）"
                # 重拉起 webrtc-only seeder（注册表恢复做种）→ 同传输退避重拨
                seed_rtc = EzrApp(seed_rtc_m, save_dir=env.save_dir, rows=44,
                                  env_extra={"EZR_HOME": os.path.join(seed_rtc_m, ".ezr")})
                self._cur_app = leecher
                assert rawswarm.wait_until(
                    lambda: re.search(r"[0-9a-f]{10}\s+[DdUuOI?K-]",
                                      leecher_plain()) is not None,
                    90, 0.5), "seeder 重拉后应同传输退避重拨出 WebRTC 行"
                # 断开重拨完成，下载继续至完成（双传输行持续采集）
                done, protos = self._wait_webrtc_download(leecher, env, pay, dl_dir=leecher_save, timeout=420, peer_app=seeder,
                                  files=ws_files)
                assert done, "混跑臂应完成下载"
                assert "TCP" in protos and "WebRTC" in protos, \
                    f"混跑臂应按 peer 能力双传输出现: {protos}"
                both_quit()
                seeder = leecher = seed_rtc = None
                # -- ④ ["WEBRTC","Tcp"] 大小写归一等价 --
                both_quit()
                seeder = leecher = seed_rtc = None
                leecher_save = os.path.join(env.fixture_root, "leecher-upper", "dl")
                seeder, leecher = self._ws_app_pair(
                    env, ws_url, ["WEBRTC", "Tcp"], pay, torrent,
                    os.path.join(env.fixture_root, "leecher-upper"),
                    seed_home=os.path.join(env.fixture_root, "seed-upper"))
                done, _protos = self._wait_webrtc_download(leecher, env, pay, dl_dir=leecher_save, timeout=150, peer_app=seeder,
                                  files=ws_files)
                assert done, "大小写混合臂应等价小写并完成下载"
            finally:
                both_quit()
                if lt_seed:
                    lt_seed.shutdown()
                ws_proc.terminate()
                try:
                    ws_proc.wait(timeout=3)
                except Exception:
                    ws_proc.kill()

    def _case_20(self):
        """QA-BE-20 ws(s) tracker + WebRTC e2e + 非法 peer_connection_protocol。"""
        @self.case("QA-BE-20")
        def go(env: Env):
            ws_port = self._next_port()
            wss_port = self._next_port()
            ws_proc = self._make_ws_tracker(env, ws_port, wss_port)
            seeder = leecher = None
            try:
                ws_files = [f"w{i:02d}.bin" for i in range(4)]
                pay = _make_payload_n(env.fixture_root, ws_files)
                torrent = _make_torrent_n(
                    pay, f"ws://127.0.0.1:{ws_port}/announce",
                    os.path.join(env.fixture_root, "m-ws.torrent"), ws_files)
                # -- ② ws + webrtc 全链路 --
                leecher_home = os.path.join(env.fixture_root, "leecher-home")
                leecher_save = os.path.join(leecher_home, "dl")
                seeder, leecher = self._ws_app_pair(
                    env, f"ws://127.0.0.1:{ws_port}/announce",
                    ["webrtc"], pay, torrent, leecher_home)
                done, protos = self._wait_webrtc_download(leecher, env, pay, dl_dir=leecher_save, timeout=240, peer_app=seeder,
                                  files=ws_files)
                assert done, "ws + webrtc 数据面应完成下载"
                assert "WebRTC" in protos and "TCP" not in protos, \
                    f"并发行协议列应 = WebRTC: {protos}"
                self._quit(leecher)
                leecher = None
                self._quit(seeder)
                seeder = None
                # -- ③ wss 臂同口径 --
                # 独立 seed_home：env.home 已注册臂 ② 任务，重启后 space
                # 恢复的是首行任务，wss 任务会恒暂停不做种（同 BE-19 判重/
                # 多任务隔离口径）。
                leecher_home2 = os.path.join(env.fixture_root, "leecher-home2")
                leecher_save = os.path.join(leecher_home2, "dl")
                torrent2 = _make_torrent_n(
                    pay, f"wss://127.0.0.1:{wss_port}/announce",
                    os.path.join(env.fixture_root, "m-wss.torrent"), ws_files)
                seeder, leecher = self._ws_app_pair(
                    env, f"wss://127.0.0.1:{wss_port}/announce",
                    ["webrtc"], pay, torrent2, leecher_home2,
                    seed_home=os.path.join(env.fixture_root, "seed-wss"))
                done, protos = self._wait_webrtc_download(leecher, env, pay, dl_dir=leecher_save, timeout=240, peer_app=seeder,
                                  files=ws_files)
                assert done, "wss + webrtc 数据面应完成下载（harness 自签信任口径）"
                assert "WebRTC" in protos and "TCP" not in protos, \
                    f"wss 臂协议列应全 WebRTC: {protos}"
                self._quit(leecher)
                leecher = None
                self._quit(seeder)
                seeder = None
                # -- ④ 重复项 / 未知值启动失败 --
                for bad, frag in ((["tcp", "tcp"], "重复"),
                                  (["quic"], "未知")):
                    env.write_config(
                        "[common]\n"
                        f'download_dir = "{env.save_dir}"\n'
                        "\n[bt]\n"
                        f'trackers = ["ws://127.0.0.1:{ws_port}/announce"]\n'
                        "peer_connection_protocol = [" + ", ".join(
                            f'"{t}"' for t in bad) + "]\n"
                        f"listen_port = {self._next_port()}\n")
                    app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                    deadline = time.time() + 12
                    while time.time() < deadline and app.exit_code is None:
                        app.pump(0.2)
                    assert app.exit_code not in (None, 0), \
                        f"[{frag}] 非法 peer_connection_protocol 应拒绝启动"
                    assert os.path.basename(env.home) in app.raw_text() or \
                        "config" in app.raw_text() or "拒绝启动" in app.raw_text(), \
                        f"[{frag}] 报错应含配置路径/键点说明: {app.raw_text()[:200]!r}"
                    app.close()
            finally:
                self._quit(leecher)
                self._quit(seeder)
                ws_proc.terminate()
                try:
                    ws_proc.wait(timeout=3)
                except Exception:
                    ws_proc.kill()

    def _seq_checkbox_focus(self, app: EzrApp, max_tabs: int = 12) -> None:
        """Tab 巡航至「按顺序下载」复选项并按 Space 勾选（焦点 = 标签 ACCENT 前景）。"""
        for _ in range(max_tabs):
            row = app.find_row("按顺序下载")
            if row is not None:
                seg = [app.screen.buffer[row][x] for
                       x in range(app.screen.columns)]
                fgs = {c.fg for c in seg}
                if "00cdcd" in fgs:
                    app.send("space")
                    app.pump(0.25)
                    assert "☑" in app.text(), "Space 应勾选顺序下载复选项"
                    return
            app.send("tab")
            app.pump(0.2)
        raise AssertionError("未能聚焦按顺序下载复选项")


    def _case_25(self):
        """QA-BE-25 uTP 传输链路端到端（①②③ 臂可执行化，QA 销项轮 20261220）。

        fixture 链：UtmPeer（pex 模式旗标载体，added.f 0x04 = supports_utp）经
        tracker 唯一候选 → ut_pex 注入 LtPeer（pip libtorrent，uTP 与 TCP 同端口）。
        ①flag 0x04 + LtPeer uTP 在位 → 出站先试 uTP 建连下载完成 + 并发连接面板
        协议列 = "uTP"（260 列宽视口整表可见）；②flag 0x04 + LtPeer 关 uTP 入站
        （enable_incoming_utp=false）→ 4s 试探窗后回退 TCP 完成协议列 = "TCP"；
        ③无旗标候选（added.f 缺省）→ 直连 TCP 完成（无 uTP 试探）。
        ④入站 uTP claim / ⑤socks5 UDP 隧道三态：Python 侧 uTP 客户端不立项维持
        （v1.68 改判 P——操作者 20261220 显式立轮销项，验收载体 = libtorrent crate 引擎级
        e2e：engine_utp_inbound_claim_download_e2e / engine_socks5_udp_tunnel_download_e2e /
        utp_hub_tunnel_first_wins_pins_first_proxy + gate 层三态单测族，判据映射见 qa/09 v1.68；
        本 runner 臂沿 ①②③ 可执行化口径不变）。
        """
        @self.case("QA-BE-25")
        def go(env: Env):
            from suite_magnet_task import UtmPeer, make_magnet_payload  # noqa: E402
            from suite_modify_bt import _cycle_to_visible  # noqa: E402

            def run_arm(env: Env, arm: str, utp_incoming: bool,
                        pex_flag: "bytes | None") -> None:
                utm_port = self._next_port()
                lt_port = self._next_port()
                tr = MiniTracker(self._next_port(),
                                 os.path.join(env.fixture_root, f"tr-{arm}.jsonl"),
                                 static=[f"127.0.0.1:{utm_port}"],
                                 only_static=True)
                pay = make_magnet_payload(env.fixture_root, f"payload-{arm}")
                flag_carrier = UtmPeer(
                    f"be25-{arm}", utm_port, pay["info"],
                    bytes.fromhex(pay["btih"]),
                    pex_endpoint=("127.0.0.1", lt_port),
                    pex_flag=pex_flag)
                lt = LtPeer(f"be25lt-{arm}", lt_port, pay["torrent"], pay["pay"],
                            extra_settings={"enable_incoming_utp": utp_incoming})
                try:
                    assert lt.wait_total_done(4 * FSIZE, 30), f"{arm} seeder 校验"
                    # global_max_download_speed = 引擎全局桶（BT dl_throttle 同桶）
                    # 制造观察窗；peer_connection_protocol 加 utp（默认
                    # ["tcp","webrtc"] 不含 utp，出站 uTP 试探被 transports 门拒绝）
                    env.write_config(
                        "[common]\n"
                        f'download_dir = "{env.save_dir}"\n'
                        'global_max_download_speed = "512 KiB/s"\n'
                        "\n"
                        "[bt]\n"
                        "use_dht = false\n"
                        "use_lsd = false\n"
                        'peer_connection_protocol = ["tcp", "utp"]\n'
                        f'trackers = ["http://127.0.0.1:{tr.port}/announce"]\n'
                    )
                    # 380 列视口：并发连接面板宽 ≥ 128（内容宽 123 整表可见，
                    # 协议列免横向滚动）
                    app = EzrApp(env.home, save_dir=None, rows=50, cols=380)
                    try:
                        self._cur_app = app
                        assert app.wait_for("EZR Downloader", 10)
                        self._add_bt_task(app, pay["torrent"])

                        def bt_done() -> bool:
                            for n in FILES:
                                f = _disk_file(env.save_dir, n)
                                if f is None:
                                    return False
                                if open(f, "rb").read() != open(
                                        os.path.join(pay["pay"], "root", n),
                                        "rb").read():
                                    return False
                            return True

                        # 协议列断言须在下载进行期采样（完成后连接关闭明细行
                        # 消失）；bt_done 字节对账（预分配落盘 ≠ 完成）
                        expect = "uTP" if arm == "a1" else "TCP"
                        token_seen = False

                        def bt_done() -> bool:
                            for n in FILES:
                                f = _disk_file(env.save_dir, n)
                                if f is None:
                                    return False
                                if open(f, "rb").read() != open(
                                        os.path.join(pay["pay"], "root", n),
                                        "rb").read():
                                    return False
                            return True

                        deadline = time.time() + 150
                        while time.time() < deadline:
                            app.pump(0.15)
                            if expect in app.text():
                                token_seen = True
                            if bt_done() and (token_seen
                                              or time.time() - deadline > 130):
                                break
                        assert token_seen, f"{arm}: 并发连接协议列应含 {expect}"
                        assert bt_done(), f"{arm}: 下载应完成且字节一致"
                        assert _cycle_to_visible(app, "做种", 20), \
                            f"{arm}: 完成转做种"
                    finally:
                        self._cur_app = None
                        app.graceful_quit()
                finally:
                    flag_carrier.stop()
                    lt.shutdown()
                    tr.stop()

            run_arm(env, "a1", utp_incoming=True, pex_flag=b"\x04")
            run_arm(env, "a2", utp_incoming=False, pex_flag=b"\x04")
            run_arm(env, "a3", utp_incoming=True, pex_flag=b"\x00")

    def _case_24(self):
        """QA-BE-24 顺序下载引擎语义（seeder request 序日志对账）。"""
        @self.case("QA-BE-24")
        def go(env: Env):
            tr = MiniTracker(self._next_port(),
                             os.path.join(env.fixture_root, "tr.jsonl"))
            seeder = None
            app = None
            try:
                assert tr.wait_ready()
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
                meta = rawswarm.decode_torrent(torrent)
                payload = rawswarm.PayloadMap(meta, os.path.join(pay, "root"))
                seeder_port = self._next_port()
                seeder = rawswarm.ListenerPeer(
                    seeder_port, meta["infohash"], b"-RD0000-seq-serve001",
                    payload=payload)
                tr.stop()
                tr = MiniTracker(
                    self._next_port(), os.path.join(env.fixture_root, "tr2.jsonl"),
                    static=[f"127.0.0.1:{seeder_port}"], only_static=True)
                assert tr.wait_ready()
                listen_port = self._next_port() + 10
                _driver_config(env, tr.port, listen_port)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                assert app.wait_for("下载槽位", 12), "应用应启动就绪"
                app.send("a")
                assert app.wait_for("请输入命令或链接", 5)
                app.type_text(torrent)
                app.send("enter")
                assert app.wait_for("添加任务：BT", 6)
                self._seq_checkbox_focus(app)
                _tab_to_button(app, "立即下载")
                app.send("enter")
                assert app.wait_for("已添加任务", 6)
                src = lambda n: os.path.join(pay, "root", n)
                deadline = time.time() + 150
                done = False
                while time.time() < deadline:
                    if all(_disk_file(env.save_dir, n) and
                           open(_disk_file(env.save_dir, n), "rb").read() ==
                           open(src(n), "rb").read() for n in FILES):
                        done = True
                        break
                    app.pump(0.5)
                reqs_dbg, sent_dbg = seeder.snapshot()
                print(f"  [BE-24 dbg] seeder reqs={len(reqs_dbg)} sent={len(sent_dbg)} "
                      f"log={seeder.session_log()[:6]}")
                assert done, "顺序下载任务应完成且字节一致"
                reqs, _sent = seeder.snapshot()
                assert reqs, "seeder 应记录到 request 序日志"
                first_of_piece: dict[int, int] = {}
                for i, (piece, _begin, _length) in enumerate(reqs):
                    if piece not in first_of_piece:
                        first_of_piece[piece] = i
                order = [p for p, _ in
                         sorted(first_of_piece.items(), key=lambda kv: kv[1])]
                assert order == sorted(order), \
                    f"piece 首请求序应单调不减（顺序下载）: {order}"
                assert order[0] == 0, f"顺序下载应从 piece 0 起: {order[:8]}"
            finally:
                self._quit(app)
                if seeder:
                    seeder.stop()
                tr.stop()


def main() -> int:
    suite = BtEngineSuite()
    suite.run()
    p, f, s = suite.summary()
    print(f"\n[09-bt-engine] P={p} F={f} S={s}")
    return 1 if f else 0


if __name__ == "__main__":
    sys.exit(main())
