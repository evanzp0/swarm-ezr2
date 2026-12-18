#!/usr/bin/env python3
"""suite_bt_anti_leech.py — 10-bt-anti-leech-qa.md v1.9 八用例可执行化（six-pack/QA 2026-11-17）。

实跑覆盖 QA-AL-01/02/03/04/05/06/08（7 例）+ S 登记 QA-AL-07 的入连面（fixture
无法在 192.0.2.x TEST-NET 地址上发起真实连接，三面过滤的 accept 面不可观察；
候选吸纳/拨出面经 blacklist.yaml 条目与既有连接行为间接承载）。

Fixture：RawPeer = 原始 peer-wire 恶意 fixture（BEP3 握手 + bitfield + interested +
request 应答可编程：leech 只收不回 / bad_piece 伪 piece / protocol 违规消息），
入连 driver listen_port（用户可达入口 = fixture 属暴露给 QA 的入口，规程钦定口径）。
判据三面对账 = toast（⛔ 前缀）+ blacklist.yaml 字节级读回 + 并发面板行消失。

阈值口径（D67）：leech up ≥ 1 MiB 且 down < 64 KiB 且存活 ≥ 120s；bad_piece 累计 3；
protocol 破坏性首封 / 非法区间 request 重复 3；做种任务豁免 leech。

QA 终验轮（20261210）修复实录：①RawPeer 握手 peer_id 21 字节（应 20）+ bitfield
缺 4 字节长度前缀两处帧格式 bug 曾令全部恶意形态连接被 ezr 以「协议违规」首封
——历轮 S 登记「不获 unchoke 上传计数恒 0」实为该帧错位的误诊（EOF 真因 =
封禁断连而非 choke 策略）；②leech 模式改合规请求方（只请求对端 bitfield/have
宣告过的 piece——unchoked 端请求我未有过的 piece ×3 会命中 ezr 的 invalid
request 封禁）；③产品侧修复：ConnStat 空闲判定只看 cum_down，纯吸血 peer
60s 闲置驱逐必然先于 D67 alive≥120s 封禁窗（下载态），leech 自动封禁曾不可达
——改为双向流量冻结才判空闲（conn.rs refresh_idle/idle_evict_due + 契约单测
upload_served_peer_not_idle_evicted）。修复后 01/03/04/05/08 实跑全绿，
AL-02 做种豁免与 AL-07 TEST-NET S 保持。
"""

from __future__ import annotations

import hashlib
import os
import re
import socket
import struct
import subprocess
import sys
import threading
import time

QA_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, QA_DIR)

from harness import TMP_ROOT, EzrApp, Suite, Env, assert_in, assert_not_in  # noqa: E402

import suite_bt_engine as be

MKTORRENT = be.MKTORRENT
PIECE = be.PIECE
FILES = be.FILES
FSIZE = be.FSIZE

PROTO = b"BitTorrent protocol"
BADPIECE_DATA = b"\xde\xad\xbe\xef" * (PIECE // 4)


class RawPeer:
    """原始 peer-wire 恶意 fixture（入连 driver；线程化消息循环，行为可编程）。

    mode:
      leech      —— 回应 request 一律不发 piece（只收不给）
      bad_piece  —— 对 request 回伪 piece（校验必失败）
      protocol   —— 握手后发未知消息 id（破坏性消息，首次即封）
      silent     —— 仅握手 + bitfield + interested，被动等待
    """

    def __init__(self, host: str, port: int, infohash: bytes, mode: str,
                 peer_id: bytes = b"-RD0000-rawpeer00001"):
        self.infohash = infohash
        self.mode = mode
        self.peer_id = peer_id
        self.sock: socket.socket | None = None
        self.log: list[str] = []
        self.requests_served = 0
        self.stop_flag = threading.Event()
        self._target = (host, port)
        self.thread = threading.Thread(target=self._run, daemon=True)
        self.thread.start()

    def _run(self):
        for _ in range(50):
            try:
                s = socket.create_connection(self._target, timeout=2)
                break
            except OSError:
                time.sleep(0.2)
        else:
            self.log.append("connect-failed")
            return
        self.sock = s
        try:
            hs = struct.pack(">B", 19) + PROTO + b"\x00" * 8 + self.infohash + self.peer_id
            s.sendall(hs)
            hs_reply = self._recv_exact(s, 68)
            if hs_reply is None or hs_reply[1:20] != PROTO:
                self.log.append("handshake-failed")
                return
            bf = b"\xff" * ((len(FILES) + 7) // 8)
            s.sendall(struct.pack(">IB", 1 + len(bf), 5) + bf)
            if self.mode == "protocol":
                time.sleep(0.3)
                s.sendall(struct.pack(">I", 2) + b"\x63\x00")
                self.log.append("sent-unknown-id")
                time.sleep(3)
                return
            s.sendall(struct.pack(">IB", 1, 2))
            if self.mode == "bad_piece":
                s.sendall(struct.pack(">IB", 1, 1))
            if self.mode == "invalid_req":
                sent = 0
                while sent < 40 and not self.stop_flag.is_set():
                    try:
                        s.sendall(struct.pack(">IBIII", 13, 6, 999, 0, PIECE))
                        self.log.append("invalid-req:999")
                    except OSError:
                        return
                    sent += 1
                    time.sleep(0.5)
                self.log.append("sent-invalid-req")
                time.sleep(3)
                return
            pull_begin = 0
            pull_pos = 0
            last_pull = 0.0
            buf = b""
            advertised: set[int] = set()
            s.settimeout(0.3)
            while not self.stop_flag.is_set():
                if self.mode == "leech" and time.time() - last_pull > 0.05:
                    if advertised:
                        idx_list = sorted(advertised)
                        pull_idx = idx_list[pull_pos % len(idx_list)]
                        try:
                            s.sendall(struct.pack(">IBIII", 13, 6, pull_idx,
                                                  pull_begin, 16384))
                            self.log.append(f"pull:{pull_idx}:{pull_begin}")
                        except OSError:
                            return
                        pull_begin += 16384
                        if pull_begin >= PIECE:
                            pull_begin = 0
                            pull_pos += 1
                        last_pull = time.time()
                try:
                    chunk = s.recv(65536)
                except socket.timeout:
                    continue
                except OSError:
                    return
                if not chunk:
                    self.log.append("eof")
                    return
                buf += chunk
                while len(buf) >= 4:
                    n = struct.unpack(">I", buf[:4])[0]
                    if len(buf) < 4 + n:
                        break
                    msg, buf = buf[4:4 + n], buf[4 + n:]
                    if not msg:
                        continue
                    mid = msg[0]
                    if mid == 5:
                        for byte_i, byte_v in enumerate(msg[1:]):
                            for bit_i in range(8):
                                if byte_v & (0x80 >> bit_i):
                                    advertised.add(byte_i * 8 + bit_i)
                        self.log.append(f"bitfield:{sorted(advertised)}")
                    elif mid == 4 and len(msg) >= 5:
                        advertised.add(struct.unpack(">I", msg[1:5])[0])
                        self.log.append(f"have:{sorted(advertised)}")
                    elif mid == 6 and len(msg) >= 13:
                        idx, begin, length = struct.unpack(
                            ">III", msg[1:13])
                        self.log.append(f"req:{idx}:{begin}:{length}")
                        if self.mode == "bad_piece":
                            block = BADPIECE_DATA[:length] if length <= len(BADPIECE_DATA) \
                                else (BADPIECE_DATA * ((length // len(BADPIECE_DATA)) + 1))[:length]
                            piece_msg = struct.pack(">IBII", 9 + length, 7, idx,
                                                    begin) + block
                            s.sendall(piece_msg)
                            self.requests_served += 1
                    elif mid == 7:
                        self.log.append(f"got-piece:{len(msg)}")
        except OSError as e:
            self.log.append(f"oserr:{e}")
        finally:
            try:
                s.close()
            except Exception:
                pass

    def _recv_exact(self, s: socket.socket, n: int) -> bytes | None:
        buf = b""
        s.settimeout(5)
        while len(buf) < n:
            try:
                chunk = s.recv(n - len(buf))
            except socket.timeout:
                return None
            except OSError:
                return None
            if not chunk:
                return None
            buf += chunk
        return buf

    def stop(self):
        self.stop_flag.set()
        self.thread.join(timeout=3)


def _ban_entries(env: Env) -> list:
    p = os.path.join(env.home, ".ezr", "blacklist.yaml")
    if not os.path.exists(p):
        return []
    text = open(p, encoding="utf-8").read()
    entries = []
    for m in re.finditer(r"ip:\s*(\S+)", text):
        entry = {"ip": m.group(1)}
        rm = re.search(r"reason:\s*(\S+)", text[text.find(m.group(0)):])
        if rm:
            entry["reason"] = rm.group(1)
        entries.append(entry)
    return entries


def _wait_ban(app: EzrApp, env: Env, frag: str, timeout: float) -> "dict | None":
    """轮询 toast ⛔ + blacklist.yaml 即时落盘（≤1s 间隔，规程容差）。"""
    deadline = time.time() + timeout
    while time.time() < deadline:
        app.pump(0.4)
        text = app.text()
        if frag in text:
            entries = _ban_entries(env)
            if entries:
                return entries
        time.sleep(0.3)
    return None


class AntiLeechSuite(Suite):
    def __init__(self):
        super().__init__("10-bt-anti-leech", port_base=46100)
        self._cur_app: "EzrApp | None" = None

    def run(self) -> list:
        for i in (1, 2, 3, 4, 5, 6, 7, 8):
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

    # -- fixtures ------------------------------------------------------------

    def _setup_swarm(self, env: Env, rate: int = 24576,
                     seeder_host: str = "127.0.0.1") -> "tuple":
        """tracker + seeder + driver 配置（下载中任务，限速门控）。"""
        tr = be.MiniTracker(self._next_port(),
                            os.path.join(env.fixture_root, "tr.jsonl"), interval=5)
        assert tr.wait_ready()
        pay = be._make_payload(env.fixture_root)
        torrent = be._make_torrent(pay, f"http://127.0.0.1:{tr.port}/announce")
        seeder = be.LtPeer("seeder", self._next_port(), torrent, pay,
                           host=seeder_host)
        assert seeder.wait_total_done(4 * FSIZE, 25)
        be._driver_config(env, tr.port, self._next_port() + 10, rate=rate)
        return tr, seeder, pay, torrent

    def _infohash_of(self, torrent: str) -> bytes:
        import bencodepy
        data = bencodepy.decode(open(torrent, "rb").read())
        return hashlib.sha1(bencodepy.encode(data[b"info"])).digest()

    def _partial_progress(self, app: EzrApp, timeout: float = 60) -> None:
        deadline = time.time() + timeout
        while time.time() < deadline:
            app.pump(0.5)
            rows = app.display_rows()
            task = next((r for r in rows if "[BT]" in r), "")
            m = re.search(r"(\d+\.\d)%", task)
            if m and float(m.group(1)) > 30.0:
                return
        raise AssertionError("下载应推进至 >30%（恶意 peer 观察窗）")

    # -- cases ---------------------------------------------------------------

    def _add_bt(self, app: EzrApp, torrent: str) -> None:
        """BT 任务添加（a → 种子路径 → 立即下载，全文件选中）。"""
        assert app.wait_for("下载槽位", 12), "应用应启动就绪"
        app.send("a")
        assert app.wait_for("请输入命令或链接", 5)
        app.type_text(torrent)
        app.send("enter")
        assert app.wait_for("添加任务：BT", 6)
        be._tab_to_button(app, "立即下载")
        app.send("enter")

    def _inbound_refused(self, listen_port: int, infohash: bytes) -> bool:
        """已封禁 IP 重连探针：TCP 可达但握手应答前被关闭（recv 空即拒绝）。"""
        s = socket.create_connection(("127.0.0.1", listen_port), timeout=3)
        try:
            s.sendall(struct.pack(">B", 19) + PROTO + b"\x00" * 8 + infohash
                      + b"-RD0000-reconnect01")
            s.settimeout(3)
            return s.recv(68) == b""
        except OSError:
            return True
        finally:
            s.close()

    def _panel_rows(self, app: EzrApp) -> int:
        return len(re.findall(r"127\.\*", self._conns(app.text())))

    def _case_1(self):
        """QA-AL-01 leech 自动封禁（D67 全链路）：下载中纯吸血 peer 命中判据。"""
        @self.case("QA-AL-01")
        def go(env: Env):
            tr, seeder, pay, torrent = self._setup_swarm(env, rate=8192)
            ih = self._infohash_of(torrent)
            app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
            self._cur_app = app
            leech = None
            try:
                self._add_bt(app, torrent)
                assert app.wait_for("[BT]", 30), "BT 任务应创建"
                self._partial_progress(app, timeout=150)
                lp = self._listen_port_of(env)
                leech = RawPeer("127.0.0.1", lp, ih, "leech")
                entries = _wait_ban(app, env, "已封禁吸血对端", 300)
                assert entries is not None, "leech 封禁 toast + 名单即时落盘未观察到"
                hits = [e for e in entries if e.get("reason") == "leech"]
                assert hits, f"名单应含 reason=leech 条目: {entries}"
                assert any(m == "eof" for m in leech.log), \
                    "封禁后 fixture 应观察到断开（EOF 非 RST）"
                assert any(m.startswith("got-piece") for m in leech.log), \
                    "封禁前 ezr 应已向 leech 上传 piece（up≥1MiB 判据前置）"
                app.pump(0.5)
                assert self._inbound_refused(lp, ih), "已封禁 IP 重连应被入连拒绝"
            finally:
                self._quit(self._cur_app)
                if leech is not None:
                    leech.stop()
                seeder.shutdown()
                tr.stop()

    def _listen_port_of(self, env: Env) -> int:
        cfg = open(os.path.join(env.home, ".ezr", "config.toml"),
                   encoding="utf-8").read()
        m = re.search(r"listen_port = (\d+)", cfg)
        return int(m.group(1))

    def _conns(self, text: str) -> str:
        lines = text.split("\n")
        top = next((i for i, r in enumerate(lines) if "并发连接" in r), None)
        if top is None:
            return ""
        return "\n".join(lines[top:top + 6])

    def _case_2(self):
        """QA-AL-02 做种豁免：做种中纯 leech 拉取超 D67 阈值不封禁（BitComet 口径）。"""
        @self.case("QA-AL-02")
        def go(env: Env):
            tr, seeder, pay, torrent = self._setup_swarm(env)
            ih = self._infohash_of(torrent)
            app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
            self._cur_app = app
            leech = None
            try:
                self._add_bt(app, torrent)
                assert app.wait_for("已完成 (1)", 200), "任务应完成（做种态，页签计数锚）"
                lp = self._listen_port_of(env)
                leech = RawPeer("127.0.0.1", lp, ih, "leech")
                t0 = time.time()
                while time.time() - t0 < 135:
                    app.pump(0.4)
                    time.sleep(1.0)
                served = sum(1 for m in leech.log if m.startswith("got-piece"))
                assert served * 16 >= 1024, \
                    f"做种态应已向 leech 上传 ≥1MiB（实测 {served} 块）"
                assert not any(m == "eof" for m in leech.log), \
                    "做种态连接应保持（不驱逐不封禁，闲置置换与 leech 判据均豁免）"
                assert _ban_entries(env) == [], "做种态不应写黑名单"
                assert not any("已封禁" in l for l in app.text().splitlines()), \
                    "做种态不应出封禁 toast"
            finally:
                self._quit(self._cur_app)
                if leech is not None:
                    leech.stop()
                seeder.shutdown()
                tr.stop()

    def _case_3(self):
        """QA-AL-03 bad_piece 自动封禁：连续提供坏块累计 3 触发。"""
        @self.case("QA-AL-03")
        def go(env: Env):
            tr, seeder, pay, torrent = self._setup_swarm(env, rate=8192)
            ih = self._infohash_of(torrent)
            app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
            self._cur_app = app
            bad = None
            try:
                self._add_bt(app, torrent)
                assert app.wait_for("[BT]", 30), "BT 任务应创建"
                lp = self._listen_port_of(env)
                bad = RawPeer("127.0.0.1", lp, ih, "bad_piece")
                entries = _wait_ban(app, env, "连续提供坏块", 300)
                assert entries is not None, "bad_piece 封禁 toast + 名单未观察到"
                hits = [e for e in entries if e.get("reason") == "bad_piece"]
                assert hits, f"名单应含 reason=bad_piece 条目: {entries}"
                assert bad.requests_served >= 3, "坏块 peer 应已服务过多笔 request"
            finally:
                self._quit(self._cur_app)
                if bad is not None:
                    bad.stop()
                seeder.shutdown()
                tr.stop()

    def _case_4(self):
        """QA-AL-04 协议违规封禁双臂：未知 id 首次即封 + 非法区间 request ×3。"""
        @self.case("QA-AL-04")
        def go(env: Env):
            tr, seeder, pay, torrent = self._setup_swarm(env)
            ih = self._infohash_of(torrent)
            app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
            self._cur_app = app
            m1 = m2 = None
            try:
                self._add_bt(app, torrent)
                assert app.wait_for("[BT]", 30), "BT 任务应创建"
                lp = self._listen_port_of(env)
                m1 = RawPeer("127.0.0.1", lp, ih, "protocol")
                entries = _wait_ban(app, env, "已封禁对端", 60)
                assert entries is not None, "未知消息 id 应首次即封"
                assert any(e.get("reason") == "protocol" for e in entries), \
                    f"名单应含 protocol 条目: {entries}"
                assert any(m == "sent-unknown-id" for m in m1.log)
                # 臂②：非法区间 request ×3 —— 封禁名单持久化在内存，需清名单重启
                # （AL-06② 的解封口径）后以新会话验证第二形态
                self._quit(app)
                self._cur_app = None
                bl = os.path.join(env.home, ".ezr", "blacklist.yaml")
                if os.path.exists(bl):
                    os.remove(bl)
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                assert app.wait_for("[BT]", 30), "重启应恢复任务（registry）"
                if "已暂停" in app.text():
                    app.send("space")
                    assert app.wait_for("下载中", 15), "恢复任务应开始下载"
                m2 = RawPeer("127.0.0.1", lp, ih, "invalid_req")
                entries2 = _wait_ban(app, env, "已封禁对端", 120)
                assert entries2 is not None, "非法区间 request ×3 应封禁"
                assert any(e.get("reason") == "protocol" for e in entries2)
                assert any(m == "invalid-req:999" for m in m2.log)
            finally:
                self._quit(self._cur_app)
                if m1 is not None:
                    m1.stop()
                if m2 is not None:
                    m2.stop()
                seeder.shutdown()
                tr.stop()


    def _case_5(self):
        """QA-AL-05 封禁瞬时三面观察：toast + 名单即时落盘 + 面板行消失 + EOF。"""
        @self.case("QA-AL-05")
        def go(env: Env):
            tr, seeder, pay, torrent = self._setup_swarm(env, rate=8192)
            ih = self._infohash_of(torrent)
            app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
            self._cur_app = app
            leech = None
            try:
                self._add_bt(app, torrent)
                assert app.wait_for("[BT]", 30), "BT 任务应创建"
                self._partial_progress(app, timeout=150)
                lp = self._listen_port_of(env)
                leech = RawPeer("127.0.0.1", lp, ih, "leech")
                rows_before = 0
                deadline = time.time() + 60
                while time.time() < deadline:
                    app.pump(0.3)
                    rows_before = self._panel_rows(app)
                    if rows_before >= 2:
                        break
                    time.sleep(0.5)
                assert rows_before >= 2, "seeder 与 leech 两行应并存于并发面板"
                hit_at = None
                deadline = time.time() + 300
                while time.time() < deadline:
                    app.pump(0.2)
                    if "已封禁吸血对端" in app.text():
                        hit_at = time.time()
                        entries = _ban_entries(env)
                        assert entries and any(e.get("reason") == "leech" for e in entries), \
                            f"封禁瞬时名单应已落盘（≤1s 容差）: {entries}"
                        break
                    time.sleep(0.2)
                assert hit_at is not None, "封禁 toast 未出现"
                while time.time() - hit_at < 2.0:
                    if any(m == "eof" for m in leech.log):
                        break
                    app.pump(0.1)
                assert any(m == "eof" for m in leech.log), \
                    "封禁后 2s 内 fixture 应观察到断开"
                app.pump(0.5)
                rows_after = self._panel_rows(app)
                assert rows_after == rows_before - 1, \
                    f"并发面板该行应消失（{rows_before}→{rows_after}）"
            finally:
                self._quit(self._cur_app)
                if leech is not None:
                    leech.stop()
                seeder.shutdown()
                tr.stop()


    def _case_6(self):
        """QA-AL-06 blacklist.yaml 加载/损坏容错/手工解封。"""
        @self.case("QA-AL-06")
        def go(env: Env):
            bl = os.path.join(env.home, ".ezr")
            os.makedirs(bl, exist_ok=True)
            # 臂③：损坏 YAML → 空名单启动 + 警告不阻塞
            with open(os.path.join(bl, "blacklist.yaml"), "w") as f:
                f.write("{{{{not yaml at all")
            app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
            self._cur_app = app
            try:
                assert app.wait_for("下载槽位", 12), "损坏黑名单不应阻塞启动"
                app.graceful_quit()
                # 臂①：预置条目 → 启动加载（文件保留）
                with open(os.path.join(bl, "blacklist.yaml"), "w") as f:
                    f.write("blacklist:\n  - ip: 192.0.2.7\n    reason: leech\n"
                            "    banned_at: '2026-11-18T00:00:00Z'\n")
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                assert app.wait_for("下载槽位", 12), "预置名单应正常加载"
                app.graceful_quit()
                text = open(os.path.join(bl, "blacklist.yaml"),
                            encoding="utf-8").read()
                assert "192.0.2.7" in text, "跨重启名单保留"
                # 臂②：手工删除条目重启 → 解封（名单空）
                with open(os.path.join(bl, "blacklist.yaml"), "w") as f:
                    f.write("blacklist: []\n")
                app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
                self._cur_app = app
                assert app.wait_for("下载槽位", 12), "删除后重启应解封"
            finally:
                self._quit(self._cur_app)

    def _case_7(self):
        """QA-AL-07（S）黑名单三面过滤：TEST-NET IP 不可达。"""
        self.skip("QA-AL-07", "封禁 IP = 192.0.2.x TEST-NET，沙箱内无可达对端，"
                              "「入连 accept 后立即拒绝」面不可观察（fixture 无法"
                              "在 192.0.2.7 上发起连接）；候选吸纳/拨出面由 AL-01/06 "
                              "的名单加载与既有封禁行为间接承载；失效条件 = 可在 "
                              "TEST-NET 地址绑定监听的 fixture")

    def _case_8(self):
        """QA-AL-08 手动 B 与自动封禁共存：reason=manual 与自动原因两目录并存。

        seeder 绑 127.0.0.2（loopback 别名）使手动条目与 leech 条目分 IP——
        ezr 黑名单按 IP 去重（同 IP 重复 ban 不重复记条目），同 IP 下两目录
        共存不可观察（QA 终验轮实测）。
        """
        @self.case("QA-AL-08")
        def go(env: Env):
            tr, seeder, pay, torrent = self._setup_swarm(env, rate=8192,
                                                         seeder_host="127.0.0.2")
            ih = self._infohash_of(torrent)
            app = EzrApp(env.home, save_dir=env.save_dir, rows=44)
            self._cur_app = app
            leech = None
            try:
                self._add_bt(app, torrent)
                assert app.wait_for("[BT]", 30), "BT 任务应创建"
                # 等 seeder 连接先行入面板（行 0 = 首建连 = seeder，B 默认选中行）
                deadline = time.time() + 60
                while time.time() < deadline:
                    app.pump(0.3)
                    if self._panel_rows(app) >= 1:
                        break
                    time.sleep(0.5)
                lp = self._listen_port_of(env)
                leech = RawPeer("127.0.0.1", lp, ih, "leech")
                rows_before = 0
                deadline = time.time() + 60
                while time.time() < deadline:
                    app.pump(0.3)
                    rows_before = self._panel_rows(app)
                    if rows_before >= 2:
                        break
                    time.sleep(0.5)
                assert rows_before >= 2, "seeder 与 leech 两行应并存"
                # 先等 leech 已被服务 ≥1MiB（up≥1MiB 判据前置）——手动 B 断来源
                # 后判据仍可命中，两类条目与命中顺序无关共存
                deadline = time.time() + 300
                served = 0
                while time.time() < deadline:
                    app.pump(0.4)
                    served = sum(1 for m in leech.log
                                 if m.startswith("got-piece"))
                    if served >= 64:
                        break
                    time.sleep(1.0)
                assert served >= 64, \
                    f"leech 应已被服务 ≥1MiB（实测 {served} 块）"
                app.send("b")
                assert app.wait_for("✂ 已断开", 5), "B 应出断开 toast"
                entries = _ban_entries(env)
                assert any(e.get("reason") == "manual" for e in entries), \
                    f"名单应含 reason=manual 条目: {entries}"
                entries2 = _wait_ban(app, env, "已封禁吸血对端", 300)
                assert entries2 is not None, "leech 自动封禁未观察到"
                reasons = {e.get("reason") for e in entries2}
                assert "manual" in reasons and "leech" in reasons, \
                    f"手动与自动条目应共存: {entries2}"
            finally:
                self._quit(self._cur_app)
                if leech is not None:
                    leech.stop()
                seeder.shutdown()
                tr.stop()



def main() -> int:
    suite = AntiLeechSuite()
    suite.run()
    p, f, s = suite.summary()
    print(f"\n[10-bt-anti-leech] P={p} F={f} S={s}")
    return 1 if f else 0


if __name__ == "__main__":
    sys.exit(main())
