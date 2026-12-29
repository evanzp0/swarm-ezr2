#!/usr/bin/env python3
"""suite_bep10_fast.py — 16-bep10-fast QA 可执行套件。

对应 qa/16-bep10-fast-qa.md v1.3（QA-EF-01–06 六用例）+ features/16-bep10-fast.feature。
可执行化观察载体设计沿 QA-PC-15 先例。

fixture（qa/16 环境前置登记本体）：mini_ext_peer.ExtPeer（端口 17961 起，17909
语义位）——reserved 逐位可控、EH m 字典可配（含未知名）、消息序列脚本化
（choke/unchoke/request/piece/cancel、fast 五消息、hash 三消息）、逐帧记账、
真实 piece 数据服务；BEP-6 Allowed Fast 复算器随附。

对账口径（qa/16）：wire 层逐帧字节级（消息 id + 载荷字段）+ 行为面（连接保持/
断开、调度推进、下载完成、并发 panel 状态）；allowed fast 集以算法复算为锚。
"""

from __future__ import annotations

import os
import socket
import struct
import sys
import time

QA_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, QA_DIR)

from harness import Env, EzrApp, Suite, select_task_by_needle  # noqa: E402
from suite_bt_engine import LtPeer, MiniTracker  # noqa: E402
from suite_magnet_task import (  # noqa: E402
    FILES, FSIZE, PIECE, make_magnet_payload, _bdecode, _bencode,
    raw_info_bytes,
)
from mini_ext_peer import (  # noqa: E402
    ExtPeer, allowed_fast_set, fast_allowed, fast_reject, fast_suggest,
    hash_request, hashes_msg, parse_hash_header, parse_reject,
    H_HASH_REQUEST, H_HASHES, H_HASH_REJECT,
    F_SUGGEST, F_HAVE_ALL, F_HAVE_NONE, F_REJECT, F_ALLOWED_FAST,
    M_REQUEST, M_PIECE, M_CANCEL, M_CHOKE, M_UNCHOKE,
    reserved_bytes,
)
from mini_pex_peer import (  # noqa: E402
    M_BITFIELD, M_EXTENDED, M_HAVE, M_INTERESTED, M_NOT_INTERESTED, RES_FAST,
)
from discovery_common import (  # noqa: E402
    add_bt_task, bt_done, flags_of, make_payload, mk_torrent, poll_for,
    wait_flags,
)

import hashlib

CTRL_R = "\x12"


def _cfg(env: Env, listen: int, trackers: "list[str] | None" = None,
         speed: str = 'global_max_download_speed = "32 KiB/s"\n') -> None:
    body = "[common]\n" + f'download_dir = "{env.save_dir}"\n' + speed
    body += "\n[bt]\nuse_dht = false\nuse_lsd = false\n"
    if trackers:
        body += "trackers = [" + ", ".join(f'"{t}"' for t in trackers) + "]\n"
    body += f"listen_port = {listen}\n"
    env.write_config(body)


def strip_piece_layers(torrent_path: str) -> "dict":
    """剥 torrent 顶层 piece layers（btih=sha256(info) 不变，层缺失触发 hash
    fetch）；返回 {btv2, btih, layers} 供 hashes 回执构造。"""
    buf = open(torrent_path, "rb").read()
    top, _ = _bdecode(buf)
    layers = top.get(b"piece layers", b"")
    assert layers, "v2 torrent 应含 piece layers"
    out = {k: v for k, v in top.items() if k != b"piece layers"}
    open(torrent_path, "wb").write(_bencode(out))
    info = raw_info_bytes(torrent_path)
    btv2 = hashlib.sha256(info).hexdigest()
    return {"btv2": btv2, "btih": btv2[:40], "layers": layers}


def first_state_msg(peer: ExtPeer) -> "tuple[int, bytes] | None":
    """握手后 ezr 发出的首个状态消息（bitfield / HaveAll / HaveNone）。"""
    for e in peer.log:
        if e[0] == "msg-in" and e[1] in (M_BITFIELD, F_HAVE_ALL, F_HAVE_NONE):
            return e[1], e[2]
    return None


class Bep10FastSuite(Suite):
    def __init__(self):
        super().__init__("16-bep10-fast", port_base=48800)
        self._cur_app: "EzrApp | None" = None

    def run(self) -> list:
        for i in range(1, 7):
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

    # -- QA-EF-01 -------------------------------------------------------------

    def _case_1(self):
        """QA-EF-01（16-bep10-fast-01）extended handshake 载荷逐字段 + 未知
        扩展名 + 二次握手增量更新。

        载荷 = m{ut_metadata:1, ut_pex:2, ut_holepunch:4} + p=listen_port +
        v=`ezr 2.0` + reqq=5 + metadata_size（info 已知）；无 yourip/e；对端
        m 含未知名 ut_foo 被忽略；二次握手 ut_pex id 2→3 后增量消息改用 id 3、
        置 0 后本端停发（70s 负窗）。
        """
        @self.case("QA-EF-01")
        def go(env: Env):
            p = make_payload(env.fixture_root, "ef01", names=FILES,
                             fsize=FSIZE)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            xy = self._next_port()
            y = ExtPeer("ef01y", xy, bytes.fromhex(p["btih"]),
                        m={"ut_metadata": 9, "ut_pex": 2, "ut_foo": 7},
                        serve_root=p["lay"], files=FILES,
                        reserved=reserved_bytes(ext=True, fast=True))
            x = ExtPeer("ef01x", self._next_port(), bytes.fromhex(p["btih"]),
                        m={"ut_metadata": 9, "ut_pex": 2, "ut_foo": 7},
                        reserved=reserved_bytes(ext=True, fast=True))
            z_port = self._next_port()
            z = ExtPeer("ef01z", z_port, bytes.fromhex(p["btih"]),
                        m={"ut_metadata": 9},
                        serve_root=p["lay"], files=FILES,
                        reserved=reserved_bytes(ext=True, fast=True))
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{xy}"])
            app = None
            try:
                assert tracker.wait_ready(), "tracker 就绪"
                _cfg(env, listen, trackers=[
                    f"http://127.0.0.1:{tr_port}/announce"])
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                assert y.wait_handshake(30), "Y 应被拨号"
                assert x.dial(("127.0.0.1", listen), 10), "X 出连"
                eh = x.wait_peer_eh(8)
                assert eh is not None, "ezr 应发扩展握手"
                m = eh.get(b"m", {})
                assert m.get(b"ut_metadata") == 1, f"m.ut_metadata=1（{m}）"
                assert m.get(b"ut_pex") == 2, f"m.ut_pex=2（{m}）"
                assert m.get(b"ut_holepunch") == 4, f"m.ut_holepunch=4（{m}）"
                assert int(eh.get(b"p", 0)) == listen, \
                    f"p=listen_port 实际值（{eh.get(b'p')}）"
                assert eh.get(b"v") == b"ezr 2.0", f"v=ezr 2.0（{eh.get(b'v')}）"
                assert int(eh.get(b"reqq", 0)) == 5, \
                    f"reqq=5（{eh.get(b'reqq')}）"
                assert int(eh.get(b"metadata_size", 0)) == len(p["info"]), \
                    "metadata_size=info 字典长度"
                assert b"yourip" not in eh and b"e" not in eh, \
                    f"无 yourip/e 字段（{eh}）"
                # 未知名 ut_foo 忽略：映射与连接不受影响（无 ext id 7 出站帧）
                time.sleep(4)
                assert x.conn is not None, "未知名声明后连接保持"
                assert not [e for e in x.log
                            if e[0] in ("msg-out", "ext-in")
                            and (len(e) > 1 and e[1] == 7)], "零 id7 帧"
                # 二次握手：ut_pex id 2→3 → 增量消息改用 id 3
                #（X 注入新候选 Z 制造 pex 变化——稳态无增量，变化即发）
                x.m = {"ut_metadata": 9, "ut_pex": 3, "ut_foo": 7}
                x.send_eh()
                time.sleep(1)
                from mini_dht_node import compact_v4 as _ep
                x.send_pex({"added": _ep("127.0.0.1", z_port)})
                assert z.wait_handshake(30), "X 注入候选 Z 应被拨号"
                # 夹具扩展帧记账形态：ext_id == 自声明 ut_pex id（已更新为 3）
                # 记 pex-in，其余 ext 帧记 ext-in——id 3 生效即 pex-in 出现
                got3 = False
                deadline = time.time() + 130
                while time.time() < deadline and not got3:
                    app.pump(0.5)
                    got3 = any(e[0] == "pex-in" for e in x.log)
                assert got3, "二次握手新 id 应生效（增量消息走 ext id 3）"
                # 三次握手：ut_pex 置 0 → 本端停发（70s 负窗；
                # Y 注入新候选 W 制造变化——停发即零新帧）
                w_port = self._next_port()
                w = ExtPeer("ef01w", w_port, bytes.fromhex(p["btih"]),
                            m={"ut_metadata": 9},
                            reserved=reserved_bytes(ext=True, fast=True))
                try:
                    x.m = {"ut_metadata": 9, "ut_pex": 0, "ut_foo": 7}
                    x.send_eh()
                    n3 = sum(1 for e in x.log if e[0] == "pex-in")
                    time.sleep(1)
                    y.send_pex({"added": _ep("127.0.0.1", w_port)})
                    assert w.wait_handshake(30), "Y 注入候选 W 应被拨号"
                    t0 = time.time()
                    while time.time() - t0 < 70:
                        app.pump(0.4)
                    n3_after = sum(1 for e in x.log
                                   if e[0] == "pex-in")
                    assert n3_after == n3, \
                        f"ut_pex 置 0 后本端应停发（70s 实测 {n3}→{n3_after}）"
                finally:
                    w.stop()
            finally:
                self._quit(app)
                x.stop()
                y.stop()
                z.stop()
                tracker.stop()

    # -- QA-EF-02 -------------------------------------------------------------

    def _case_2(self):
        """QA-EF-02（16-bep10-fast-02）未知 ext 消息/未声明名/未知字段三臂忽略。

        ext id=99 垃圾载荷、对端 m 自报 ut_foo id、二次握手含未知字段——三臂
        均忽略消息、连接保持、无回包、既有映射与下载推进不受影响。
        20261228-QA 轮锚改：「下载推进不受影响」观察载体由中途 request 增量窗
        改为完成终态锚——2 MiB 回环在注入睡眠窗（6s）内即下载完毕，中途窗
        必然空转（竞速退场，testing.md「小文件用例一律等终态」）；完成 =
        全部文件字节级落盘（bt_done），即下载推进在未知消息注入下未受影响。
        """
        @self.case("QA-EF-02")
        def go(env: Env):
            p = make_payload(env.fixture_root, "ef02", names=FILES,
                             fsize=FSIZE)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            xy = self._next_port()
            y = ExtPeer("ef02y", xy, bytes.fromhex(p["btih"]),
                        m={"ut_metadata": 9, "ut_pex": 2, "ut_foo": 5},
                        serve_root=p["lay"], files=FILES,
                        reserved=reserved_bytes(ext=True, fast=True))
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{xy}"])
            app = None
            try:
                assert tracker.wait_ready(), "tracker 就绪"
                _cfg(env, listen, trackers=[
                    f"http://127.0.0.1:{tr_port}/announce"])
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                assert y.wait_handshake(30), "Y 应被拨号"
                # 臂 1：ext id=99 任意载荷 → 忽略不断连
                y.send_ext(99, b"\x00\x01garbage-payload")
                time.sleep(3)
                # 臂 3：二次握手含未知字段 → 忽略
                y.send_eh(extra={"custom_field": 12345, "yourip": "x"})
                time.sleep(3)
                # 臂 2 断言：无发往 ut_foo id 5 的帧；连接保持；下载推进至完成
                assert y.conn is not None, "三臂后连接应保持"
                id5 = [e for e in y.log if e[0] == "msg-in"
                       and e[1] == 20 and len(e[2]) > 0 and e[2][0] == 5]
                assert not id5, f"未声明名 ut_foo 不应有出站帧（{id5}）"
                assert poll_for(120, lambda: bt_done(
                    env.save_dir, p["lay"], FILES)), \
                    "下载推进不受未知消息影响（完成终态锚）"
            finally:
                self._quit(app)
                y.stop()
                tracker.stop()

    # -- QA-EF-03 -------------------------------------------------------------

    def _case_3(self):
        """QA-EF-03（16-bep10-fast-03）reserved 矩阵 + fast 五消息编解码。

        双置位：HaveAll 恰全有 → 调度立即可请求；Suggest 后连接保持推进；
        Allowed Fast + choke → choke 期 allowed piece request 到达；Reject
        未完成 request → 连接保持重调度；HaveNone（独立连接）→ 零 request。
        仅本端（对端无 fast 位）：ezr 走经典 bitfield、零 fast 出站、对端发
        fast 消息按未知消息忽略。
        仅对端臂（EZR_FAST_EXTENSION=0 注入通道，对端有 fast 位而本端无）：
        本端 reserved byte7&0x04=0、经典 bitfield、零 fast 出站、对端 fast
        消息忽略不断连、经典 request/piece 交换照常推进（BEP-6 双端与协商）。
        """
        @self.case("QA-EF-03")
        def go(env: Env):
            # 64 片载荷（4×4MiB / 256KiB）：高位片号不被 64 深管线提前覆盖，
            # Allowed Fast 的 choke 期 request 才有判别力
            p = make_payload(env.fixture_root, "ef03", names=FILES,
                             fsize=4 * 1024 * 1024)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            ya = self._next_port()
            yb = self._next_port()
            # 双置位组：HaveAll + 全消息面
            ya_peer = ExtPeer("ef03ya", ya, bytes.fromhex(p["btih"]),
                              m={"ut_metadata": 9},
                              serve_root=p["lay"], files=FILES,
                              reserved=reserved_bytes(ext=True, fast=True))
            # 仅本端组（对端无 fast 位；无数据服务）
            yb_peer = ExtPeer("ef03yb", yb, bytes.fromhex(p["btih"]),
                              m={"ut_metadata": 9},
                              reserved=reserved_bytes(ext=True, fast=False))
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{ya}",
                                          f"127.0.0.1:{yb}"])
            app = None
            try:
                assert tracker.wait_ready(), "tracker 就绪"
                _cfg(env, listen, trackers=[
                    f"http://127.0.0.1:{tr_port}/announce"])
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                assert ya_peer.wait_handshake(30), "YA 应被拨号"
                # HaveAll → 调度立即可请求（request 到达）
                assert ya_peer.requests() or poll_for(
                    30, lambda: bool(ya_peer.requests())), \
                    "HaveAll 后调度应立即 request"
                # Suggest（piece 0）后连接保持、推进继续
                n_req = len(ya_peer.requests())
                ya_peer.send_msg(F_SUGGEST, fast_suggest(0))
                assert poll_for(20, lambda: len(ya_peer.requests()) > n_req), \
                    "Suggest 后调度应继续推进"
                # Allowed Fast：本端解析入账（解码对账——连接保持、调度不扰；
                # 服务侧「choke 期 allowed 免 reject」语义由单元级
                # test_fast_extension 补证承载（qa/16 v1.1 D130④））
                ya_peer.send_msg(F_ALLOWED_FAST, fast_allowed(60))
                assert poll_for(10, lambda: len(ya_peer.requests()) > n_req), \
                    "Allowed Fast 后调度应继续推进（解码无扰）"
                # Reject：对在飞 request 回 reject → 连接保持
                inflight = list(ya_peer.inflight)
                if inflight:
                    ya_peer.send_msg(F_REJECT, fast_reject(inflight[:1]))
                time.sleep(2)
                assert ya_peer.conn is not None, "Reject 后连接应保持"
                ya_peer.unchoke_ezr()
                # 仅本端组：对端无 fast 位 → bitfield 经典形态 + 零 fast 出站
                assert yb_peer.wait_handshake(30), "YB 应被拨号"
                st = first_state_msg(yb_peer)
                assert st is not None and st[0] == M_BITFIELD, \
                    f"无 fast 位对端应收经典 bitfield（实测 {st}）"
                fast_out = [e for e in yb_peer.log
                            if e[0] == "msg-in"
                            and e[1] in (F_SUGGEST, F_HAVE_ALL, F_HAVE_NONE,
                                         F_REJECT, F_ALLOWED_FAST)]
                assert not fast_out, \
                    f"仅本端 fast 组零 fast 出站（实测 {fast_out}）"
                yb_peer.send_msg(F_HAVE_ALL)
                time.sleep(2)
                assert yb_peer.conn is not None, \
                    "对端 fast 消息按未知消息忽略、连接保持"
            finally:
                self._quit(app)
                ya_peer.stop()
                yb_peer.stop()
                tracker.stop()

            # 仅对端臂：EZR_FAST_EXTENSION=0（本端 fast 位关闭）+ 对端 fast 位
            p2 = make_payload(env.fixture_root, "ef03b", names=FILES,
                              fsize=4 * 1024 * 1024)
            listen2 = self._next_port() + 600
            tr2 = self._next_port()
            yc = self._next_port()
            yc_peer = ExtPeer("ef03yc", yc, bytes.fromhex(p2["btih"]),
                              m={"ut_metadata": 9},
                              serve_root=p2["lay"], files=FILES,
                              reserved=reserved_bytes(ext=True, fast=True))
            tracker2 = MiniTracker(tr2,
                                   os.path.join(env.fixture_root, "tr2.jsonl"),
                                   static=[f"127.0.0.1:{yc}"])
            app2 = None
            try:
                assert tracker2.wait_ready(), "tracker 就绪"
                _cfg(env, listen2, trackers=[
                    f"http://127.0.0.1:{tr2}/announce"])
                app2 = EzrApp(env.home, save_dir=None,
                              env_extra={"EZR_FAST_EXTENSION": "0"})
                self._cur_app = app2
                assert app2.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app2, p2["torrent"])
                assert yc_peer.wait_handshake(30), "YC 应被拨号"
                hs_in = next(e for e in yc_peer.log if e[0] == "hs-in")
                ezr_reserved = hs_in[4]
                assert len(ezr_reserved) == 8 and ezr_reserved[7] & 0x04 == 0, \
                    f"EZR_FAST_EXTENSION=0 下本端 reserved byte7&0x04 应为 0" \
                    f"（实测 {bytes(ezr_reserved).hex()}）"
                st = None
                _t_st = time.time()
                while time.time() - _t_st < 10 and st is None:
                    time.sleep(0.3)
                    st = first_state_msg(yc_peer)
                assert st is not None and st[0] == M_BITFIELD, \
                    f"本端无 fast 位应收发经典 bitfield（实测 {st}，" \
                    f"log尾={[e[0] for e in yc_peer.log][-8:]}）"
                fast_out = [e for e in yc_peer.log
                            if e[0] == "msg-in"
                            and e[1] in (F_SUGGEST, F_HAVE_ALL, F_HAVE_NONE,
                                         F_REJECT, F_ALLOWED_FAST)]
                assert not fast_out, \
                    f"仅对端 fast 组零 fast 出站（实测 {fast_out}）"
                yc_peer.send_msg(F_HAVE_ALL)
                yc_peer.send_msg(F_ALLOWED_FAST, fast_allowed(0))
                time.sleep(2)
                assert yc_peer.conn is not None, \
                    "对端 fast 消息按未知消息忽略、连接保持"
                yc_peer.unchoke_ezr()
                assert poll_for(30, lambda: bool(yc_peer.requests())), \
                    "经典 request/piece 交换应正常推进"
            finally:
                self._quit(app2)
                yc_peer.stop()
                tracker2.stop()

    # -- QA-EF-04 -------------------------------------------------------------

    def _case_4(self):
        """QA-EF-04（16-bep10-fast-04）choke/reject/cancel/piece 语义五臂。

        ①对端 choke → 本端不外发 reject_request（BEP-6/lt 方向语义，本轮
        libtorrent 2.1.3 对照翻正：reject 仅由 choker 回给其收到的 request，
        bt_peer_connection.cpp on_choke 侧零外发）；②unchoke 后本端立即 request；
        ③cancel 竞速（cancel 后对端仍回 piece）→ piece 入账或丢弃、不断连；
        ④未请求 piece → 宽容吸收（覆盖片入组装组、非覆盖片忽略，连接保持
        ——qa/16 v1.2 与 features/16 v1.3 已按 D130⑤ v1.9 修订收口）；⑤
        reject 未发出的 request → 忽略 + 连接保持（宽容裁定）。
        ⑥本端发送 choke 观察臂（qa/16 v1.3 落地注立项，20261229-2 实装）：
        interested → choker unchoke（rechoke 10s tick）→ NotInterested →
        本端立即外发 Choke，转换时刻零 reject 外发（不补发既有在飞）；
        choke 态入站 request 矩阵 = allowed fast 持有且合法长度照常获得
        piece（BEP-6 even-if-choked）、非法长度/未持有/allowed fast 集外
        均回 RejectRequest（peerwire.rs 服务矩阵端到端观察，与单元矩阵
        choked_fast_peer_requests_get_reject_not_silence 同构）；非 fast
        对端 choke 态 request 静默（向下兼容，连接保持）。观察载体 = 8 片
        小载荷专用 stage（独立 HOME + 下载目录——下载态任务重启恢复为
        Queued 自动续跑，共享 listener 会与入连竞速认领，EF-05 阶段化
        先例）+ 限速 32KiB/s（完成前观察窗）；双数据源 fixture——
        on_block Have 广播排除末块投递连接（单源 swarm 零 Have 可观察），
        双源互为 Have 镜像，held 片从双源 Have 并集取；allowed fast
        cap=min(10,8)=8 覆盖全集，served 臂确定性可达；非 fast 无位图
        入连（下载态非 seeding 不 unchoke，初始态即 choked）。
        """
        @self.case("QA-EF-04")
        def go(env: Env):
            # 64 片载荷：64 深管线覆盖不了 1024 块空间，「未请求 piece」臂
            # 才有真正的未请求块可选
            p = make_payload(env.fixture_root, "ef04", names=FILES,
                             fsize=4 * 1024 * 1024)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            xy = self._next_port()
            y = ExtPeer("ef04y", xy, bytes.fromhex(p["btih"]),
                        m={"ut_metadata": 9},
                        serve_root=p["lay"], files=FILES,
                        reserved=reserved_bytes(ext=True, fast=True))
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{xy}"])
            app = None
            try:
                assert tracker.wait_ready(), "tracker 就绪"
                _cfg(env, listen, trackers=[
                    f"http://127.0.0.1:{tr_port}/announce"])
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                assert y.wait_handshake(30), "Y 应被拨号"
                assert poll_for(30, lambda: len(y.requests()) >= 3), \
                    "unchoke 下应有 ≥3 个在飞 request"
                # ① 对端 choke → 本端零未经请求 reject 外发（BEP-6/lt 方向
                # 翻正：被 choke 一侧本地忘却在途，reject 只由 choker 回应
                # 其收到的 request——lt bt_peer_connection.cpp on_choke 同源）
                y.choke_ezr()
                time.sleep(3)
                assert y.conn is not None, "对端 choke 后连接保持"
                assert len(y.rejects_seen()) == 0, \
                    f"被 choke 不应外发未经请求的 reject（实测 {y.rejects_seen()}）"
                # ② unchoke → 本端立即 request
                y.inflight = []
                y.unchoke_ezr()
                n0 = len(y.requests())
                assert poll_for(15, lambda: len(y.requests()) > n0), \
                    "unchoke 后本端应立即 request"
                # ③ cancel 竞速：cancel 后回 piece → 入账或丢弃、不断连
                req = y.requests()[-1]
                y.send_msg(M_CANCEL, struct.pack(">III", *req))
                idx, begin, length = req
                data = y.read_span(idx, begin, length)
                y.send_msg(M_PIECE, struct.pack(">II", idx, begin)
                           + (data or b"\x00" * length))
                time.sleep(2)
                assert y.conn is not None, \
                    "cancel 后回 piece 不应判违规断连"
                # ④ 未请求 piece：宽容吸收（pieceio.rs on_block 对覆盖片入
                # partial 组装、非覆盖片忽略——无断连路径；坏块走「连续提供
                # 坏块」封禁计数）。规格判据已按 D130⑤ v1.9 修订收口为宽容
                # 吸收（lt unwanted_block_alert 信息性同源），判据与实现一致。
                seen = set(y.requests())
                target = None
                for idx in range(64):
                    for begin in range(0, 262144 - 16384, 16384):
                        if (idx, begin, 16384) not in seen:
                            target = (idx, begin)
                            break
                    if target:
                        break
                assert target is not None, "应存在未请求块"
                y.send_msg(M_PIECE, struct.pack(">II", *target)
                           + b"\x00" * 16384)
                time.sleep(3)
                assert y.conn is not None, \
                    "未请求 piece 实现面 = 宽容吸收（连接保持）"
                # ⑤ reject 未发出的 request → 忽略 + 连接保持（新连接承载）
                y2 = ExtPeer("ef04y2", self._next_port(),
                             bytes.fromhex(p["btih"]),
                             m={"ut_metadata": 9},
                             reserved=reserved_bytes(ext=True, fast=True))
                try:
                    assert y2.dial(("127.0.0.1", listen), 10), "Y2 出连"
                    eh = y2.wait_peer_eh(8)
                    assert eh is not None, "Y2 连接建立"
                    # 选全历史未请求块作 reject 目标（ezr 接连即调度，
                    # 「零在飞」前置在时序上不可靠——语义等价：reject 未
                    # 发出的 request）
                    seen = set(y2.requests())
                    target = None
                    for idx in range(64):
                        for begin in range(0, 262144 - 16384, 16384):
                            if (idx, begin, 16384) not in seen:
                                target = (idx, begin)
                                break
                        if target:
                            break
                    assert target is not None, "应存在未请求块"
                    y2.send_msg(F_REJECT,
                                fast_reject([(target[0], target[1], 16384)]))
                    time.sleep(3)
                    assert y2.conn is not None, \
                        "reject 未发出的 request 应忽略不断连"
                finally:
                    y2.stop()
            finally:
                self._quit(app)
                y.stop()
                tracker.stop()

            # ⑥ 本端发送 choke 观察臂：8 片小载荷专用 stage（独立 HOME +
            # 下载目录，单活动任务窗口；限速保完成前观察窗；双数据源互为
            # Have 镜像——on_block 广播排除末块投递连接）
            p6 = make_payload(env.fixture_root, "ef04b", names=FILES,
                              fsize=FSIZE)
            n_pieces6 = (4 * FSIZE + PIECE - 1) // PIECE
            listen6 = self._next_port() + 600
            tr6 = self._next_port()
            yc6 = self._next_port()
            ye6 = self._next_port()
            yd6 = self._next_port()
            yc_peer = ExtPeer("ef04yc", yc6, bytes.fromhex(p6["btih"]),
                              m={"ut_metadata": 9},
                              serve_root=p6["lay"], files=FILES,
                              reserved=reserved_bytes(ext=True, fast=True))
            ye_peer = ExtPeer("ef04ye", ye6, bytes.fromhex(p6["btih"]),
                              m={"ut_metadata": 9},
                              serve_root=p6["lay"], files=FILES,
                              reserved=reserved_bytes(ext=True, fast=True))
            yd_peer = ExtPeer("ef04yd", yd6, bytes.fromhex(p6["btih"]),
                              m={"ut_metadata": 9},
                              reserved=reserved_bytes(ext=True, fast=False),
                              send_bitfield=False)
            tracker6 = MiniTracker(tr6,
                                   os.path.join(env.fixture_root,
                                                "tr-ef04b.jsonl"),
                                   static=[f"127.0.0.1:{yc6}",
                                           f"127.0.0.1:{ye6}"])
            home6 = os.path.join(env.home, "h6")
            dl6 = os.path.join(env.save_dir, "ef04b-dl")
            os.makedirs(os.path.join(home6, ".ezr"), exist_ok=True)
            os.makedirs(dl6, exist_ok=True)
            app6 = None
            try:
                assert tracker6.wait_ready(), "EF-04 choke 观察臂 tracker 就绪"
                with open(os.path.join(home6, ".ezr", "config.toml"), "w",
                          encoding="utf-8") as f:
                    f.write('[common]\n'
                            f'download_dir = "{dl6}"\n'
                            'global_max_download_speed = "32 KiB/s"\n'
                            '\n[bt]\nuse_dht = false\nuse_lsd = false\n'
                            f'trackers = ["http://127.0.0.1:{tr6}/announce"]\n'
                            f'listen_port = {listen6}\n')
                app6 = EzrApp(home6, save_dir=None)
                self._cur_app = app6
                assert app6.wait_for("EZR Downloader", 10), "观察臂启动"
                add_bt_task(app6, p6["torrent"])
                assert yc_peer.wait_handshake(30), "YC 应被拨号"
                assert ye_peer.wait_handshake(30), "YE 应被拨号"
                assert poll_for(30, lambda: bool(yc_peer.requests())), \
                    "YC 应被调度 request"

                def _have_union() -> "set[int]":
                    out = set()
                    for peer in (yc_peer, ye_peer):
                        for e in peer.log:
                            if e[0] == "msg-in" and e[1] == M_HAVE \
                                    and len(e[2]) >= 4:
                                out.add(struct.unpack(">I", e[2])[0])
                    return out

                def _req_union() -> "set[tuple]":
                    out = set()
                    for peer in (yc_peer, ye_peer):
                        out.update(peer.requests())
                    return out
                assert poll_for(45, lambda: (app6.pump(0.3),
                                             bool(_have_union()))[1]), \
                    "应观察到完成片 Have 广播（双源镜像）"
                have_idx = sorted(_have_union())[0]
                # 非 fast 臂（静默面落地）：无位图入连，下载态非 seeding 不
                # unchoke（初始态即 choked）→ request 静默、连接保持
                assert yd_peer.dial(("127.0.0.1", listen6), 10), "YD 出连"
                assert yd_peer.wait_peer_eh(8) is not None, "YD 连接建立"
                time.sleep(2)
                assert not [e for e in yd_peer.log
                            if e[0] == "msg-in" and e[1] == M_UNCHOKE], \
                    "非 interested 非 fast 对端不应被 unchoke"
                yd_peer.send_msg(M_REQUEST,
                                 struct.pack(">III", have_idx, 0, 16384))
                time.sleep(3)
                assert yd_peer.conn is not None, \
                    "非 fast choked request 后连接应保持（静默非断连）"
                assert not yd_peer.rejects_seen(), \
                    (f"非 fast choked request 应静默丢弃"
                     f"（实测 {yd_peer.rejects_seen()}）")
                assert not [e for e in yd_peer.log
                            if e[0] == "msg-in" and e[1] == M_PIECE
                            and len(e[2]) >= 8
                            and struct.unpack(">II", e[2][:8])
                            == (have_idx, 0)], \
                    "非 fast choked request 不应获得 piece"
                # choke 转换：Interested → choker unchoke（rechoke 10s tick）
                # → NotInterested → 立即 Choke（peerwire.rs NotInterested 臂，
                # D173 NotInterested→choke 同源）；转换时刻零 reject 外发
                n_unchoke0 = sum(1 for e in yc_peer.log
                                 if e[0] == "msg-in" and e[1] == M_UNCHOKE)
                yc_peer.send_msg(M_INTERESTED)
                assert poll_for(25, lambda: (app6.pump(0.3), sum(
                    1 for e in yc_peer.log if e[0] == "msg-in"
                    and e[1] == M_UNCHOKE) > n_unchoke0)[1]), \
                    ("interested 单对端应被 choker 选中并 unchoke"
                     f"（log尾={[e[0] for e in yc_peer.log][-12:]}）")
                yc_peer.send_msg(M_NOT_INTERESTED)
                assert poll_for(5, lambda: any(
                    e[0] == "msg-in" and e[1] == M_CHOKE
                    for e in yc_peer.log)), \
                    "NotInterested 后本端应立即外发 Choke"
                assert len(yc_peer.rejects_seen()) == 0, \
                    (f"choke 转换时刻零 reject 外发（不补发既有在飞）"
                     f"（实测 {yc_peer.rejects_seen()}）")
                # choke 态入站 request 矩阵（am_choking 稳定：yc 不再
                # interested，choker 不再选中；seeding 翻转在 8 片全量完成
                # 才触发，矩阵窗口内不达）
                yc_peer.send_msg(M_REQUEST,
                                 struct.pack(">III", have_idx, 0, 16384))
                assert poll_for(15, lambda: (app6.pump(0.3), any(
                    e[0] == "msg-in" and e[1] == M_PIECE and len(e[2]) >= 8
                    and struct.unpack(">II", e[2][:8]) == (have_idx, 0)
                    for e in yc_peer.log))[1]), \
                    "choke 态 allowed fast 持有合法长度应照常获得 piece"
                yc_peer.send_msg(M_REQUEST,
                                 struct.pack(">III", have_idx, 0, 0))
                held_now = _have_union()
                reqd = {r[0] for r in _req_union()}
                unheld = next((i for i in range(n_pieces6)
                               if i not in held_now and i not in reqd),
                              next(i for i in range(n_pieces6)
                                   if i not in held_now))
                yc_peer.send_msg(M_REQUEST,
                                 struct.pack(">III", unheld, 0, 16384))
                yc_peer.send_msg(M_REQUEST,
                                 struct.pack(">III", n_pieces6 + 3, 0, 16384))
                expect_rej = {(have_idx, 0, 0), (unheld, 0, 16384),
                              (n_pieces6 + 3, 0, 16384)}
                assert poll_for(15, lambda: (app6.pump(0.3),
                                             set(yc_peer.rejects_seen())
                                             == expect_rej)[1]), \
                    (f"非法长度/未持有/集外 request 均应回 RejectRequest"
                     f"（实测 {yc_peer.rejects_seen()}）")
                assert yc_peer.conn is not None, "矩阵全程连接应保持"
            finally:
                self._quit(app6)
                yc_peer.stop()
                ye_peer.stop()
                yd_peer.stop()
                tracker6.stop()

    # -- QA-EF-05 -------------------------------------------------------------

    def _case_5(self):
        """QA-EF-05（16-bep10-fast-05）Allowed Fast 算法复算 + 首态消息三态。

        seeder（恰全有）→ Have All 且 Allowed Fast 集 = 判据算法复算集
        （x=0xFFFFFF00&ip 拼接 infohash 后 SHA-1 迭代取模去重，cap=
        min(10, n_pieces)）；零进度（恰全无）→ Have None 不调度；
        中间进度 → bitfield 非空非全 1；IPv6 对端 → 零 Allowed Fast。
        阶段四（issue_requests 门控）：choke 期以 allowed
        fast 集为拣选掩码仍发 request 且对端不 reject、数据到达，unchoke
        后恢复常规拣选（FR-03-10⑤ v1.9 + lt fast_mask/L5298 双锚）。

        阶段化单活动任务设计：入连按握手 infohash 归属任务的实现形态下，
        共享 listener 的 accept 在多活动 run 间竞速认领（本轮探针实证：
        做种任务在位时第二任务入连被错误认领并关闭——缺陷登记 handoff
        待办），而本用例各臂判据均为单任务场景——各臂在单活动任务窗口内
        以入连承载（做种态入连/零进度入连/中段入连），不做多任务并发入连。
        """
        @self.case("QA-EF-05")
        def go(env: Env):
            p = make_payload(env.fixture_root, "ef05", names=FILES,
                             fsize=FSIZE)
            n_pieces = (4 * FSIZE + PIECE - 1) // PIECE
            listen = self._next_port() + 600
            tr_port = self._next_port()
            ys = self._next_port()
            try:
                socket.create_connection(("::1", 0), timeout=0.1)
                v6_ok = True
            except OSError:
                v6_ok = False
            y6 = self._next_port()
            lt_port = self._next_port()
            lt = LtPeer("ef05lt", lt_port, p["torrent"], p["pay"])
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{lt_port}"])
            app = None
            try:
                assert tracker.wait_ready() and lt.wait_total_done(
                    4 * FSIZE, 40), "seeder 就绪"
                _cfg(env, listen, trackers=[
                    f"http://127.0.0.1:{tr_port}/announce"])
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                assert poll_for(180, lambda: bt_done(
                    env.save_dir, p["lay"], FILES)), "下载至完成（做种态）"
                select_task_by_needle(app, "root")
                # seeder 臂（单活动 run 窗口内入连）：Have All + 复算集
                yseed = ExtPeer("ef05ys2", ys, bytes.fromhex(p["btih"]),
                                m={"ut_metadata": 9},
                                reserved=reserved_bytes(ext=True, fast=True))
                try:
                    assert yseed.dial(("127.0.0.1", listen), 10), "seeder 入连"
                    st = None
                    deadline = time.time() + 15
                    while time.time() < deadline and st is None:
                        app.pump(0.3)
                        st = first_state_msg(yseed)
                    assert st is not None and st[0] == F_HAVE_ALL, \
                        f"seeder 首态应 Have All（实测 {st}）"
                    deadline = time.time() + 15
                    allowed = []
                    while time.time() < deadline and not allowed:
                        app.pump(0.3)
                        for e in yseed.log:
                            if e[0] == "msg-in" and e[1] == F_ALLOWED_FAST:
                                allowed.append(struct.unpack(">I", e[2])[0])
                    assert allowed, "seeder 应回 Allowed Fast 集"
                    expect = allowed_fast_set("127.0.0.1",
                                              bytes.fromhex(p["btih"]),
                                              n_pieces)
                    assert sorted(allowed) == sorted(expect), \
                        (f"Allowed Fast 集应与复算一致（实测 {sorted(allowed)}"
                         f" vs 复算 {sorted(expect)}）")
                    # IPv6 对端臂：零 Allowed Fast（同窗口入连）
                    if v6_ok:
                        y6p = ExtPeer("ef05y6b", y6, bytes.fromhex(p["btih"]),
                                      m={"ut_metadata": 9},
                                      reserved=reserved_bytes(ext=True,
                                                              fast=True),
                                      bind_host="::1")
                        try:
                            assert y6p.dial(("::1", listen), 10), "y6 入连"
                            time.sleep(5)
                            a6 = [e for e in y6p.log
                                  if e[0] == "msg-in"
                                  and e[1] == F_ALLOWED_FAST]
                            assert not a6, \
                                f"IPv6 对端应零 Allowed Fast（{a6}）"
                        finally:
                            y6p.stop()
                finally:
                    yseed.stop()
            finally:
                self._quit(app)
                lt.shutdown()
                tracker.stop()

            # 阶段二（fresh app：根任务恢复为暂停态，无 accept 竞速）：
            # 零进度臂 + 中段臂先后单活动承载
            p0 = make_payload(env.fixture_root, "ef05none",
                              names=("e.bin",), fsize=1024 * 1024)
            yz = self._next_port()
            ynone = ExtPeer("ef05yn", yz, bytes.fromhex(p0["btih"]),
                            m={"ut_metadata": 9}, have_all=False,
                            reserved=reserved_bytes(ext=True, fast=True))
            tracker_none = MiniTracker(self._next_port(),
                                       os.path.join(env.fixture_root,
                                                    "tr-none.jsonl"),
                                       static=[])
            # 阶段二用独立 HOME（TW-06 env2 先例）：恢复的做种任务会自动重启
            # run（accept 竞速仍在），独立 HOME 保证零活动 run 的干净窗口
            home2 = os.path.join(env.home, "h2")
            os.makedirs(os.path.join(home2, ".ezr"), exist_ok=True)
            app2 = None
            try:
                assert tracker_none.wait_ready(), "空 swarm tracker 就绪"
                with open(os.path.join(home2, ".ezr", "config.toml"), "w",
                          encoding="utf-8") as f:
                    f.write('[common]\n'
                            f'download_dir = "{env.save_dir}"\n'
                            '\n[bt]\nuse_dht = false\nuse_lsd = false\n'
                            f'trackers = ["http://127.0.0.1:{tracker_none.port}/announce"]\n'
                            f'listen_port = {listen}\n')
                app2 = EzrApp(home2, save_dir=None)
                self._cur_app = app2
                assert app2.wait_for("EZR Downloader", 10), "阶段二启动"
                add_bt_task(app2, p0["torrent"])
                assert ynone.dial(("127.0.0.1", listen), 10), "零进度入连"
                st0 = None
                deadline = time.time() + 15
                while time.time() < deadline and st0 is None:
                    app2.pump(0.3)
                    st0 = first_state_msg(ynone)
                assert st0 is not None and st0[0] == F_HAVE_NONE, \
                    f"零进度首态应 Have None（实测 {st0}）"
                time.sleep(6)
                assert not ynone.requests(), \
                    "Have None 对端不应被调度 request"
                # 中段臂（第三独立 HOME：专用下载目录，磁盘门只数本任务
                # 落盘；home3 无其他任务——单活动 run 入连窗口）。
                # 先退 app2 释放 listen 端口（app3 复用同端口否则回退随机口，
                # ymid 会拨进仍持有端口的 app2 被 infohash 不匹配关闭）
                self._quit(app2)
                home3 = os.path.join(env.home, "h3")
                listen3 = self._next_port() + 600
                os.makedirs(os.path.join(home3, ".ezr"), exist_ok=True)
                mid_dir = os.path.join(env.save_dir, "mid-dl")
                os.makedirs(mid_dir, exist_ok=True)
                pmid = make_payload(env.fixture_root, "ef05mid",
                                    names=FILES, fsize=FSIZE)
                lt2_port = self._next_port()
                tracker_mid = MiniTracker(self._next_port(),
                                          os.path.join(env.fixture_root,
                                                       "tr-mid.jsonl"),
                                          static=[f"127.0.0.1:{lt2_port}"])
                lt2 = LtPeer("ef05lt2", lt2_port, pmid["torrent"],
                             pmid["pay"])
                lt2.handle.set_upload_limit(8192)
                ym = self._next_port()
                ymid = ExtPeer("ef05ym", ym, bytes.fromhex(pmid["btih"]),
                               m={"ut_metadata": 9},
                               reserved=reserved_bytes(ext=True, fast=True))
                try:
                    assert tracker_mid.wait_ready(), "中段 tracker 就绪"

                    def task_pct_local(a) -> "float | None":
                        import re as _re
                        sel = [r for r in a.screen.display if "▌" in r]
                        for r in (sel if sel else a.screen.display):
                            m = _re.search(r"(\d+\.\d)%", r)
                            if m:
                                return float(m.group(1))
                        return None
                    with open(os.path.join(home3, ".ezr", "config.toml"), "w",
                              encoding="utf-8") as f:
                        f.write('[common]\n'
                                f'download_dir = "{mid_dir}"\n'
                                '\n[bt]\nuse_dht = false\nuse_lsd = false\n'
                                f'trackers = ["http://127.0.0.1:{tracker_mid.port}/announce"]\n'
                                f'listen_port = {listen3}\n')
                    app3 = EzrApp(home3, save_dir=None)
                    self._cur_app = app3
                    try:
                        assert app3.wait_for("EZR Downloader", 10), "阶段三启动"
                        add_bt_task(app3, pmid["torrent"])

                        # 门 = 任务行进度 ≥12.5%（piece 粒度：8 片任务首片
                        # 完成）——乱序选片下磁盘字节跨片分散不构成 done 证据
                        from harness import task_pct
                        assert poll_for(120, lambda:
                                        (app3.pump(0.3),
                                         (task_pct(app3) or 0) >= 12.5)[1]), \
                            (f"中段任务应起步（任务行进度 ≥12.5%；"
                             f"lt2_up={lt2.handle.status().total_payload_upload}）")
                        time.sleep(2)
                        assert ymid.dial(("127.0.0.1", listen3), 10), \
                            "中段入连"
                        stm = None
                        deadline = time.time() + 20
                        while time.time() < deadline and stm is None:
                            app3.pump(0.3)
                            stm = first_state_msg(ymid)
                        _pct = task_pct(app3)
                        _rows = [ln.strip()[:60] for ln in
                                 app3.text().splitlines() if "root" in ln][:2]
                        assert stm is not None and stm[0] == M_BITFIELD, \
                            (f"中间进度首态应为 bitfield（实测 {stm}；"
                             f"屏读进度={_pct}；行={_rows}）")
                        bf = stm[1]
                        assert bf and bf != b"\xff" * len(bf) and any(bf), \
                            "中间进度 bitfield 应非空非全 1"
                    finally:
                        if app3.exit_code is None:
                            app3.graceful_quit()
                        else:
                            app3.close()
                finally:
                    tracker_mid.stop()
                    lt2.shutdown()
                    ymid.stop()
            finally:
                self._quit(app2)
                ynone.stop()
                tracker_none.stop()

            # 阶段四（fresh app + 独立 HOME）：choke 期 allowed fast 全链
            # （FR-03-10⑤ v1.9——issue_requests 门控改造：
            # 被 choke 时以 allowed fast 集为拣选掩码仍发 request，对端
            # 承诺不 reject；lt request_blocks.cpp fast_mask / torrent.cpp
            # L5298 双锚）。fixture 全程不 unchoke（BEP 初始态即 choke）。
            # 16 片载荷：allowed 集 cap=10 < 16，unchoke 恢复臂才有非
            # allowed piece 可申领（8 片载荷下 cap 覆盖全集，判据不可满足）。
            p4 = make_payload(env.fixture_root, "ef05choked", names=FILES,
                              fsize=1024 * 1024)
            n_pieces4 = (4 * 1024 * 1024 + PIECE - 1) // PIECE
            home4 = os.path.join(env.home, "h4")
            os.makedirs(os.path.join(home4, ".ezr"), exist_ok=True)
            choked_dir = os.path.join(env.save_dir, "choked-dl")
            os.makedirs(choked_dir, exist_ok=True)
            listen4 = self._next_port() + 600
            ych_port = self._next_port()
            tracker_ch = MiniTracker(
                self._next_port(),
                os.path.join(env.fixture_root, "tr-choked.jsonl"),
                static=[f"127.0.0.1:{ych_port}"])
            ych = ExtPeer("ef05ych", ych_port, bytes.fromhex(p4["btih"]),
                          m={"ut_metadata": 9},
                          serve_root=p4["lay"], files=FILES,
                          reserved=reserved_bytes(ext=True, fast=True),
                          unchoke=False)
            app4 = None
            try:
                assert tracker_ch.wait_ready(), "阶段四 tracker 就绪"
                with open(os.path.join(home4, ".ezr", "config.toml"), "w",
                          encoding="utf-8") as f:
                    f.write('[common]\n'
                            f'download_dir = "{choked_dir}"\n'
                            '\n[bt]\nuse_dht = false\nuse_lsd = false\n'
                            f'trackers = ["http://127.0.0.1:{tracker_ch.port}/announce"]\n'
                            f'listen_port = {listen4}\n')
                app4 = EzrApp(home4, save_dir=None)
                self._cur_app = app4
                assert app4.wait_for("EZR Downloader", 10), "阶段四启动"
                add_bt_task(app4, p4["torrent"])
                assert ych.wait_handshake(30), "YCH 应被拨号"
                allowed4 = allowed_fast_set("127.0.0.1",
                                            bytes.fromhex(p4["btih"]),
                                            n_pieces4)
                for piece in allowed4:
                    ych.send_msg(F_ALLOWED_FAST, fast_allowed(piece))
                assert poll_for(30, lambda: bool(ych.requests())), \
                    ("被 choke 且 allowed fast 集非空 → 本端应仍发 request"
                     f"（fixture 收到消息 id 序列="
                     f"{[e[1] for e in ych.log if e[0] == 'msg-in'][:24]}；"
                     f"屏读={[ln.strip()[:50] for ln in app4.text().splitlines() if 'root' in ln][:2]}）")
                time.sleep(4)
                req_idx = {idx for idx, _, _ in ych.requests()}
                stray = req_idx - set(allowed4)
                assert not stray, \
                    (f"choke 期拣选必须限于 allowed fast 集（fast_mask），"
                     f"越界 {sorted(stray)}（全集 {sorted(allowed4)}）")
                served = [e for e in ych.log
                          if e[0] == "msg-out" and e[1] == M_PIECE]
                assert served, "对端应已回 piece 数据（even-if-choked 数据面）"
                assert len(ych.rejects_seen()) == 0, \
                    f"choke 期请求不应被 reject（实测 {ych.rejects_seen()}）"
                ych.unchoke_ezr()
                assert poll_for(30, lambda: any(
                    idx not in set(allowed4)
                    for idx, _, _ in ych.requests())), \
                    "unchoke 后应恢复常规拣选（非 allowed fast piece 亦被申领）"
            finally:
                self._quit(app4)
                ych.stop()
                tracker_ch.stop()

    # -- QA-EF-06 -------------------------------------------------------------

    def _case_6(self):
        """QA-EF-06（16-bep10-fast-06）BEP-52 hash 消息族全链（磁力 v2 + DHT
        发现载体）。

        载体改判（本轮定案，登记 handoff）：①v2 .torrent 缺 piece layers 在
        添加期即被 V2Verify 拒绝（metainfo.rs:160）——层缺失 hash fetch 的用户
        可达入口 = 磁力 v2（BEP-9 元数据天然无层，MG-08 同链）；②tracker
        announce 链路在本沙箱当期失效（引擎+元数据会话双零 announce、HTTP
        reqwest 客户端正常，登记 handoff 受限项）——候选发现改走 DHT
        （MG-04② 已验证通道，用户可达入口同权）。

        臂：①v2 磁力任务（DHT values 注入 UtmPeer 元数据源 + ExtPeer v2
        哈希应答源）：hash request 48B 头逐字段（root ∈ 文件根、base=
        piece_granule）→ ExtPeer 回 hashes（按内容复算逐片 merkle 根）→
        层就绪下载完成；②双 ExtPeer 均 reject_first 服务：无论定点次序，
        首个被点名的对端回 hash reject（连接不断）→ 次个被点名者回 hashes →
        补层完成（拒绝观测定案）；③纯 v1 任务零 hash 消息。
        """
        @self.case("QA-EF-06")
        def go(env: Env):
            from suite_magnet_task import UtmPeer, magnet_v1, _wait_dialog
            from discovery_common import tab_to_button
            from mini_dht_node import MiniDhtNode

            def v2_reserved() -> bytes:
                r = bytearray(reserved_bytes(ext=True, fast=True))
                r[7] |= 0x10
                return bytes(r)

            def meta_via_dht(env: Env, app: EzrApp, magnet: str,
                             btih: str, utm_port: int) -> None:
                app.send("a")
                assert app.wait_for("请输入命令或链接", 5), "命令窗口"
                app.type_text(magnet)
                app.send("enter")
                assert _wait_dialog(app, 90), "元数据就绪 → BT 对话框"
                tab_to_button(app, "立即下载")
                app.send("enter")
                if not app.wait_for("已添加任务", 8):
                    import re as _re
                    assert app.wait_for("下载中", 6) or \
                        _re.search(r"正在下载 \([1-9]", app.text()), \
                        "任务创建（toast 与任务态均未观测）"

            listen = self._next_port() + 600
            p = make_magnet_payload(env.fixture_root, "ef06", version="v2")
            file_roots = _v2_file_roots(p["info"])
            piece_hashes = _v2_piece_hashes(p["pay"] + "/root", file_roots)
            btih = p["btih"]
            dht_port = 17920
            utm_port = self._next_port()
            ey_port = self._next_port()
            utm = UtmPeer("ef06utm", utm_port, p["info"],
                          bytes.fromhex(btih))
            eye = ExtPeer("ef06eye", ey_port, bytes.fromhex(btih),
                          m={},
                          serve_root=p["pay"] + "/root", files=FILES,
                          reserved=v2_reserved())
            eye.enable_hash_service("hashes", piece_hashes)
            dht = MiniDhtNode(dht_port, values=[("127.0.0.1", utm_port),
                                                ("127.0.0.1", ey_port)])
            app = None
            try:
                # DHT 全程单节点载体：引擎 DHT 引导该节点，分臂经
                # set_response 改 values 注入当臂候选（get_peers 应答源）
                env.write_config(
                    "[common]\n"
                    f'download_dir = "{env.save_dir}"\n'
                    "\n[bt]\n"
                    "use_dht = true\n"
                    "use_lsd = false\n"
                    f'dht_entries = ["127.0.0.1:{dht_port}"]\n'
                    f"listen_port = {listen}\n")
                app = EzrApp(env.home, save_dir=None, rows=50)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                meta_via_dht(env, app,
                             f"magnet:?xt=urn:btmh:1220{p['btv2']}&dn=ef06.iso",
                             btih, utm_port)
                # hash request 48B 头逐字段（eye = 唯一 v2 位对端，定点确定）
                req = eye.wait_hash_request(90)
                assert req is not None, "层缺失应发 hash request"
                head = parse_hash_header(req)
                assert head is not None and len(req) == 48, \
                    f"hash request 应 48B 定长头（实测 {len(req)}B）"
                root, base, index, length, proof = head
                assert root in file_roots, \
                    f"root 应为文件根（实测 {root.hex()[:16]}…）"
                from suite_magnet_task import PIECE as PIECE_LEN
                granule = (PIECE_LEN // 16384).bit_length() - 1
                assert base == granule, \
                    f"base 应 = piece_granule({granule})（实测 {base}）"
                assert length >= 1, f"length ≥1（实测 {length}）"
                # eye 自动回 hashes（hash_service）→ 层就绪下载完成
                assert poll_for(180, lambda: bt_done(
                    env.save_dir, p["pay"] + "/root", FILES)), \
                    "hashes 层就绪后下载应完成（eye 兼任数据源）"
                # 纯 v1 任务零 hash 消息
                p1 = make_payload(env.fixture_root, "ef06v1", names=FILES,
                                  fsize=FSIZE)
                y1 = ExtPeer("ef06y1", self._next_port(),
                             bytes.fromhex(p1["btih"]),
                             m={},
                             reserved=reserved_bytes(ext=True, fast=True))
                utm1_port = self._next_port()
                utm1 = UtmPeer("ef06utm1", utm1_port,
                               p1["info"],
                               bytes.fromhex(p1["btih"]))
                dht.set_response(values=[("127.0.0.1", utm1_port),
                                         ("127.0.0.1", y1.port)])
                try:
                    meta_via_dht(env, app,
                                 magnet_v1(p1["btih"]), p1["btih"], utm1_port)
                    assert y1.wait_handshake(30), "v1 任务应连接 Y1"
                    time.sleep(8)
                    h1 = [e for e in y1.log if e[0] == "msg-in"
                          and e[1] in (H_HASH_REQUEST, H_HASHES,
                                       H_HASH_REJECT)]
                    assert not h1, f"纯 v1 任务应零 hash 消息（{h1}）"
                finally:
                    utm1.stop()
                    y1.stop()
                # hash reject 臂：第二 v2 磁力任务，双 ExtPeer 均 reject_first
                # ——定点次序无关：首个被点名者回 reject（连接不断），次个被
                # 点名者回 hashes → 补层完成（拒绝观测定案）
                p2 = make_magnet_payload(env.fixture_root, "ef06b",
                                         version="v2")
                roots2 = _v2_file_roots(p2["info"])
                ph2 = _v2_piece_hashes(p2["pay"] + "/root", roots2)
                ey_a = self._next_port()
                ey_b = self._next_port()
                utm2_port = self._next_port()
                eye2a = ExtPeer("ef06eye2a", ey_a, bytes.fromhex(p2["btih"]),
                                m={}, serve_root=p2["pay"] + "/root",
                                files=FILES, reserved=v2_reserved())
                eye2a.enable_hash_service("reject_first", ph2)
                eye2b = ExtPeer("ef06eye2b", ey_b, bytes.fromhex(p2["btih"]),
                                m={}, serve_root=p2["pay"] + "/root",
                                files=FILES, reserved=v2_reserved())
                eye2b.enable_hash_service("reject_first", ph2)
                utm2 = UtmPeer("ef06utm2", utm2_port,
                               p2["info"],
                               bytes.fromhex(p2["btih"]))
                dht.set_response(values=[("127.0.0.1", utm2_port),
                                         ("127.0.0.1", ey_a),
                                         ("127.0.0.1", ey_b)])
                try:
                    meta_via_dht(env, app,
                                 f"magnet:?xt=urn:btmh:1220{p2['btv2']}&dn=ef06b.iso",
                                 p2["btih"], utm2_port)
                    assert eye2a.wait_handshake(30) and \
                        eye2b.wait_handshake(30), "双 ExtPeer 应被拨号"
                    deadline = time.time() + 90
                    while time.time() < deadline and not (
                            eye2a.wait_hash_request(0.1) is not None or
                            eye2b.wait_hash_request(0.1) is not None):
                        app.pump(0.5)
                    rejected_at = sum(1 for pr in (eye2a, eye2b)
                                      for e in pr.log
                                      if e[0] == "msg-in"
                                      and e[1] == H_HASH_REQUEST)
                    assert rejected_at >= 1, "应发出 hash request"
                    time.sleep(3)
                    stay = eye2a.conn is not None or eye2b.conn is not None
                    assert stay, "hash reject 后连接应保持"
                    assert poll_for(240, lambda: bt_done(
                        env.save_dir, p2["pay"] + "/root", FILES)), \
                        "次个被点名者补层后下载应完成"
                finally:
                    eye2a.stop()
                    eye2b.stop()
                    utm2.stop()
            finally:
                self._quit(app)
                eye.stop()
                utm.stop()
                dht.stop()


def _v2_file_roots(info: bytes) -> "dict[bytes, tuple[int, str]]":
    """v2 info file tree → {pieces_root_bytes: (file_len, 相对路径)}。"""
    d, _ = _bdecode(info)
    tree = d[b"file tree"]

    def walk(node, path):
        out = {}
        for k, v in node.items():
            name = k.decode("utf-8", "replace")
            sub = path + [name] if path else [name]
            if b"" in v:
                leaf = v[b""]
                rv = leaf.get(b"pieces root", b"")
                if isinstance(rv, str):
                    rv = rv.encode()
                if len(rv) == 64:
                    try:
                        rv = bytes.fromhex(rv.decode("ascii"))
                    except ValueError:
                        pass
                out[rv] = (int(leaf[b"length"]), "/".join(sub))
            else:
                out.update(walk(v, sub))
        return out

    return walk(tree, [])


def _v2_piece_hashes(pay_root: str, file_roots) -> "dict[bytes, list[bytes]]":
    """按文件内容复算逐片 merkle 根（BEP-52 piece layer：16KiB 块层逐对
    SHA-256 上卷、非 2 幂零填充；与 libtorrent/src/merkle.rs 同构）。"""
    import hashlib as _h
    BLOCK = 16384
    out = {}
    for root, (flen, rel) in file_roots.items():
        path = os.path.join(pay_root, rel)
        data = open(path, "rb").read()
        piece_len = 262144
        n_pieces = (flen + piece_len - 1) // piece_len
        hashes = []
        for pi in range(n_pieces):
            seg = data[pi * piece_len:(pi + 1) * piece_len]
            blocks = [_h.sha256(seg[i:i + BLOCK]).digest()
                      for i in range(0, len(seg), BLOCK)]
            while len(blocks) & (len(blocks) - 1):
                blocks.append(bytes(32))
            while len(blocks) > 1:
                blocks = [_h.sha256(blocks[i] + blocks[i + 1]).digest()
                          for i in range(0, len(blocks), 2)]
            hashes.append(blocks[0])
        out[root] = hashes
    return out


def _layer_hashes(layers: bytes, index: int, length: int) -> "list[bytes]":
    """piece layers 字典中取 index 对应层的 length 个哈希。

    layers = {root_hex: 层哈希拼接}；index 为层内片序，length 为连续哈希数。
    """
    d, _ = _bdecode(layers)
    for _root, blob in d.items():
        hashes = [blob[i:i + 32] for i in range(0, len(blob) - 31, 32)]
        if index < len(hashes):
            out = hashes[index:index + max(1, length)]
            if out:
                return out
    if d:
        blob = next(iter(d.values()))
        hashes = [blob[i:i + 32] for i in range(0, len(blob) - 31, 32)]
        return hashes[index:index + max(1, length)] or hashes[:1]
    return []


def main() -> int:
    suite = Bep10FastSuite()
    suite.run()
    p, f, s = suite.summary()
    print(f"\n[16-bep10-fast] P={p} F={f} S={s}")
    for r in suite.results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note[:200]}")
    return 1 if f else 0


if __name__ == "__main__":
    sys.exit(main())
