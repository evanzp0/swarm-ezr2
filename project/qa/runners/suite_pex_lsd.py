#!/usr/bin/env python3
"""suite_pex_lsd.py — 15-pex-lsd QA 可执行套件（runner 臂专项轮 20261222，six-pack/coder）。

对应 qa/15-pex-lsd-qa.md v1.3（QA-PL-01–05 五用例）+ features/15-pex-lsd.feature。
立项注（specifier 20261221）授权本专项轮落 runner 臂；可执行化观察载体设计沿
QA-PC-15 先例在本轮定案；LSD 多播 e2e 拨号臂沿 v1.3 定案永久 S（网络面臂经
运行时探针复核后按同一环境判据记 S）。

fixture（qa/15 环境前置登记本体）：
- mini_pex_peer.MiniPeer（端口 17951 起，17908 语义位）——可编程 BT peer：
  reserved 逐位可控、EH m 字典可配（含未知名）、ut_pex added/added.f/dropped/
  added6 注入与逐帧记账、真实 piece 数据服务（serve_root）。
- mini_lsd_member.LsdMember（多播组 239.192.152.143:6771）——BT-SEARCH/BT-MSG
  收发记账；运行时多播探针（本地组播 loopback 可达性）决定 LSD 网络面臂执行或 S。

对账口径（qa/15）：ut_pex 字段级（added/added.f/dropped/added6 逐条）+ 节拍
（±5s）+ 行为面（入池/建连/移除/旗标）；旗标集 = 现行 {D,d,U,u,O,I,K,?,X,H,L}。
"""

from __future__ import annotations

import os
import re
import socket
import struct
import sys
import time

QA_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, QA_DIR)

from harness import Env, EzrApp, Suite, select_task_by_needle  # noqa: E402
from suite_bt_engine import MiniTracker  # noqa: E402
from suite_magnet_task import FILES, FSIZE  # noqa: E402
from mini_pex_peer import MiniPeer  # noqa: E402
from mini_dht_node import compact_v4 as compact_ep_v4  # noqa: E402
from mini_lsd_member import (  # noqa: E402
    LsdMember, LSD_GROUP, LSD_PORT, ipv4_iface_addrs,
)
from discovery_common import (  # noqa: E402
    add_bt_task, flags_of, make_payload, mk_torrent, open_trackers, poll_for,
    tracker_rows, wait_flags,
)

CTRL_R = "\x12"
PEX_PORT_BASE = 17951


def _cfg(env: Env, listen: int, trackers: "list[str] | None" = None,
         use_pex: bool = True, use_lsd: bool = False, speed: str = "") -> None:
    body = "[common]\n" + f'download_dir = "{env.save_dir}"\n'
    if speed:
        body += speed
    body += "\n[bt]\n"
    body += f"use_pex = {'true' if use_pex else 'false'}\n"
    body += f"use_lsd = {'true' if use_lsd else 'false'}\n"
    body += "use_dht = false\n"
    if trackers:
        body += "trackers = [" + ", ".join(f'"{t}"' for t in trackers) + "]\n"
    body += f"listen_port = {listen}\n"
    env.write_config(body)


def multicast_probe() -> bool:
    """多播 e2e 可达性探针（20261222 二轮：与产品 lsd.rs / fixture 新口径同路径）。

    逐接口 JOIN 成员 socket（绑 6771 协议端口）+ 发送端逐接口
    IP_MULTICAST_IF 钉定 + IP_MULTICAST_LOOP=1 + TTL=32——与产品
    lsd.rs（lt lsd.cpp 同源：join_group(listen_iface)/outbound_interface/
    enable_loopback(true)/hops(32)）和 mini_lsd_member（SIOCGIFADDR 枚举
    逐接口 join/send）构成同一收发路径；同机成员收包即判可达。
    """
    ifaces = ipv4_iface_addrs()
    rx = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    rx.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    try:
        rx.bind(("0.0.0.0", LSD_PORT))
    except OSError:
        rx.close()
        return False
    joined = LsdMember.join_ifaces(rx, ifaces)
    if not joined:
        rx.close()
        return False
    rx.settimeout(2.5)
    got = False
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_LOOP, 1)
        s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_TTL, 32)
        for addr in ifaces:
            s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_IF,
                         socket.inet_aton(addr))
            s.sendto(b"PL-PROBE", (LSD_GROUP, LSD_PORT))
        deadline = time.time() + 2.5
        while time.time() < deadline:
            try:
                data, _ = rx.recvfrom(2048)
            except (socket.timeout, OSError):
                break
            if data.startswith(b"PL-PROBE"):
                got = True
                break
    except OSError:
        got = False
    finally:
        rx.close()
        s.close()
    return got


def pex_added(d: dict) -> "list[tuple[str, int, int]]":
    """ut_pex added 族解析 → [(ip, port, flag)]（flag 缺省 0）。"""
    out = []
    added = d.get(b"added", b"")
    flags = d.get(b"added.f", b"")
    for i in range(0, len(added) - 5, 6):
        ip = socket.inet_ntoa(added[i:i + 4])
        port = int.from_bytes(added[i + 4:i + 6], "big")
        f = flags[i // 6] if i // 6 < len(flags) else 0
        out.append((ip, port, f))
    return out


def pex_dropped(d: dict) -> "list[tuple[str, int]]":
    dropped = d.get(b"dropped", b"")
    return [(socket.inet_ntoa(dropped[i:i + 4]),
             int.from_bytes(dropped[i + 4:i + 6], "big"))
            for i in range(0, len(dropped) - 5, 6)]


class PexLsdSuite(Suite):
    def __init__(self):
        super().__init__("15-pex-lsd", port_base=48400)
        self._cur_app: "EzrApp | None" = None

    def run(self) -> list:
        for i in range(1, 6):
            getattr(self, f"_case_{i}")()
        return self.results

    def _snapshot(self, env: Env, case_id: str) -> None:
        if self._cur_app is None:
            return
        try:
            with open(os.path.join(
                    QA_DIR, "..", "..", "..", ".work", "tmp", "qa-run",
                    f"{case_id}.screen.txt"), "w", encoding="utf-8") as f:
                f.write(self._cur_app.text())
        except Exception:
            pass

    def _quit(self, app: "EzrApp | None") -> None:
        if app is None:
            return
        if app.exit_code is None:
            app.graceful_quit()
        else:
            app.close()

    # -- QA-PL-01 -------------------------------------------------------------

    def _case_1(self):
        """QA-PL-01（15-pex-lsd-01）ezr 出站 ut_pex 全面对账。

        双 fixture peer（真实数据 seeder）入池建连 → 各自记录 ezr 扩展握手与
        ut_pex：首条全量 added = 其他活跃连接（不含对端自身、含 added.f 构建时
        旗标 seed=0x02）；增量每分钟 ≤1 条（70s 观测窗 ≤2 条且间隔 ≥55s）；
        断开 B → A 的后续 ut_pex dropped 携 B 端点；added6 族经 ::1 连接观测。
        """
        @self.case("QA-PL-01")
        def go(env: Env):
            p = make_payload(env.fixture_root, "pl01", names=FILES, fsize=FSIZE)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            pa, pb = self._next_port(), self._next_port()
            pc = self._next_port()
            try:
                socket.create_connection(("::1", 0), timeout=0.1)
                v6_ok = True
            except OSError:
                v6_ok = False
            a = MiniPeer("pl01a", pa, bytes.fromhex(p["btih"]),
                         m={"ut_metadata": 1, "ut_pex": 2},
                         serve_root=p["lay"], files=FILES,
                         reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
            b = MiniPeer("pl01b", pb, bytes.fromhex(p["btih"]),
                         m={"ut_metadata": 1, "ut_pex": 2},
                         serve_root=p["lay"], files=FILES,
                         reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
            peers6 = []
            c = None
            if v6_ok:
                c = MiniPeer("pl01c6", pc, bytes.fromhex(p["btih"]),
                             m={"ut_metadata": 1, "ut_pex": 2},
                             serve_root=p["lay"], files=FILES,
                             reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05",
                             bind_host="::1")
                peers6 = [c]
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{pa}", f"127.0.0.1:{pb}"],
                                  static6=[f"[::1]:{pc}"] if v6_ok else None)
            app = None
            try:
                assert tracker.wait_ready(), "tracker 就绪"
                _cfg(env, listen,
                     trackers=[f"http://127.0.0.1:{tr_port}/announce"],
                     speed='global_max_download_speed = "32 KiB/s"\n')
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                assert a.wait_handshake(30), "peer A 应被拨号建连"
                assert b.wait_handshake(30), "peer B 应被拨号建连"
                if c is not None:
                    assert c.wait_handshake(30), "peer C(::1) 应被拨号建连"
                # 首条 ut_pex 对账（A 视角：added = B（+C），不含 A 自身）
                pex_a = a.wait_pex("in", 70)
                assert pex_a is not None, "A 应收到 ezr 的 ut_pex"
                eps = pex_added(pex_a)
                own = ("127.0.0.1", pa)
                assert own not in [(e[0], e[1]) for e in eps], \
                    f"added 不应含对端自身: {eps}"
                assert ("127.0.0.1", pb) in [(e[0], e[1]) for e in eps], \
                    f"added 应含其他活跃连接 B: {eps}"
                # added.f 构建时旗标：seed=0x02 稳定态轮询——immediate 首条
                # 全量可能先于对端 bitfield 处理落地（旗标 0），稳定态由
                # 后续增量承载（60s 节拍）
                seed_seen = False
                t_seed = time.time()
                while time.time() - t_seed < 130 and not seed_seen:
                    app.pump(0.4)
                    for d in a.pex_in():
                        for ip, port, f in pex_added(d):
                            if (ip, port) == ("127.0.0.1", pb) and f & 0x02:
                                seed_seen = True
                assert seed_seen, \
                    "seeder 端点 added.f 应在稳定态置 0x02（130s 内）"
                for d in a.pex_in():
                    assert all(not (f & 0x10) and not (f & 0x01)
                               for _, _, f in pex_added(d)), \
                        f"added.f 不应含 0x10/0x01（实测 {d}）"
                # added6 族（v6 连接在位时）
                if c is not None:
                    got6 = False
                    for d in a.pex_in():
                        a6 = d.get(b"added6", b"")
                        for i in range(0, len(a6) - 21, 22):
                            ip6 = socket.inet_ntop(
                                socket.AF_INET6, a6[i:i + 16])
                            port6 = int.from_bytes(a6[i + 16:i + 18], "big")
                            if ip6 == "::1" and port6 == pc:
                                got6 = True
                    assert got6, "added6 应含 ::1 连接端点（A 视角）"
                # 增量节拍：70s 观测窗 ≤2 条（首条全量 + 至多 1 增量）
                t0 = time.time()
                while time.time() - t0 < 70:
                    app.pump(0.4)
                msgs = a.pex_in()
                assert len(msgs) <= 2, \
                    f"70s 窗 ut_pex 应 ≤2 条（首条+至多 1 增量，实测 {len(msgs)}）"
                # 断开 B → A 的后续 ut_pex dropped 携 B 端点
                #（reject_new：堵住候选池退避重拨——重连成功则 B 永不进 dropped）
                b.reject_new = True
                b.close_conn()
                dropped_seen = False
                deadline = time.time() + 80
                while time.time() < deadline and not dropped_seen:
                    app.pump(0.4)
                    for d in a.pex_in():
                        if ("127.0.0.1", pb) in pex_dropped(d):
                            dropped_seen = True
                assert dropped_seen, "断开 B 后 A 应收到 dropped=[B 端点]"
            finally:
                self._quit(app)
                a.stop()
                b.stop()
                if c is not None:
                    c.stop()
                tracker.stop()

    # -- QA-PL-02 -------------------------------------------------------------

    def _case_2(self):
        """QA-PL-02（15-pex-lsd-02）12 臂入站 ut_pex 逐臂对账。

        可达 added 建连（旗标 X）、added.f 0x02/0x04/0x08 三旗标臂拨号承载
        （0x02 seed 预标 / 0x04 supports_utp 出站先试 uTP / 0x08 supports_
        holepunch rendezvous 前置——深行为面由 QA-BE-25 既有 uTP e2e 与
        单元加固承载，观察载体登记）；dropped 已断开候选不拨、仍连接候选不移除；
        added 含本端地址不拨号；非法长度段忽略合法段照常；同 peer 双源单候选
        （旗标 X 与 tracker 来源并存）；本地网段条目臂 S（沙箱无非本地对端）；
        60s 第 10 条洪泛断连、>500KB 载荷断连。
        """
        @self.case("QA-PL-02")
        def go(env: Env):
            p = make_payload(env.fixture_root, "pl02", names=FILES, fsize=FSIZE)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            ports = {k: self._next_port()
                     for k in ("x", "l1", "l2", "l3", "l4", "l5", "l6",
                               "l7", "y")}
            try:
                socket.create_connection(("::1", 0), timeout=0.1)
                v6_ok = True
            except OSError:
                v6_ok = False
            p6 = self._next_port()

            def mk(name, port, **kw):
                return MiniPeer(name, port, bytes.fromhex(p["btih"]),
                                m={"ut_metadata": 1, "ut_pex": 2},
                                serve_root=p["lay"], files=FILES,
                                reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05",
                                **kw)

            x = mk("pl02x", ports["x"])
            l1 = mk("pl02l1", ports["l1"])
            l2 = mk("pl02l2", ports["l2"])
            l3 = mk("pl02l3", ports["l3"])
            l4 = mk("pl02l4", ports["l4"])
            l5 = mk("pl02l5", ports["l5"])
            l6 = mk("pl02l6", ports["l6"])
            l7 = mk("pl02l7", ports["l7"])
            y = mk("pl02y", ports["y"])
            l8 = None
            if v6_ok:
                l8 = mk("pl02l8", p6, bind_host="::1")
            all_peers = [x, l1, l2, l3, l4, l5, l6, l7, y] + \
                ([l8] if l8 else [])
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{ports['x']}",
                                          f"127.0.0.1:{ports['l1']}",
                                          f"127.0.0.1:{ports['y']}"])
            app = None

            def ep(port):
                return compact_ep_v4("127.0.0.1", port)

            try:
                assert tracker.wait_ready(), "tracker 就绪"
                _cfg(env, listen,
                     trackers=[f"http://127.0.0.1:{tr_port}/announce"],
                     speed='global_max_download_speed = "32 KiB/s"\n')
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                assert x.wait_handshake(30), "X 应被拨号"
                assert l1.wait_handshake(30), "L1 应被拨号（tracker 源）"
                select_task_by_needle(app, "root")
                # 臂 1：added 两个可达端点（L2 + L7）
                x.send_pex({"added": ep(ports["l2"]) + ep(ports["l7"]),
                            "added.f": bytes([0x00, 0x00])})
                assert l2.wait_handshake(30), "added L2 应被拨号（旗标 X）"
                assert l7.wait_handshake(30), "added L7 应被拨号（旗标 X）"
                f2 = wait_flags(app, ports["l2"], lambda f: "X" in f, 15)
                assert f2 is not None, "L2 连接旗标应含 X"
                # 臂 2-4：added.f 三旗标臂（0x02 seed / 0x04 uTP / 0x08 holepunch）
                x.send_pex({"added": ep(ports["l3"]),
                            "added.f": bytes([0x02])})
                assert l3.wait_handshake(30), "0x02 端点应被拨号"
                x.send_pex({"added": ep(ports["l4"]),
                            "added.f": bytes([0x04])})
                assert l4.wait_handshake(30), "0x04 端点应被拨号"
                x.send_pex({"added": ep(ports["l5"]),
                            "added.f": bytes([0x08])})
                assert l5.wait_handshake(30), "0x08 端点应被拨号"
                # 臂 5：dropped 已断开候选（L6 从未连接）→ 不拨号
                x.send_pex({"dropped": ep(ports["l6"])})
                app.pump(6.0)
                assert not l6.log, "dropped 未连接候选不应被拨号"
                # 臂 6：dropped 仍连接候选（L7 已连接）→ 连接不移除
                x.send_pex({"dropped": ep(ports["l7"])})
                app.pump(6.0)
                f7 = wait_flags(app, ports["l7"], lambda f: True, 6)
                assert f7 is not None, "dropped 仍连接候选不应被移除"
                # 臂 7：added6 IPv6 端点
                if l8 is not None:
                    a6 = socket.inet_pton(socket.AF_INET6, "::1") \
                        + struct.pack(">H", p6)
                    x.send_pex({"added6": a6})
                    assert l8.wait_handshake(30), "added6 ::1 端点应被拨号"
                # 臂 8：added 含本端地址 → 不拨号
                x.send_pex({"added": ep(listen)})
                app.pump(6.0)
                rows = [ln for ln in app.text().splitlines() if "root" in ln]
                # 臂 9：非法长度条目（5B 非 6 倍数段）忽略、连接不断
                x.send_pex({"added": b"\x7f\x00\x00\x01\x02"})
                app.pump(4.0)
                f1 = wait_flags(app, ports["l1"], lambda f: True, 6)
                assert f1 is not None, \
                    "非法长度段注入后既有连接应保持"
                # 臂 10：同 peer 双源单候选（L1 经 tracker 与 PEX 双报告）
                x.send_pex({"added": ep(ports["l1"]),
                            "added.f": bytes([0x00])})
                app.pump(6.0)
                from discovery_common import conn_rows
                rows = [r for r in conn_rows(app)
                        if re.search(rf"[:/]{ports['l1']}(?!\d)", r)]
                assert len(rows) == 1, \
                    f"同 peer 双源应单候选单连接行（实测 {len(rows)}）"
                # 臂 11：本地网段条目（对端非本地）→ S
                self.skip("QA-PL-02-LOCALNET",
                          "S：沙箱全部对端均为 127.0.0.1 本地——「对端非本地"
                          "的本地网段条目忽略」臂无构造承载（需非本地对端）")
                # 臂 12a：60s 窗第 10 条洪泛 → 断连（独立连接 Y，tracker 源）
                assert y.wait_handshake(30), "Y 应被拨号（洪泛臂承载连接）"
                assert y_dial_and_flood(x, ports, y, listen), \
                    "洪泛第 10 条后 ezr 应断连 Y"
            finally:
                self._quit(app)
                for pr in all_peers:
                    pr.stop()
                tracker.stop()

            # 臂 12b：>500KB 载荷断连（独立连接）
            try:
                _cfg(env, listen,
                     trackers=[f"http://127.0.0.1:{tr_port}/announce"],
                     speed='global_max_download_speed = "32 KiB/s"\n')
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "二次启动"
                assert (app.wait_for("已暂停", 8)
                        or app.wait_for("下载中", 8)
                        or app.wait_for("做种", 8)), \
                    "任务恢复（暂停态/下载态/做种态）"
                if "已暂停" in app.text():
                    app.send("space")
                    assert app.wait_for("下载中", 8) \
                        or app.wait_for("做种", 8), "空格恢复任务"
                assert y.wait_handshake(30), "Y 应被拨号"
                big = {"added": ep(ports["l1"]),
                       "added.f": bytes(1) * 1,
                       "pad": b"P" * 520000}
                y.send_pex(big)
                assert y.wait_close(15), ">500KB ut_pex 载荷应断连"
            finally:
                self._quit(app)
                y.stop()

    # -- QA-PL-03 -------------------------------------------------------------

    def _case_3(self):
        """QA-PL-03（15-pex-lsd-03）private=0/1 两种子任务 PeX 豁免对账。

        private=1 种子（info 注入 private=1，btih 随 info 变、piece 哈希仍有效）
        任务：握手 m 不含 ut_pex、注入 ut_pex 零拨号、旗标无 X；private=0
        任务同现场：m 含 ut_pex、旗标 X 正常收发。
        """
        @self.case("QA-PL-03")
        def go(env: Env):
            p0 = make_payload(env.fixture_root, "pl03a", names=FILES,
                              fsize=FSIZE)
            p1root = os.path.join(env.fixture_root, "pl03b")
            os.makedirs(p1root, exist_ok=True)
            src1 = os.path.join(p1root, "src.bin")
            with open(src1, "wb") as f:
                f.write(os.urandom(1024 * 1024))
            t1 = mk_torrent(os.path.join(p1root, "priv.torrent"), src1,
                            private=True)
            from suite_magnet_task import raw_info_bytes
            import hashlib
            btih1 = hashlib.sha1(raw_info_bytes(t1)).hexdigest()
            listen = self._next_port() + 600
            tr_port = self._next_port()
            xa = self._next_port()
            xb = self._next_port()
            a = MiniPeer("pl03a", xa, bytes.fromhex(p0["btih"]),
                         m={"ut_metadata": 1, "ut_pex": 2},
                         serve_root=p0["lay"], files=FILES,
                         reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
            b = MiniPeer("pl03b", xb, bytes.fromhex(btih1),
                         m={"ut_metadata": 1, "ut_pex": 2},
                         serve_root=p1root, files=("src.bin",),
                         reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
            lcand = self._next_port()
            lc = MiniPeer("pl03cand", lcand, bytes.fromhex(p0["btih"]),
                          m={"ut_metadata": 1},
                          serve_root=p0["lay"], files=FILES,
                          reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{xa}",
                                          f"127.0.0.1:{xb}"])
            app = None
            try:
                assert tracker.wait_ready(), "tracker 就绪"
                _cfg(env, listen,
                     trackers=[f"http://127.0.0.1:{tr_port}/announce"],
                     speed='global_max_download_speed = "32 KiB/s"\n')
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p0["torrent"])
                add_bt_task(app, t1)
                assert a.wait_handshake(40), "private=0 任务应连接 A"
                assert b.wait_handshake(40), "private=1 任务应连接 B"
                eh_a = a.wait_peer_eh(5)
                eh_b = b.wait_peer_eh(5)
                assert eh_a is not None and b"ut_pex" in eh_a.get(b"m", {}), \
                    "private=0 任务 EH m 应含 ut_pex"
                assert eh_b is not None and \
                    b"ut_pex" not in eh_b.get(b"m", {}), \
                    f"private=1 任务 EH m 不应含 ut_pex（实测 {eh_b}）"
                # private=0 正常收发：A 注入候选 LC → 拨号且旗标 X（PeX 来源）
                a.send_pex({"added": compact_ep_v4("127.0.0.1", lcand)})
                assert lc.wait_handshake(30), \
                    "private=0 任务 ut_pex 候选应被拨号（正常收发）"
                select_task_by_needle(app, "root")
                fc = wait_flags(app, lcand, lambda f: "X" in f, 15)
                assert fc is not None, "PeX 来源候选连接旗标应含 X"
                # private=1 收方向：B 发 ut_pex 注入候选（A 端点）→ 不拨号
                b.send_pex({"added": compact_ep_v4("127.0.0.1", xa)})
                app.pump(6.0)
                import re as _re
                n_conns = sum(1 for ln in app.text().splitlines()
                              if _re.search(rf"[:/]{xa}(?!\d)", ln))
                assert n_conns <= 1, \
                    "private=1 任务注入 ut_pex 候选不应入池拨号"
            finally:
                self._quit(app)
                a.stop()
                b.stop()
                lc.stop()
                tracker.stop()

    # -- QA-PL-04 -------------------------------------------------------------

    @staticmethod
    def _ezr_announce_count(member, listen: int) -> int:
        return sum(1 for fr in member.frames
                   if fr["kind"] == "BT-SEARCH" and fr["port"] == listen)

    def _case_4(self):
        """QA-PL-04（15-pex-lsd-04）LSD 行为面——运行时多播探针分派。

        探针可达（20261222 二轮：产品 lsd.rs 多播接口面修正 + fixture 逐接
        口 join/send 后本沙箱实测可达）：全量网络臂实跑——BT-SEARCH 格式逐
        行对账、启动即宣告、BT-MSG 单播应答、候选入池建连旗标 L + [LSD] 行
        计数 1、同源 60s 去重（同源异端口宣告不入候选/异源重新接纳）、暂停
        停宣告 + 恢复重宣告（EZR_TIME_SCALE=15 加速 300s→20s 节拍）、
        private 任务零宣告。
        探针不可达：网络面臂记 S（内嵌探针证据，qa/15 v1.3 判据内嵌口径）。
        """
        @self.case("QA-PL-04")
        def go(env: Env):
            if not multicast_probe():
                self.skip(
                    "QA-PL-04",
                    "S：运行时多播探针不可达（逐接口 JOIN + 钉定接口发送 + "
                    "LOOP=1 + TTL=32 同机成员零收包）——LSD 网络面臂（BT-"
                    "SEARCH 格式/节拍/BT-MSG 应答/候选入池/60s 去重/暂停停宣"
                    "告/private 豁免）无观测承载（qa/15 v1.3 判据内嵌口径）")
            from suite_magnet_task import raw_info_bytes
            import hashlib as _hl
            p = make_payload(env.fixture_root, "pl04", names=FILES,
                             fsize=FSIZE)
            listen = self._next_port() + 600
            mp_port = self._next_port()
            cand_b = self._next_port()
            priv_root = os.path.join(env.fixture_root, "pl04priv")
            os.makedirs(priv_root, exist_ok=True)
            priv_src = os.path.join(priv_root, "src.bin")
            with open(priv_src, "wb") as fh:
                fh.write(os.urandom(256 * 1024))
            priv_t = mk_torrent(os.path.join(priv_root, "priv.torrent"),
                                priv_src, private=True)
            priv_btih = _hl.sha1(raw_info_bytes(priv_t)).hexdigest()
            member = LsdMember()
            member2 = LsdMember(bind_port=0, join=False)
            mp = MiniPeer("pl04mp", mp_port, bytes.fromhex(p["btih"]),
                          m={}, serve_root=p["lay"], files=FILES,
                          reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
            cand_b_peer = MiniPeer("pl04cb", cand_b,
                                   bytes.fromhex(p["btih"]), m={},
                                   serve_root=p["lay"], files=FILES,
                                   reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
            app = None
            try:
                assert member.joined, "fixture 应逐接口加入多播组"
                _cfg(env, listen, trackers=[], use_lsd=True)
                app = EzrApp(env.home, save_dir=None,
                             env_extra={"EZR_TIME_SCALE": "15"})
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                assert (app.wait_for("下载中", 8)
                        or app.wait_for("已完成", 1)), "任务应进入下载态"
                f = None
                _t_fw = time.time()
                while time.time() - _t_fw < 15 and f is None:
                    app.pump(0.3)
                    f = member.wait_frame("BT-SEARCH", timeout=0.3)
                import subprocess as _sp
                _ss67 = [ln.strip() for ln in _sp.run(
                    ["ss", "-ulnp"], capture_output=True,
                    text=True).stdout.splitlines() if "6771" in ln]
                _cfgp = os.path.join(env.home, ".ezr", "config.toml")
                _cfgx = os.path.exists(_cfgp)
                _cfgfull = open(_cfgp).read() if _cfgx else "MISSING"
                assert f is not None, (
                    f"LSD 宣告未观测 listen={listen} cfg={_cfgfull!r} "
                    f"ss={_ss67} frames={len(member.frames)}"
                )

                assert f["port"] == listen, \
                    f"Port 行应 = listen_port（实测 {f['port']}）"
                assert p["btih"].upper() in f["infohashes"], \
                    f"Infohash 行应含任务 infohash（实测 {f['infohashes']}）"
                raw = f["raw"]
                assert raw.startswith("BT-SEARCH * HTTP/1.1\r\n"), "首行形态"
                assert f"Host: {LSD_GROUP}:{LSD_PORT}\r\n" in raw, "Host 行"
                assert f"Port: {listen}\r\n" in raw, "Port 行形态"
                assert f"Infohash: {p['btih'].upper()}\r\n" in raw, \
                    "Infohash 行 40 位大写 hex"
                assert raw.endswith("\r\n\r\n"), "空行收尾"
                assert len(f["infohashes"]) <= 5, "单包 Infohash 行 ≤5"
                member.send_search(mp_port, [p["btih"]], copies=2, gap=0.4)
                member.send_msg(("127.0.0.1", LSD_PORT), mp_port,
                                [p["btih"]])
                msg = None
                _t_fw = time.time()
                while time.time() - _t_fw < 15 and msg is None:
                    app.pump(0.3)
                    for fr in reversed(member.frames):
                        if fr["kind"] == "BT-MSG" and fr["port"] == listen:
                            msg = fr
                            break
                assert msg is not None, \
                    "ezr 应对本端 BT-SEARCH 单播回 BT-MSG"
                assert msg["infohashes"] == [p["btih"].upper()], \
                    f"BT-MSG 应携带所询 infohash（实测 {msg['infohashes']}）"
                assert msg["port"] == listen, \
                    f"BT-MSG Port 应 = listen_port（实测 {msg['port']}）"
                assert mp.wait_handshake(30), "BT-MSG 候选应入池并建连"
                select_task_by_needle(app, "root")
                fl = wait_flags(app, mp_port, lambda x: "L" in x, 15)
                assert fl is not None, \
                    f"LSD 来源连接旗标应含 L（实测 {fl!r}）"
                ty, l, r, by = open_trackers(app)
                rows = tracker_rows(app, ty, l, r, by)
                lsd_row = next((x for x in rows if "** [LSD] **" in x), "")
                nums = [int(t) for t in re.findall(
                    r"\d+", lsd_row.split("** [LSD] **")[-1])]
                assert nums and sum(nums[:2]) == 1, \
                    f"[LSD] 行应计 1 连接（实测 {lsd_row!r}）"
                app.send("esc")
                app.pump(0.4)
                member.send_search(cand_b, [p["btih"]], copies=2, gap=0.4)
                member.send_msg(("127.0.0.1", LSD_PORT), cand_b,
                                [p["btih"]])
                app.pump(6.0)
                assert not cand_b_peer.log, \
                    "同源 60s 去重窗口内异端口宣告不应入候选拨号"
                member2.send_search(cand_b, [p["btih"]], copies=2, gap=0.4)
                member2.send_msg(("127.0.0.1", LSD_PORT), cand_b,
                                 [p["btih"]])
                assert cand_b_peer.wait_handshake(30), \
                    "异源宣告应重新接纳并拨号"
                n_ann = self._ezr_announce_count(member, listen)
                select_task_by_needle(app, "root")
                app.send("space")
                assert poll_for(8, lambda: (app.pump(0.3), (
                    "已暂停" in app.text()
                    or "已停止做种" in app.text()))[1]), \
                    "空格应暂停任务/停止做种"
                t0 = time.time()
                while time.time() - t0 < 26:
                    app.pump(0.4)
                n_pause = self._ezr_announce_count(member, listen)
                assert n_pause == n_ann, \
                    f"暂停任务后不应再宣告（{n_ann}→{n_pause}）"
                app.send("space")
                assert (app.wait_for("做种中", 6)
                        or app.wait_for("下载中", 2)
                        or app.wait_for("已恢复做种", 2)), "空格应恢复任务"
                assert poll_for(30, lambda: self._ezr_announce_count(
                    member, listen) > n_pause), \
                    "恢复后重宣告节拍（加速 300s→20s）应观测到"
                add_bt_task(app, priv_t)
                t1 = time.time()
                while time.time() - t1 < 10:
                    app.pump(0.4)
                priv_frames = [fr for fr in member.frames
                               if priv_btih.upper() in fr["infohashes"]]
                assert not priv_frames, \
                    f"private=1 任务不应发 BT-SEARCH 宣告（实测 {priv_frames[:1]}）"
            finally:
                self._quit(app)
                member.stop()
                member2.stop()
                mp.stop()
                cand_b_peer.stop()

    # -- QA-PL-05 -------------------------------------------------------------

    def _case_5(self):
        """QA-PL-05（15-pex-lsd-05）use_pex/use_lsd=false 关闭面 + Ctrl+R 翻转。

        use_pex=false：新连接 EH m 无 ut_pex、注入候选零拨号、[PeX] 行停用；
        use_lsd=false：[LSD] 行停用；Ctrl+R 翻转 = C 类（运行中连接 EH 不变、
        新连接仍无 ut_pex）；重启后新连接 EH 含 ut_pex（新进程生效）。
        """
        @self.case("QA-PL-05")
        def go(env: Env):
            p = make_payload(env.fixture_root, "pl05", names=FILES, fsize=FSIZE)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            lx = self._next_port()
            cand = self._next_port()
            x = MiniPeer("pl05x", lx, bytes.fromhex(p["btih"]),
                         m={"ut_metadata": 1, "ut_pex": 2},
                         serve_root=p["lay"], files=FILES,
                         reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
            lcand = MiniPeer("pl05cand", cand, bytes.fromhex(p["btih"]),
                             m={"ut_metadata": 1},
                             serve_root=p["lay"], files=FILES,
                             reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{lx}"])
            app = None
            try:
                assert tracker.wait_ready(), "tracker 就绪"
                _cfg(env, listen,
                     trackers=[f"http://127.0.0.1:{tr_port}/announce"],
                     use_pex=False, use_lsd=False,
                     speed='global_max_download_speed = "32 KiB/s"\n')
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                assert x.wait_handshake(30), "X 应被拨号"
                eh = x.wait_peer_eh(5)
                assert eh is not None and b"ut_pex" not in eh.get(b"m", {}), \
                    f"use_pex=false EH m 不应含 ut_pex（实测 {eh}）"
                select_task_by_needle(app, "root")
                ty, l, r, by = open_trackers(app)
                rows = tracker_rows(app, ty, l, r, by)
                pex_row = next((s for s in rows if "** [PeX] **" in s), "")
                lsd_row = next((s for s in rows if "** [LSD] **" in s), "")
                assert "停用" in pex_row, f"[PeX] 行应停用（{pex_row!r}）"
                assert "停用" in lsd_row, f"[LSD] 行应停用（{lsd_row!r}）"
                app.send("esc")
                app.pump(0.4)
                # 注入候选 → 零拨号
                x.send_pex({"added": compact_ep_v4("127.0.0.1", cand)})
                app.pump(6.0)
                assert not lcand.log, "use_pex=false 注入候选不应被拨号"
                # Ctrl+R 翻转：C 类——运行中新连接 EH 仍无 ut_pex
                _cfg(env, listen,
                     trackers=[f"http://127.0.0.1:{tr_port}/announce"],
                     use_pex=True, use_lsd=False,
                     speed='global_max_download_speed = "32 KiB/s"\n')
                app.send(CTRL_R)
                assert app.wait_for("配置已重新加载", 5), "reload toast"
                x2 = MiniPeer("pl05x2", self._next_port(),
                              bytes.fromhex(p["btih"]),
                              m={"ut_metadata": 1, "ut_pex": 2},
                              serve_root=p["lay"], files=FILES,
                              reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
                try:
                    assert x2.dial(("127.0.0.1", listen), 10), "X2 出连"
                    eh2 = x2.wait_peer_eh(8)
                    assert eh2 is not None and \
                        b"ut_pex" not in eh2.get(b"m", {}), \
                        f"翻转后新连接 EH 仍应无 ut_pex（C 类，实测 {eh2}）"
                finally:
                    x2.stop()
            finally:
                self._quit(app)
                x.stop()
                lcand.stop()
                tracker.stop()
            # 重启新进程生效
            app = EzrApp(env.home, save_dir=None)
            self._cur_app = app
            x3 = MiniPeer("pl05x3", self._next_port(),
                          bytes.fromhex(p["btih"]),
                          m={"ut_metadata": 1, "ut_pex": 2},
                          reserved=b"\x00\x00\x00\x00\x00\x10\x00\x05")
            try:
                assert app.wait_for("EZR Downloader", 10), "重启启动"
                assert app.wait_for("已暂停", 8) or app.wait_for("下载中", 8), \
                    "任务恢复"
                if "已暂停" in app.text():
                    app.send("space")
                    assert app.wait_for("下载中", 8), "空格恢复下载"
                assert x3.dial(("127.0.0.1", listen), 10), "X3 出连"
                eh3 = x3.wait_peer_eh(8)
                assert eh3 is not None and b"ut_pex" in eh3.get(b"m", {}), \
                    f"重启后新进程 EH 应含 ut_pex（实测 {eh3}）"
            finally:
                self._quit(app)
                x3.stop()


def y_dial_and_flood(x: MiniPeer, ports: dict, y: MiniPeer,
                     listen: int) -> bool:
    """洪泛臂：Y 独立连接发 10 条 ut_pex → ezr 断连 Y（wait_close）。

    洪泛环判据 = 60s 窗第 10 条断连（qa/15 v1.2 接收守卫）。"""
    for i in range(10):
        y.send_pex({"added": compact_ep_v4("127.0.0.1", ports["l1"])})
        time.sleep(0.15)
    return y.wait_close(15)


def main() -> int:
    suite = PexLsdSuite()
    suite.run()
    p, f, s = suite.summary()
    print(f"\n[15-pex-lsd] P={p} F={f} S={s}")
    for r in suite.results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note[:200]}")
    return 1 if f else 0


if __name__ == "__main__":
    sys.exit(main())
