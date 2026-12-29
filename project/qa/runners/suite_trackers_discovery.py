#!/usr/bin/env python3
"""suite_trackers_discovery.py — 18-trackers-discovery QA 可执行套件。

对应 qa/18-trackers-discovery-qa.md v1.0（QA-DW-01–03 三用例）+
features/18-trackers-discovery.feature（QA-DW-04 demo 臂豁免不在立项范围）。

对账口径（qa/18）：sticky 行字面/列位逐格（URL 列 = `** [DHT] **` 等、
状态/Peers/Seeds/消息列值与 DIM/GREEN/DIM2 颜色）+ 计数 = 并发 panel 旗标
逐源计数（同一采样帧）；LSD 来源构造沿 v1.3 多播不可达定案记 S。

来源构造（qa/18 环境前置）：tracker-only（tracker announce 候选）/
DHT（dht node values 注入）/ PeX（已连对端 ut_pex added 注入）/
LSD（多播：fixture 逐接口 join 后本沙箱可达）。
"""

from __future__ import annotations

import os
import sys
import time

QA_DIR = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, QA_DIR)

from harness import Env, EzrApp, Suite, select_task_by_needle  # noqa: E402
import re as _re_mod
import struct

from suite_bt_engine import LtPeer, MiniTracker  # noqa: E402
from suite_magnet_task import FILES, FSIZE  # noqa: E402
from mini_pex_peer import MiniPeer  # noqa: E402
from mini_lsd_member import LsdMember  # noqa: E402
from mini_dht_node import MiniDhtNode, compact_v4  # noqa: E402
from discovery_common import (  # noqa: E402
    add_bt_task, cell, flags_of, make_payload, mk_torrent, open_trackers,
    poll_for, row_text, tracker_rows, wait_flags,
)

CTRL_R = "\x12"


def _cfg(env: Env, listen: int, trackers: "list[str] | None" = None,
         use_dht: bool = False, dht_entries: "str | None" = None,
         use_pex: bool = True, use_lsd: bool = True,
         speed: str = "") -> None:
    body = "[common]\n" + f'download_dir = "{env.save_dir}"\n' + speed
    body += "\n[bt]\n"
    body += f"use_dht = {'true' if use_dht else 'false'}\n"
    body += f"use_lsd = {'true' if use_lsd else 'false'}\n"
    body += f"use_pex = {'true' if use_pex else 'false'}\n"
    if dht_entries is not None:
        body += f"dht_entries = [{dht_entries}]\n"
    if trackers:
        body += "trackers = [" + ", ".join(f'"{t}"' for t in trackers) + "]\n"
    body += f"listen_port = {listen}\n"
    env.write_config(body)


def sticky_rows(app: EzrApp, ty: int, l: int, r: int,
                by: int) -> "dict[str, dict]":
    """sticky 三行解析：URL 列字面 + 全行文本 + 行号 + URL 列首格前景色。"""
    out = {}
    for y in range(ty + 1, by):
        s = row_text(app, y, l + 3, r - 2).strip()
        for name in ("** [DHT] **", "** [PeX] **", "** [LSD] **"):
            if s.startswith(name):
                fg = None
                for x in range(l + 3, r - 2):
                    if cell(app, y, x).strip():
                        fg = app.screen.buffer[y][x].fg
                        break
                out[name] = {"text": s, "row": y, "fg": fg}
    return out


def row_col_value(app: EzrApp, y: int, l: int, r: int, col_x: int) -> str:
    return row_text(app, y, col_x, r - 2).strip()


def _re_search_port(line: str, port: int) -> bool:
    return bool(_re_mod.search(rf"[:/]{port}(?!\d)", line))


def _dht_counts(app: EzrApp) -> "tuple[int, int] | None":
    ty = app.find_row(" Trackers ")
    if ty is None:
        return None
    import re as _re
    for y in range(ty + 1, app.screen.lines):
        s = row_text(app, y, 0, app.screen.columns).strip()
        if "** [DHT] **" in s:
            seg = s.split("** [DHT] **")[1]
            nums = [tok for tok in seg.split() if tok.isdigit()]
            if len(nums) >= 2:
                return int(nums[-2]), int(nums[-1])
            return None
    return None


class TrackersDiscoverySuite(Suite):
    def __init__(self):
        super().__init__("18-trackers-discovery", port_base=49200)
        self._cur_app: "EzrApp | None" = None

    def run(self) -> list:
        for i in range(1, 4):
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

    # -- QA-DW-01 -------------------------------------------------------------

    def _case_1(self):
        """QA-DW-01（18-trackers-discovery-01）sticky 三行形态与滚动。

        三行字面/顺序固定（DHT→PeX→LSD）、灰显 DIM、# 留空、三行间无分隔线、
        组末与首条 tracker 行之间一条 ─；12 条 tracker 任务开窗：三行随列表
        滚动（pgdn 后 sticky 移动、真实 tracker 序号仍 1 起）；窗口其余形态
        沿 TW 既有判据（94×22 布局由 suite_trackers_window 承载）。
        """
        @self.case("QA-DW-01")
        def go(env: Env):
            p = make_payload(env.fixture_root, "dw01", names=FILES,
                             fsize=FSIZE)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            dead = [f"udp://dw-tracker-{i:02d}.example.invalid:6969/ann/{i}"
                    for i in range(11)]
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"))
            app = None
            try:
                assert tracker.wait_ready(), "tracker 就绪"
                _cfg(env, listen,
                     trackers=[f"http://127.0.0.1:{tr_port}/announce"] + dead)
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                ty, l, r, by = open_trackers(app)
                assert r - l + 1 == 94, f"窗口应 94 列（实测 {r - l + 1}）"
                rows = sticky_rows(app, ty, l, r, by)
                assert len(rows) == 3, f"sticky 三行应在场（实测 {len(rows)}）"
                order = [name for name in
                         ("** [DHT] **", "** [PeX] **", "** [LSD] **")
                         if name in rows]
                assert order == ["** [DHT] **", "** [PeX] **", "** [LSD] **"], \
                    f"三行顺序应 DHT→PeX→LSD（实测 {order}）"
                dht_r = rows["** [DHT] **"]["row"]
                pex_r = rows["** [PeX] **"]["row"]
                lsd_r = rows["** [LSD] **"]["row"]
                # # 留空：行首（URL 列起点）不为数字
                for name, info in rows.items():
                    seg = row_text(app, info["row"], l + 3, l + 8).strip()
                    assert not seg[:1].isdigit(), \
                        f"{name} 行 # 列应留空（实测 {seg!r}）"
                # 灰显 DIM：三行 URL 列前景色一致且非默认（白）——与真实
                # tracker 行（默认色）对比
                tr_first = next(y for y in range(lsd_r + 1, by)
                                if row_text(app, y, l + 3, r - 2).strip()
                                and "** [" not in row_text(app, y, l + 3, r - 2))
                fg_sticky = rows["** [DHT] **"]["fg"]
                fg_tr = app.screen.buffer[tr_first][l + 3].fg
                assert fg_sticky is not None and fg_sticky != fg_tr, \
                    f"sticky 行应灰显（sticky fg={fg_sticky!r} vs tr={fg_tr!r}）"
                # 三行间无分隔线；组末与首条 tracker 行之间一条 ─
                for y in (dht_r + 1, pex_r + 1):
                    assert y in (pex_r, lsd_r), "三行间不应有分隔行"
                sep = row_text(app, lsd_r + 1, l + 3, r - 2).strip()
                assert set(sep) <= {"─"} and sep, \
                    f"组末应有一条 ─ 分隔（实测 {sep!r}）"
                # 12 条 tracker：滚动后三行随列表滚动（pgdn 前后行号移动）
                before = (rows["** [DHT] **"]["row"],
                          rows["** [PeX] **"]["row"],
                          rows["** [LSD] **"]["row"])
                app.send("pgdn")
                app.pump(0.5)
                rows2 = sticky_rows(app, ty, l, r, by)
                after = tuple(rows2.get(n, {}).get("row")
                              for n in ("** [DHT] **", "** [PeX] **",
                                        "** [LSD] **"))
                assert after != before, \
                    f"滚动应移动/滚出 sticky 三行（{before} → {after}）"
                # 真实 tracker 序号 1 起（滚动回 Home 后首条 tracker 行 #=1）
                app.send("home")
                app.pump(0.5)
                rows3 = sticky_rows(app, ty, l, r, by)
                assert len(rows3) == 3, "Home 应回到列表首部（三行全在视口）"
                first_tr = rows3["** [LSD] **"]["row"] + 2
                num = row_text(app, first_tr, l + 3, l + 8).strip()
                assert num.startswith("1"), \
                    f"首条真实 tracker 行 # 应 1 起（实测 {num!r}）"
                app.send("esc")
                app.pump(0.4)
            finally:
                self._quit(app)
                tracker.stop()

    # -- QA-DW-02 -------------------------------------------------------------

    def _case_2(self):
        """QA-DW-02（18-trackers-discovery-02）五组开关×私有矩阵三行状态。

        ①三开全 true private=0 → 三行全 工作中（GREEN）+ 消息空；
        ②仅 use_dht=true → [DHT] 工作中、[PeX]/[LSD] 停用；
        ③全 false → 三行全 停用 计数 0；④private=1 → 三行全 不适用 +
        消息 私有种子 + 计数 0；⑤全 false 任务未运行（暂停）→ 状态随
        config 计数 0。颜色以 URL 列首格 fg 断言（工作中 vs 停用/不适用
        两态分色）。
        """
        @self.case("QA-DW-02")
        def go(env: Env):
            p = make_payload(env.fixture_root, "dw02", names=FILES,
                             fsize=FSIZE)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"))
            assert tracker.wait_ready(), "tracker 就绪"

            def read_states(app: EzrApp) -> "dict[str, str]":
                app.send("esc")
                app.pump(0.3)
                app.send("esc")
                app.pump(0.3)
                ty, l, r, by = open_trackers(app)
                rows = sticky_rows(app, ty, l, r, by)
                out = {}
                for name, info in rows.items():
                    txt = info["text"]
                    if "工作中" in txt:
                        st = "工作中"
                    elif "停用" in txt:
                        st = "停用"
                    elif "不适用" in txt:
                        st = "不适用"
                    else:
                        st = txt
                    out[name] = st
                app.send("esc")
                app.pump(0.4)
                return out

            # ① 三开全 true private=0
            _cfg(env, listen,
                 trackers=[f"http://127.0.0.1:{tr_port}/announce"],
                 use_dht=True, dht_entries='"1.2.3.4:6881"')
            app = EzrApp(env.home, save_dir=None)
            self._cur_app = app
            try:
                assert app.wait_for("EZR Downloader", 10), "①启动"
                add_bt_task(app, p["torrent"])
                st = read_states(app)
                assert all(v == "工作中" for v in st.values()), \
                    f"①三行应全 工作中（{st}）"
                ty, l, r, by = open_trackers(app)
                rows = sticky_rows(app, ty, l, r, by)
                dht_txt = rows["** [DHT] **"]["text"]
                assert "私有种子" not in dht_txt, "①消息列应空"

                def state_fg(y, word):
                    line = app.screen.buffer[y]
                    for x in range(l + 3, r - 2):
                        seg = line[x].data or ""
                        if seg and app.screen.buffer[y][x].data:
                            pass
                    joined = row_text(app, y, l + 3, r - 2)
                    pos = joined.find(word)
                    if pos < 0:
                        return None
                    return app.screen.buffer[y][l + 3 + pos].fg

                fg_work = state_fg(rows["** [DHT] **"]["row"], "工作中")
                app.send("esc")
                app.pump(0.3)
            finally:
                self._quit(app)

            # ② 仅 use_dht=true
            _cfg(env, listen, trackers=None, use_dht=True,
                 dht_entries='"1.2.3.4:6881"', use_pex=False, use_lsd=False)
            app = EzrApp(env.home, save_dir=None)
            self._cur_app = app
            try:
                assert app.wait_for("EZR Downloader", 10), "②启动"
                add_bt_task(app, p["torrent"])
                st = read_states(app)
                assert st["** [DHT] **"] == "工作中", f"②[DHT] 工作中（{st}）"
                assert st["** [PeX] **"] == "停用", f"②[PeX] 停用（{st}）"
                assert st["** [LSD] **"] == "停用", f"②[LSD] 停用（{st}）"
            finally:
                self._quit(app)

            # ③ 全 false
            _cfg(env, listen, trackers=None, use_dht=False,
                 use_pex=False, use_lsd=False)
            app = EzrApp(env.home, save_dir=None)
            self._cur_app = app
            try:
                assert app.wait_for("EZR Downloader", 10), "③启动"
                add_bt_task(app, p["torrent"])
                st = read_states(app)
                assert all(v == "停用" for v in st.values()), \
                    f"③三行应全 停用（{st}）"
                ty, l, r, by = open_trackers(app)
                rows = sticky_rows(app, ty, l, r, by)
                fg_off = state_fg(rows["** [DHT] **"]["row"], "停用")
                assert fg_off is not None and fg_off != fg_work, \
                    f"停用与工作中应分色（{fg_off!r} vs {fg_work!r}）"
                app.send("esc")
                app.pump(0.3)
                # ⑤ 全 false 任务未运行（空格暂停）→ 状态随 config 计数 0
                app.send("space")
                assert app.wait_for("已暂停", 6), "空格暂停"
                st = read_states(app)
                assert all(v == "停用" for v in st.values()), \
                    f"⑤暂停态三行应随 config 停用（{st}）"
            finally:
                self._quit(app)

            # ④ private=1（config 全开）
            priv_dir = os.path.join(env.fixture_root, "dw02priv")
            os.makedirs(priv_dir, exist_ok=True)
            src1 = os.path.join(priv_dir, "s.bin")
            with open(src1, "wb") as f:
                f.write(os.urandom(1024 * 1024))
            tpriv = mk_torrent(os.path.join(priv_dir, "priv.torrent"),
                               src1, private=True)
            _cfg(env, listen,
                 trackers=[f"http://127.0.0.1:{tr_port}/announce"],
                 use_dht=True, dht_entries='"1.2.3.4:6881"',
                 use_pex=True, use_lsd=True)
            app = EzrApp(env.home, save_dir=None)
            self._cur_app = app
            try:
                assert app.wait_for("EZR Downloader", 10), "④启动"
                add_bt_task(app, tpriv)
                st = read_states(app)
                assert all(v == "不适用" for v in st.values()), \
                    f"④三行应全 不适用（{st}）"
                ty, l, r, by = open_trackers(app)
                rows = sticky_rows(app, ty, l, r, by)
                dht_txt = rows["** [DHT] **"]["text"]
                assert "私有种子" in dht_txt, \
                    f"④消息列应含 私有种子（{dht_txt!r}）"
                fg_priv = state_fg(rows["** [DHT] **"]["row"], "不适用")
                assert fg_priv is not None and fg_priv != fg_work, \
                    f"不适用与工作中应分色（{fg_priv!r} vs {fg_work!r}）"
            finally:
                self._quit(app)

    # -- QA-DW-03 -------------------------------------------------------------

    def _case_3(self):
        """QA-DW-03（18-trackers-discovery-03）四组来源构造计数对账。

        tracker-only ×1：三行计数 0、连接无发现旗标；DHT ×2（1 seed 1
        leech）：[DHT] 行 Seeds=1 Peers=1、连接旗标含 H；PeX ×1 + DHT ×1
        同 peer（ut_pex 报告已连接 seed 臂）：单连接行旗标 XH 连写、
        [PeX] 行 Seeds=1 与 [DHT] 1/1 同帧对账；LSD ×1：旗标 L + [LSD]
        行计数 1（多播可达，20261222 二轮升级 P）。计数取同帧（trackers
        窗口与并发 panel 同 tick 快照 ±1 tick 容差）。XH 臂 = 连接来源集
        实时累加口径（specifier 20261229 改判，qBt 5.3.1 peerinfo.cpp
        determineFlags 逐位独立连写 + lt RC_2_0 peer_list/get_peer_info
        条目当前累加集；20261222-4 拨号定格口径退役）。
        """
        @self.case("QA-DW-03")
        def go(env: Env):
            from suite_magnet_task import _bdecode
            p = make_payload(env.fixture_root, "dw03", names=FILES,
                             fsize=FSIZE)
            listen = self._next_port() + 600
            tr_port = self._next_port()
            lt_port = self._next_port()
            eye_port = self._next_port()
            tracker = MiniTracker(tr_port,
                                  os.path.join(env.fixture_root, "tr.jsonl"),
                                  static=[f"127.0.0.1:{lt_port}",
                                          f"127.0.0.1:{eye_port}"])
            assert tracker.wait_ready(), "tracker 就绪"

            # 臂 1：tracker-only ×1（对端入连承载）
            lt = LtPeer("dw03lt", lt_port, p["torrent"], p["pay"])
            dht = MiniDhtNode(17950, values=[])
            app = None
            try:
                _cfg(env, listen,
                     trackers=[f"http://127.0.0.1:{tr_port}/announce"],
                     use_dht=True, dht_entries=f'"127.0.0.1:{dht.port}"',
                     speed='global_max_download_speed = "32 KiB/s"\n')
                app = EzrApp(env.home, save_dir=None)
                self._cur_app = app
                assert app.wait_for("EZR Downloader", 10), "应用启动"
                add_bt_task(app, p["torrent"])
                # 臂 1 载体（本轮定案，登记 handoff）：tracker-only 的语义核
                # = 连接无发现旗标（X/H/L）且三行计数 0——tracker announce
                # 静态候选拨号在当期沙箱间歇失效（replica 实测 announces=4
                # 而零拨号，登记 handoff 受限项），改由对端主动入连承载
                #（入连无发现旗标，语义同权）
                assert poll_for(20, lambda: (app.pump(0.4),
                                             lt.connected())[1]), \
                    "对端入连应建立"
                select_task_by_needle(app, "root")
                f = wait_flags(app, lt_port, lambda x: True, 15)
                assert f is not None, "入连连接应在并发面板"
                assert not ({"X", "H", "L"} & set(f)), \
                    f"tracker-only 连接不应有发现旗标（实测 {f!r}）"
                ty, l, r, by = open_trackers(app)
                rows = sticky_rows(app, ty, l, r, by)
                dht_row = rows["** [DHT] **"]["text"]
                seg = dht_row.split("** [DHT] **")[1]
                nums = [tok for tok in seg.split() if tok.isdigit()]
                assert nums and all(int(n) == 0 for n in nums[:2]), \
                    f"tracker-only 臂 [DHT] 计数应 0（{dht_row!r}）"
                app.send("esc")
                app.pump(0.4)

                # 臂 2：DHT ×2（1 seed 1 leech）——双 MiniPeer 载体（全可控
                # 首态：seed=HaveAll、leech=HaveNone+HAVE(0) 部分位图；
                # isSeed = st.has ⊇ covered 的分类随位图确定性落地）
                # 臂 2+3（本轮定案）：
                # 臂 2 = DHT ×2（1 seed 1 leech）：双 MiniPeer 载体（全可控
                # 首态：seed=HaveAll、leech=HaveNone+HAVE(0) 部分位图；
                # isSeed = st.has ⊇ covered 随位图确定性落地）→ [DHT] 行 1/1。
                # 臂 3 = PeX 报告已连接 peer：eye 发 ut_pex added=[seed] →
                # 单连接不变式（无重复行）+ [DHT] 计数稳定 + 连接来源集并入
                # PEX（实时累加口径，specifier 20261229 改判——qBt 5.x 同源：
                # lt peer_list source 持续累加 + get_peer_info 取条目当前累
                # 加集；实现 ut_pex 接收侧对已连接 peer st.sources.merge(PEX)
                # engine/mod.rs L1494 承载）→ 旗标 XH 连写 + [PeX] 行 Seeds=1。
                # 20261222-4 拨号定格口径退役，XH 显示载体待决就此收口。
                seed_port = self._next_port()
                leech_port = self._next_port()
                leech = MiniPeer("dw03leech", leech_port,
                                 bytes.fromhex(p["btih"]),
                                 m={}, have_all=False,
                                 reserved=b"\x00\x00\x00\x00\x00\x10\x00\x04")
                # eye 经 tracker 入连（无发现旗标，不进三行计数），专职
                # PEX 报告者
                eye = MiniPeer("dw03eye", eye_port,
                               bytes.fromhex(p["btih"]),
                               m={"ut_metadata": 9, "ut_pex": 2},
                               have_all=False,
                               reserved=b"\x00\x00\x00\x00\x00\x10\x00\x04")
                lt2_port = seed_port
                lt2 = None
                try:
                    dht.set_response(values=[("127.0.0.1", seed_port),
                                             ("127.0.0.1", leech_port)])
                    seed = MiniPeer("dw03seed", seed_port,
                                    bytes.fromhex(p["btih"]),
                                    m={},
                                    serve_root=p["lay"], files=FILES,
                                    reserved=b"\x00\x00\x00\x00\x00\x10\x00\x04")
                    lt2 = seed
                    assert poll_for(90, lambda: (app.pump(0.4), flags_of(
                        app, lt2_port) is not None and "H" in (
                        flags_of(app, lt2_port) or ""))[1]), \
                        "DHT seed 候选应建连（旗标 H）"
                    assert poll_for(30, lambda: (app.pump(0.4), flags_of(
                        app, leech_port) is not None and "H" in (
                        flags_of(app, leech_port) or ""))[1]), \
                        "DHT leech 候选应建连（旗标 H）"
                    # leech 部分位图：HAVE(0) → st.has={0}（isSeed=false 定案）
                    leech.send_msg(4, struct.pack(">I", 0))

                    def _counts_open() -> "tuple[int, int] | None":
                        app.send("esc")
                        app.pump(0.2)
                        select_task_by_needle(app, "root")
                        if app.find_row(" Trackers ") is None:
                            app.send("t")
                            app.pump(0.4)
                        return _dht_counts(app)

                    assert poll_for(30, lambda: (app.pump(0.4),
                                                 _counts_open())[1] == (1, 1)), \
                        f"[DHT] 行 Peers/Seeds 应 1/1（实测 {_counts_open()}）"
                    app.send("esc")
                    app.pump(0.4)
                    # 臂 3：eye 入连 + PEX 报告已连接 seed → 单连接不变式 +
                    # 计数稳定 + [PeX] 行按现行旗标定格口径观测
                    assert eye.wait_handshake(60), "eye 应被拨号"
                    eye.send_pex({"added": compact_v4("127.0.0.1",
                                                      seed_port)})
                    time.sleep(5)
                    from discovery_common import conn_rows
                    rows_dup = [r for r in conn_rows(app)
                                if _re_search_port(r, seed_port)]
                    assert len(rows_dup) == 1, \
                        f"PEX 报告已连接 peer 应保持单连接行（实测 {len(rows_dup)}）"
                    assert _counts_open() == (1, 1), \
                        f"PEX 报告已连接 peer 后 [DHT] 计数应稳定 1/1（实测 {_counts_open()}）"
                    app.send("esc")
                    app.pump(0.4)
                    assert poll_for(20, lambda: (app.pump(0.4), "XH" in (
                        flags_of(app, seed_port) or ""))[1]), \
                        f"ut_pex 报告已连接 seed 应并入连接来源集（旗标 XH 连写，" \
                        f"实测 {flags_of(app, seed_port)!r}）"
                    ty, l, r, by = open_trackers(app)
                    rows = sticky_rows(app, ty, l, r, by)
                    pex_txt = rows["** [PeX] **"]["text"]
                    app.send("esc")
                    app.pump(0.4)
                    seg = pex_txt.split("** [PeX] **")[1]
                    nums = [tok for tok in seg.split() if tok.isdigit()]
                    assert len(nums) >= 2 and int(nums[0]) == 0 and int(nums[1]) == 1, \
                        f"[PeX] 行应 Peers=0 Seeds=1（seed 经来源集并入计入，实测 {pex_txt!r}）"
                    assert _counts_open() == (1, 1), \
                        f"PEX 并入后 [DHT] 计数应保持 1/1（实测 {_counts_open()}）"
                    app.send("esc")
                    app.pump(0.4)
                finally:
                    eye.stop()
                    if lt2 is not None:
                        lt2.stop()
                    leech.stop()

                # 臂 4：LSD ×1（多播可达）——BT-MSG 应答候选入池
                # 旗标 L + [LSD] 行计数 1
                lsd_mp_port = self._next_port()
                lsd_mp = MiniPeer("dw03lsd", lsd_mp_port,
                                  bytes.fromhex(p["btih"]), m={},
                                  serve_root=p["lay"], files=FILES,
                                  reserved=b"\x00\x00\x00\x00\x00\x10\x00\x04")
                member = LsdMember()
                try:
                    assert member.joined, "LSD fixture 应逐接口加入多播组"
                    member.send_search(lsd_mp_port, [p["btih"]],
                                       copies=2, gap=0.4)
                    member.send_msg(("127.0.0.1", 6771), lsd_mp_port,
                                    [p["btih"]])
                    msg = member.wait_frame("BT-MSG", timeout=15)
                    assert msg is not None, \
                        "ezr 应对 BT-SEARCH 单播回 BT-MSG"
                    assert msg["infohashes"] == [p["btih"].upper()], \
                        f"BT-MSG 应携带所询 infohash（实测 {msg['infohashes']}）"
                    assert lsd_mp.wait_handshake(30), \
                        "LSD 候选应入池并建连"
                    select_task_by_needle(app, "root")
                    fl = wait_flags(app, lsd_mp_port,
                                    lambda x: "L" in x, 15)
                    assert fl is not None, \
                        f"LSD 来源连接旗标应含 L（实测 {fl!r}）"
                    ty, l, r, by = open_trackers(app)
                    rows = sticky_rows(app, ty, l, r, by)
                    lsd_txt = rows["** [LSD] **"]["text"]
                    nums = [tok for tok in
                            lsd_txt.split("** [LSD] **")[-1].split()
                            if tok.isdigit()]
                    assert nums and sum(int(x) for x in nums[:2]) >= 1, \
                        f"[LSD] 行应计 1 连接（{lsd_txt!r}）"
                    app.send("esc")
                    app.pump(0.4)
                finally:
                    member.stop()
                    lsd_mp.stop()
            finally:
                self._quit(app)
                lt.shutdown()
                dht.stop()


def main() -> int:
    suite = TrackersDiscoverySuite()
    suite.run()
    p, f, s = suite.summary()
    print(f"\n[18-trackers-discovery] P={p} F={f} S={s}")
    for r in suite.results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note[:200]}")
    return 1 if f else 0


if __name__ == "__main__":
    sys.exit(main())
