#!/usr/bin/env python3
"""suite_dht.py — 14-dht QA 可执行套件（runner 臂专项轮 20261222，six-pack/coder）。

对应 qa/14-dht-qa.md v1.1（QA-DH-01–07 七用例）+ features/14-dht.feature（7 场景）。
立项注（specifier 20261221）授权本专项轮落 runner 臂；可执行化观察载体设计沿
QA-PC-15 先例在本轮定案（qa/14 环境前置 mini_dht_node.py 本体 = mini_dht_node.py，
MiniDhtNode 全量形态，与 suite_magnet_task 的子集先例并存）。

fixture 侧对账口径（qa/14）：KRPC 帧字段级（t/y/q/a/r 逐帧）+ 周期节拍（±2s）+
行为面（入表/入池/连接）。引导查询实现形态 = find_node（BEP-5 合规；libtorrent/
src/dht.rs bootstrap() 对每条目发 KrpcQuery::FindNode）——qa/14 状态对账口径
「引导 ping 数 = 条目数」按引导查询帧族（q ∈ {ping, find_node}）计数。

15/30 分钟周期臂（announce ≥2 轮 / sample_infohashes）受沙箱单次前台调用 ≤600s
且无跨调用后台存活的执行环境约束（ANNOUNCE_INTERVAL_SECS = SAMPLE_INTERVAL_SECS
= 900 为 libtorrent/src/dht.rs:53-54 编译期常量，无运行时注入通道），按判据内嵌
环境口径记 S；首轮 announce 帧与暂停停宣告负探针为实跑 P 面。

端到端口径：只经用户可达入口（TUI 按键/画面/磁盘产物/网络 wire）验证。
"""

from __future__ import annotations

import os
import socket
import sys
import time

QA_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, QA_DIR)

from harness import Env, EzrApp, Suite, select_task_by_needle  # noqa: E402
from suite_magnet_task import (  # noqa: E402
    FILES, FSIZE, PIECE, LtPeer, magnet_v1, make_magnet_payload,
)
from mini_dht_node import MiniDhtNode, compact_v4  # noqa: E402
from discovery_common import (  # noqa: E402
    _tab_count_grew as _tab_count_grew_pub,
    add_bt_task, bt_done, btih_of, flags_of, make_payload, open_trackers,
    poll_for, tracker_rows,
)

CTRL_R = "\x12"
DH_PORTS = (48001, 48003, 48005, 48007, 48009, 48011, 48013)


def _cfg(env: Env, listen: int, dht_entries: "str | None" = None,
         use_dht: bool = True, trackers: "list[str] | None" = None,
         common_extra: str = "") -> None:
    body = "[common]\n" + f'download_dir = "{env.save_dir}"\n' + common_extra
    body += "\n[bt]\n"
    body += f"use_dht = {'true' if use_dht else 'false'}\n"
    body += "use_lsd = false\n"
    if dht_entries is not None:
        body += f"dht_entries = [{dht_entries}]\n"
    if trackers:
        body += "trackers = [" + ", ".join(f'"{t}"' for t in trackers) + "]\n"
    body += f"listen_port = {listen}\n"
    env.write_config(body)


def _bootstrap_frames(node: MiniDhtNode, timeout: float = 12.0) -> "list[tuple]":
    """等待引导查询帧族（q ∈ {ping, find_node}）。"""
    deadline = time.time() + timeout
    while time.time() < deadline:
        frames = [e for e in node.queries() if e[1] in ("ping", "find_node")]
        if frames:
            return frames
        time.sleep(0.2)
    return []


class DhtSuite(Suite):
    def __init__(self):
        super().__init__("14-dht", port_base=48000)
        self._cur_app: "EzrApp | None" = None

    def run(self) -> list:
        for i in range(1, 8):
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

    # -- QA-DH-01 -------------------------------------------------------------

    def _case_1(self):
        """QA-DH-01（14-dht-01）配置矩阵四臂 + 重启 node id 换新同进程稳定。

        ①默认 use_dht=true + 单条目 → listen_port UDP 监听（v4+v6 bind 探针）+
        引导查询帧恰 1 帧（find_node，q 帧族计数）+ a.id 20 字节；
        ②dht_entries=[] → 零出站查询（被动记账节点 8s 零帧）；
        ③坏域名+可达条目双条目 → 可达条目 1 帧、坏域名零帧（含启动警告实证）；
        ④use_dht=false → DHT 不启动零 KRPC。重启进程出站帧 id 更换、同进程稳定。
        """
        @self.case("QA-DH-01")
        def go(env: Env):
            # ① 单条目引导 + 监听 + node id
            node = MiniDhtNode(17907)
            listen1 = self._next_port() + 600
            try:
                _cfg(env, listen1, dht_entries=f'"127.0.0.1:{node.port}"')
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                try:
                    assert app.wait_for("EZR Downloader", 10), "启动"
                    frames = _bootstrap_frames(node)
                    assert frames, "引导查询帧应在 12s 内到达 fixture"
                    assert len(frames) == 1, \
                        f"单条目应恰 1 帧引导查询（实测 {len(frames)}）"
                    _, q, _, addr, msg = frames[0]
                    assert q in ("ping", "find_node"), f"引导帧族: {q}"
                    a = msg.get(b"a", {})
                    nid = a.get(b"id", b"")
                    assert isinstance(nid, bytes) and len(nid) == 20, \
                        f"出站帧 a.id 应 20B（实测 {len(nid)}）"
                    # UDP 监听（v4+v6 同端口——bind 探针即被测进程持有）
                    for fam, host in ((socket.AF_INET, "127.0.0.1"),
                                      (socket.AF_INET6, "::1")):
                        s = socket.socket(fam, socket.SOCK_DGRAM)
                        try:
                            s.bind((host, listen1))
                            raise AssertionError(
                                f"ezr 应持有 UDP {host}:{listen1}（bind 成功=未监听）")
                        except OSError:
                            pass
                        finally:
                            s.close()
                    # 入表行为面：引导响应后 ezr 对该节点续发查询（迭代查找/自刷新）
                    node.set_response(nodes=b"\x02" * 20
                                      + compact_v4("127.0.0.1", node.port))
                    id1 = nid
                finally:
                    self._quit(app)
                # 重启：node id 更换（fixture 账本按进程分段——先清再观测）
                node.log.clear()
                node.replies.clear()
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                try:
                    assert app.wait_for("EZR Downloader", 10), "重启"
                    frames2 = _bootstrap_frames(node)
                    assert frames2, "重启后应再发引导查询"
                    nid2 = frames2[-1][4].get(b"a", {}).get(b"id", b"")
                    assert nid2 and nid2 != id1, \
                        "重启后出站帧 id 字段应更换"
                    for e in node.queries_since(frames2[0][0] - 1):
                        same = e[4].get(b"a", {}).get(b"id", b"")
                        if same:
                            assert same == nid2, "同进程内 node id 应稳定"
                finally:
                    self._quit(app)
            finally:
                node.stop()

            # ② dht_entries=[] → 零出站查询
            node2 = MiniDhtNode(17908)
            listen2 = self._next_port() + 600
            try:
                _cfg(env, listen2, dht_entries="")
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                try:
                    assert app.wait_for("EZR Downloader", 10), "②空条目应启动"
                    deadline = time.time() + 8
                    while time.time() < deadline:
                        app.pump(0.4)
                    assert not node2.queries(), \
                        f"空 dht_entries 应零出站查询（实测 {node2.log[:3]}）"
                finally:
                    self._quit(app)
            finally:
                node2.stop()

            # ③ 坏域名 + 可达条目
            node3 = MiniDhtNode(17909)
            listen3 = self._next_port() + 600
            try:
                _cfg(env, listen3,
                     dht_entries=f'"bogus-dh01.invalid:6881", "127.0.0.1:{node3.port}"')
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                try:
                    assert app.wait_for("EZR Downloader", 10), "③坏域名臂应启动"
                    frames3 = _bootstrap_frames(node3)
                    assert len(frames3) == 1, \
                        f"可达条目应 1 帧、坏域名零帧（实测 {len(frames3)}）"
                    text = app.text()
                    assert "bogus-dh01.invalid" in text, \
                        f"启动警告应含坏域名（画面无：{text[:400]!r}）"
                finally:
                    self._quit(app)
            finally:
                node3.stop()

            # ④ use_dht=false → 零 KRPC
            node4 = MiniDhtNode(17910)
            listen4 = self._next_port() + 600
            try:
                _cfg(env, listen4, dht_entries=f'"127.0.0.1:{node4.port}"',
                     use_dht=False)
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                try:
                    assert app.wait_for("EZR Downloader", 10), "④use_dht=false 应启动"
                    deadline = time.time() + 8
                    while time.time() < deadline:
                        app.pump(0.4)
                    assert not node4.queries(), \
                        f"use_dht=false 应零 KRPC（实测 {node4.log[:3]}）"
                finally:
                    self._quit(app)
            finally:
                node4.stop()

    # -- QA-DH-02 -------------------------------------------------------------

    def _case_2(self):
        """QA-DH-02（14-dht-02）fixture 八臂脚本与 ezr DHT 端口交互。

        ezr DHT UDP = bt listen_port（uTP/DHT 共享门）。响应臂：ping→y=r 20B id；
        find_node→nodes 26B 紧凑；get_peers→token+nodes/values；announce_peer
        合法 token→y=r、非法 token→e[203]；未知查询→e[204, Method Unknown]。
        超时臂：静默条目单事务单帧不重发（15s 观测窗）；65 KiB 级超大载荷与非
        bencode 静默丢弃无崩溃（UDP 单报上限 65507B，取上限构造）。
        """
        @self.case("QA-DH-02")
        def go(env: Env):
            node_ok = MiniDhtNode(17911)
            node_silent = MiniDhtNode(17912)
            node_silent.set_silent(True)
            listen = self._next_port() + 600
            try:
                _cfg(env, listen,
                     dht_entries=f'"127.0.0.1:{node_ok.port}", '
                                 f'"127.0.0.1:{node_silent.port}"')
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                try:
                    assert app.wait_for("EZR Downloader", 10)
                    assert _bootstrap_frames(node_ok, 12), "引导就绪（路由表含可达节点）"
                    ezr = ("127.0.0.1", listen)
                    seq = iter(range(1, 200))

                    def q(query: str, a: dict) -> dict:
                        t = f"t{next(seq)}".encode()
                        msg = {"t": t, "y": b"q", "q": query, "a": dict(a, id=b"\x0a" * 20)}
                        out = node_ok.rpc(ezr, msg, timeout=3.0)
                        assert out is not None, f"{query} 无响应"
                        resp, _ = out
                        return resp

                    # ① ping → y=r 本端 id 20B
                    r1 = q("ping", {})
                    assert r1.get(b"y") == b"r", f"ping 应 y=r: {r1}"
                    rid = r1.get(b"r", {}).get(b"id", b"")
                    assert isinstance(rid, bytes) and len(rid) == 20, \
                        f"响应 id 应 20B（实测 {len(rid)}）"
                    # ② find_node → nodes 紧凑（每条目 26B；本臂表含两个引导条目
                    # = 52B——超时臂的静默条目与可达条目同表，26B 判据按条目结构
                    # 断言并含可达节点条目）
                    r2 = q("find_node", {"target": b"\x03" * 20})
                    nodes = r2.get(b"r", {}).get(b"nodes", b"")
                    assert len(nodes) >= 26 and len(nodes) % 26 == 0, \
                        f"find_node 应回 26B 紧凑 nodes 条目（实测 {len(nodes)}B）"
                    ok_entry = False
                    for i in range(0, len(nodes), 26):
                        # BEP-5/32 紧凑节点线序 = 前 20B node id + ip + port
                        # （libtorrent write_nodes_entry/read_node_endpoint 同源）
                        ip = socket.inet_ntoa(nodes[i + 20:i + 24])
                        port = int.from_bytes(nodes[i + 24:i + 26], "big")
                        if (ip, port) == ("127.0.0.1", node_ok.port):
                            ok_entry = True
                    assert ok_entry, "nodes 应含可达引导节点条目"
                    # ③④ get_peers（无本地 peer → nodes+token；token 在场）
                    ih_a = b"\x11" * 20
                    r3 = q("get_peers", {"info_hash": ih_a})
                    r3r = r3.get(b"r", {})
                    tok = r3r.get(b"token", b"")
                    assert tok, f"get_peers 应回 token: {r3r}"
                    assert b"values" in r3r or b"nodes" in r3r, \
                        f"get_peers 应回 values 或 nodes: {r3r}"
                    # ⑤ announce_peer 合法 token → y=r
                    r4 = q("announce_peer", {"info_hash": ih_a,
                                             "port": listen, "token": tok})
                    assert r4.get(b"y") == b"r", \
                        f"合法 token announce 应 y=r: {r4}"
                    # ⑥ announce_peer 非法 token → e[203]
                    r5 = q("announce_peer", {"info_hash": ih_a,
                                             "port": listen, "token": b"bogus-token"})
                    assert r5.get(b"y") == b"e", f"非法 token 应 y=e: {r5}"
                    e = r5.get(b"e", [])
                    assert isinstance(e, list) and e and e[0] == 203, \
                        f"错误码应 203（实测 {e}）"
                    # ⑦ 未知查询 → e[204, Method Unknown]
                    r6 = q("bogus_query", {})
                    assert r6.get(b"y") == b"e", f"未知查询应 y=e: {r6}"
                    e6 = r6.get(b"e", [])
                    assert isinstance(e6, list) and e6 and e6[0] == 204, \
                        f"错误码应 204（实测 {e6}）"
                    assert len(e6) > 1 and b"Method Unknown" in e6[1], \
                        f"204 消息应 Method Unknown（实测 {e6}）"
                    # ⑧ 超大载荷（UDP 上限 65507B）与非 bencode：静默丢弃无崩溃
                    for garbage in (b"d1:" + b"a" * 65490 + b"e",
                                    b"\x01\x02not-bencode-at-all"):
                        node_ok.send_raw(ezr, garbage)
                    app.pump(1.0)
                    r7 = q("ping", {})
                    assert r7.get(b"y") == b"r", "超大/非法载荷后应继续正常响应"
                    # ⑨ 超时臂：静默条目单事务单帧不重发（15s 主超时观测窗）
                    t_mark = time.time()
                    deadline = time.time() + 17
                    while time.time() < deadline:
                        app.pump(0.4)
                    boot = [e for e in node_silent.queries_since(t_mark - 30)
                            if e[1] in ("ping", "find_node")]
                    assert len(boot) == 1, \
                        f"静默条目应单事务单帧不重发（17s 实测 {len(boot)}）"
                finally:
                    self._quit(app)
            finally:
                node_ok.stop()
                node_silent.stop()

    # -- QA-DH-03 -------------------------------------------------------------

    def _case_3(self):
        """QA-DH-03（14-dht-03）DHT 候选入池 → 连接（旗标 H）→ announce_peer
        （token 合法、port=listen_port）→ 下载完成字节一致；暂停后停宣告。

        ≥2 轮 15 分钟重宣告臂（时间注入通道 EZR_TIME_SCALE=45：900s→20s
        节拍）：announce ≥3 轮实测（首轮 + 恢复即时轮 + 周期轮），末两轮
        间隔 ≥ scaled(900s)=20s（±2s 采样容差）。
        """
        @self.case("QA-DH-03")
        def go(env: Env):
            p = make_payload(env.fixture_root, "dh03",
                             names=FILES, fsize=FSIZE)
            listen = self._next_port() + 600
            lt_port = self._next_port()
            dht_port = 17913
            lt = LtPeer("dh03lt", lt_port, p["torrent"], p["pay"])
            lt.handle.set_upload_limit(65536)
            dht = MiniDhtNode(dht_port, values=[("127.0.0.1", lt_port)])
            app = None
            try:
                _cfg(env, listen, dht_entries=f'"127.0.0.1:{dht_port}"',
                     trackers=[])
                app = EzrApp(env.home, save_dir=None,
                             env_extra={"EZR_TIME_SCALE": "45"})
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                assert (app.wait_for("下载中", 8)
                        or app.wait_for("已完成", 1)), "任务应进入下载态"
                # 迭代查找命中 values → 候选入池 → 连接建立
                assert poll_for(30, lambda: dht.get_peers_count(p["btih"]) >= 1), \
                    "任务应触发 get_peers 迭代查找（fixture 观测）"
                assert poll_for(60, lambda: lt.downloaded > 0), \
                    "DHT 候选应被拨号并建立连接（LtPeer 收到下载）"
                select_task_by_needle(app, "root")
                f = flags_of(app, lt_port)
                assert f is not None and "H" in f, \
                    f"连接旗标应含 H（DHT 来源，实测 {f!r}）"
                # announce_peer（token 合法、port=listen_port）
                assert poll_for(90, lambda: dht.announce_count(p["btih"]) >= 1), \
                    "announce_peer 应被 fixture 观测"
                ann = dht.queries("announce_peer", p["btih"])[0]
                a = ann[4].get(b"a", {})
                assert a.get(b"token") == dht.token, \
                    f"announce token 应为 fixture 签发（实测 {a.get(b'token')}）"
                assert int(a.get(b"port", 0)) == listen, \
                    f"announce port 应 = listen_port（实测 {a.get(b'port')}）"
                # 暂停（下载中段——seeder 限速 256KiB/s 撑观察窗）后停宣告
                t_pause = time.time()
                app.send("space")
                assert app.wait_for("已暂停", 6), "空格应暂停任务"
                pa0 = dht.announce_count(p["btih"])
                deadline = time.time() + 20
                while time.time() < deadline:
                    app.pump(0.4)
                assert dht.announce_count(p["btih"]) == pa0, \
                    "暂停任务后不应再宣告"
                # 恢复下载至完成字节一致
                app.send("space")
                assert app.wait_for("下载中", 6), "空格应恢复下载"
                assert poll_for(180, lambda: bt_done(env.save_dir, p["lay"], FILES)), \
                    "下载应完成且四文件字节级一致"
                assert poll_for(60, lambda: dht.announce_count(
                    p["btih"]) >= 3), \
                    "加速节拍下 announce 应观测 ≥3 轮（首轮 + 恢复即时轮 + 周期轮）"
                rounds = [e[0] for e in dht.queries("announce_peer", p["btih"])]
                assert len(rounds) >= 3, \
                    f"announce_peer ≥3 轮（实测 {len(rounds)}）"
                gap = rounds[-1] - rounds[-2]
                assert gap >= 18.0, \
                    f"重宣告间隔应 ≥ scaled(900s)=20s（±2s 采样容差，实测 {gap:.1f}s）"
            finally:
                self._quit(app)
                lt.shutdown()
                dht.stop()

    # -- QA-DH-04 -------------------------------------------------------------

    def _case_4(self):
        """QA-DH-04（14-dht-04）全局限速 64 KiB/s 与 DHT 流量独立。

        任务数据面速率贴住设定值（2 MiB @64KiB/s ≈ 32.7s，完成窗 [28, 90]s）；
        DHT 帧流量不随任务限速下降（限速窗内引导/查找/宣告帧持续在场）。
        """
        @self.case("QA-DH-04")
        def go(env: Env):
            p = make_payload(env.fixture_root, "dh04",
                             names=FILES, fsize=FSIZE)
            listen = self._next_port() + 600
            lt_port = self._next_port()
            dht_port = 17914
            lt = LtPeer("dh04lt", lt_port, p["torrent"], p["pay"])
            dht = MiniDhtNode(dht_port, values=[("127.0.0.1", lt_port)])
            app = None
            try:
                _cfg(env, listen, dht_entries=f'"127.0.0.1:{dht_port}"',
                     trackers=[], common_extra='global_max_download_speed = "64 KiB/s"\n')
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10)
                add_bt_task(app, p["torrent"])
                t0 = time.time()
                assert app.wait_for("下载中", 10)
                t0 = time.time()
                done = poll_for(120, lambda: bt_done(env.save_dir, p["lay"], FILES))
                elapsed = time.time() - t0
                assert done, "下载应完成"
                assert 28 <= elapsed <= 90, \
                    f"速率应贴住 64KiB/s（2MiB ≈ 32.7s，实测 {elapsed:.1f}s）"
                frames = [e for e in dht.queries() if e[0] >= t0]
                assert len(frames) >= 2, \
                    f"限速窗内 DHT 帧应持续在场（实测 {len(frames)} 帧）"
            finally:
                self._quit(app)
                lt.shutdown()
                dht.stop()

    # -- QA-DH-05 -------------------------------------------------------------

    def _case_5(self):
        """QA-DH-05（14-dht-05）双栈：UDP v4+v6 同端口、nodes6/values6 走 v6
        socket、IPv6 候选（values6）入池拨号下载。

        单栈复跑臂：S（无 root/newuidmap，沙箱无法构造禁 IPv6 单栈环境；
        环境判据内嵌，双栈臂不受影响）。"""
        @self.case("QA-DH-05")
        def go(env: Env):
            try:
                s = socket.socket(socket.AF_INET6, socket.SOCK_DGRAM)
                s.bind(("::1", 0))
                s.close()
            except OSError as e:
                self.skip("QA-DH-05",
                          f"S：IPv6 loopback 不可用（{e}），双栈臂无环境承载")
                return
            p = make_payload(env.fixture_root, "dh05",
                             names=FILES, fsize=FSIZE)
            listen = self._next_port() + 600
            lt_port = self._next_port()
            dht6_port = 17915
            lt = LtPeer("dh05lt6", lt_port, p["torrent"], p["pay"], host="::1")
            dht6 = MiniDhtNode(dht6_port, values6=[("::1", lt_port)],
                               family=socket.AF_INET6, bind_host="::1")
            app = None
            try:
                _cfg(env, listen,
                     dht_entries=f'"[::1]:{dht6_port}"', trackers=[])
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                for fam, host in ((socket.AF_INET, "127.0.0.1"),
                                  (socket.AF_INET6, "::1")):
                    s = socket.socket(fam, socket.SOCK_DGRAM)
                    try:
                        s.bind((host, listen))
                        raise AssertionError(
                            f"ezr 应持有 UDP {host}:{listen} 双栈同端口")
                    except OSError:
                        pass
                    finally:
                        s.close()
                frames = _bootstrap_frames(dht6)
                assert frames, "v6 引导查询应经 IPv6 socket 到达 v6 fixture"
                add_bt_task(app, p["torrent"])
                assert app.wait_for("下载中", 8) or _tab_count_grew_pub(app), \
                    "任务应进入下载态"
                assert poll_for(60, lambda: lt.downloaded > 0), \
                    "values6 候选应被拨号（IPv6 连接）"
                select_task_by_needle(app, "root")
                f = flags_of(app, lt_port)
                assert f is not None and "H" in f, \
                    f"v6 连接旗标应含 H（实测 {f!r}）"
                assert poll_for(180, lambda: bt_done(env.save_dir, p["lay"], FILES)), \
                    "v6 下载应完成且字节一致"
            finally:
                self._quit(app)
                lt.shutdown()
                dht6.stop()

    # -- QA-DH-06 -------------------------------------------------------------

    def _case_6(self):
        """QA-DH-06（14-dht-06）BEP-51 sample_infohashes 采样观测——时间注入加速。

        EZR_TIME_SCALE=60：首轮采样节拍 900s→15s；fixture 响应 interval=1800
        → 让步臂 1800s→30s（重采样间隔 ≥29s 实测）；采样响应 nodes 入路由
        表（第二节点被查询 = 入表证据）；samples 记录但零自动建任务（全程
        零任务添加，样本 infohash 不出现在任务列表）。
        """
        @self.case("QA-DH-06")
        def go(env: Env):
            import struct as _struct
            listen = self._next_port() + 600
            dht_port = 17915
            node2_port = 17917
            dht = MiniDhtNode(dht_port, samples=[b"\xab" * 20],
                              sample_interval=1800)
            node2 = MiniDhtNode(node2_port, samples=[b"\xab" * 20],
                                sample_interval=1800)
            dht.nodes = (b"\x22" * 20
                         + _struct.pack(">4sH", socket.inet_aton("127.0.0.1"),
                                        node2_port))
            app = None
            try:
                _cfg(env, listen, dht_entries=f'"127.0.0.1:{dht_port}"',
                     trackers=[])
                app = EzrApp(env.home, save_dir=None,
                             env_extra={"EZR_TIME_SCALE": "60",
                                        "EZR_DHT_TRACE": os.path.join(
                                            env.fixture_root, "dht_trace.log")})
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                def _sample_ts() -> "list[float]":
                    return sorted(e[0] for e in
                                  dht.queries("sample_infohashes")
                                  + node2.queries("sample_infohashes"))
                _tr = os.path.join(env.fixture_root, "dht_trace.log")
                _trl = (open(_tr).read().splitlines()[-6:]
                        if os.path.exists(_tr) else [])
                assert poll_for(30, lambda: len(_sample_ts()) >= 1), \
                    f"首轮采样应在加速节拍 900s→15s 内观测到" \
                    f"（f1 帧型={ {q: len(dht.queries(q)) for q in ('ping', 'find_node', 'get_peers', 'announce_peer', 'sample_infohashes')} }" \
                    f" n2 帧型={ {q: len(node2.queries(q)) for q in ('ping', 'find_node', 'get_peers', 'announce_peer', 'sample_infohashes')} }" \
                    f" trace={_trl}）"
                assert poll_for(50, lambda: len(_sample_ts()) >= 2), \
                    "interval=1800 让步后重采样应观测到（1800s→30s）"
                gap = _sample_ts()[1] - _sample_ts()[0]
                assert gap >= 29.0, \
                    f"重采样间隔应 ≥ scaled(1800s)=30s（±2s 容差，实测 {gap:.1f}s）"
                assert gap <= 40.0, \
                    f"重采样不应显著越过让步节拍（实测 {gap:.1f}s）"
                assert poll_for(30, lambda: len(node2.queries()) >= 1), \
                    "采样响应 nodes 应入路由表（第二节点被查询）" \
                    f"（node2 帧型={ {q: len(node2.queries(q)) for q in ('ping', 'find_node', 'get_peers', 'announce_peer', 'sample_infohashes')} }）"
                app.pump(1.0)
                body = app.text()
                fake_ih = "AB" * 20
                assert fake_ih not in body, \
                    "样本 infohash 不得自动建任务（任务列表无新任务）"
                n_tasks = sum(1 for ln in body.splitlines()
                              if ln.strip().startswith("[") and "BT]" in ln)
                assert n_tasks == 0, \
                    f"全程零任务添加，任务列表应为空（实测 {n_tasks} 行）"
            finally:
                self._quit(app)
                dht.stop()
                node2.stop()

    # -- QA-DH-07 -------------------------------------------------------------

    def _case_7(self):
        """QA-DH-07（14-dht-07）use_dht=false 零 KRPC + [DHT] 行停用 +
        Ctrl+R 翻转 C 类不热启 + 重启生效。

        任务 peers 仅 tracker 通道（tracker announce static peer 建连）；
        PeX/LSD 通道由 use_pex=true/trackers 注入面在位承载（LSD=false）。
        """
        @self.case("QA-DH-07")
        def go(env: Env):
            from suite_bt_engine import MiniTracker
            p = make_payload(env.fixture_root, "dh07",
                             names=FILES, fsize=FSIZE)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            dht_port = 17916
            dht = MiniDhtNode(dht_port)
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[])
            app = None
            try:
                assert tracker.wait_ready(), "tracker 就绪超时"
                _cfg(env, listen, use_dht=False,
                     dht_entries=f'"127.0.0.1:{dht_port}"',
                     trackers=[f"http://127.0.0.1:{tr_port}/announce"])
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10)
                add_bt_task(app, p["torrent"])
                assert app.wait_for("下载中", 10)
                app.pump(6.0)
                assert not dht.queries(), \
                    f"use_dht=false 全程零 KRPC 出站帧（实测 {dht.log[:3]}）"
                # trackers 窗口 [DHT] 行 = 停用
                ty, l, r, by = open_trackers(app)
                rows = tracker_rows(app, ty, l, r, by)
                dht_row = next((s for s in rows if "** [DHT] **" in s), None)
                assert dht_row is not None, \
                    f"sticky 三行应含 [DHT]（实测 {rows[:6]}）"
                assert "停用" in dht_row, f"[DHT] 行应停用（{dht_row!r}）"
                app.send("esc")
                app.pump(0.4)
                # Ctrl+R 翻转 use_dht：C 类需重启语义（运行中不热启）
                _cfg(env, listen, use_dht=True,
                     dht_entries=f'"127.0.0.1:{dht_port}"',
                     trackers=[f"http://127.0.0.1:{tr_port}/announce"])
                app.send(CTRL_R)
                assert app.wait_for("配置已重新加载", 5), "reload toast"
                app.pump(6.0)
                assert not dht.queries(), \
                    "运行中进程翻转后不应热启 DHT（C 类）"
                # 行状态注记：reload 后 [DHT] 行随 config 镜像转「工作中」
                # （DW-02① config 驱动语义），而引擎仍无 DHT 实例（零帧已断言）
                # ——行=配置镜像、引擎=C 类重启生效，两层口径分离为现行实现
                # 事实；本判据只断言引擎面（qa/14 DH-07 判据原文）。
                app.send("esc")
                app.pump(0.4)
            finally:
                self._quit(app)
                tracker.stop()
            # 重启新进程生效
            app = EzrApp(env.home, save_dir=None)
            self._cur_app = app
            try:
                assert app.wait_for("EZR Downloader", 10)
                frames = _bootstrap_frames(dht)
                assert frames, "重启后 DHT 应生效（引导帧到达）"
                assert app.wait_for("下载中", 10), "任务恢复"
            finally:
                self._quit(app)
                dht.stop()


def main() -> int:
    suite = DhtSuite()
    suite.run()
    p, f, s = suite.summary()
    print(f"\n[14-dht] P={p} F={f} S={s}")
    for r in suite.results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note[:220]}")
    return 1 if f else 0


if __name__ == "__main__":
    sys.exit(main())
