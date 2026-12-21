#!/usr/bin/env python3
"""suite_persistence_config.py — QA 套件 · 01-persistence-config 持久化配置与生命周期（期号 01）。

对应规程：project/qa/01-persistence-config-qa.md（v1.27 规程 14 用例；本套件实注册 15 用例 = PC-01..15 全量，
v1.27 可执行化扩面轮 20261116：PC-10/11/12 新增 + PC-13 补 BT 下载流程——待批② 与观察项均经操作者裁决；
期号 03 新增 PC-15 由 QA 20261221 轮补齐规程注记欠账「runner 同步归下一 coder/QA 轮」）。
QA-PC-12（旧格式 config 兼容口径）双层承载：解析行为由 hardening_v115.rs（锚
01-persistence-config-12）集成套件锁死，本 pty 套件承载 UI 层观察面（零警告/默认值生效/
代理下拉无旧条目/新表头追加生效），与集成锚不重复。
端到端 UI 层验证：CLI 启动/退出操作 + ~/.ezr 磁盘产物观察 + TUI 状态断言 + 双实例进程操作。
只经用户可达入口，不进入项目内部 API。

口径注记（QA-PC-04，已裁决）：http_concurrency 非法值原 Gherkin（99→4 回退）与
单元测试（999→64 钳制）矛盾；操作者裁决改规格随实现（钳制 1–64 上限），Gherkin 场景 04
与规程均已同步为回退/钳制语义，本套件断言与两者一致。
"""

from __future__ import annotations

import json
import os
import re
import signal
import socket
import subprocess
import time

from suite_modify_bt import (
    FILES,
    FSIZE,
    LtPeer,
    _Tracker,
    _cycle_to_visible,
    _disk_file,
    _make_payload,
    _make_torrent,
    _read_driver_announces,
    _tab_to_button,
)

from harness import (
    EZR_BIN, Env, EzrApp, Suite, add_task_via_dialog, assert_file_content,
    assert_in, assert_not_in, detail_text, file_bytes, read_file,
    open_add_dialog_via_cmd, wait_file_size, task_pct, QA_FILE_SIZES,
)
from suite_magnet_task import MiniDhtNode
from suite_reload_config import CTRL_R, TOAST_OK
from suite_trackers_window import _cell, _row_text

FIVE_M = QA_FILE_SIZES["five-m.bin"]
THREE_M = QA_FILE_SIZES["three-m.bin"]


def _free_listen_port() -> int:
    for port in (41899, 41901, 41903, 41907, 41909):
        with socket.socket() as s:
            try:
                s.bind(("127.0.0.1", port))
                return port
            except OSError:
                continue
    raise AssertionError("listen_port 候选端口全部被占（占用回退随机+警告会破坏零警告断言）")


def _mini_torrent(name: str) -> bytes:
    """最小合法单文件 .torrent（5 字节 payload，20 字节伪 pieces）。"""
    buf = bytearray()
    buf += b"d8:announce14:udp://seed/ann"
    buf += b"4:infod6:lengthi5e4:name%d:" % len(name)
    buf += name.encode()
    buf += b"12:piece lengthi16384e6:pieces20:"
    buf += bytes(20)
    buf += b"ee"
    return bytes(buf)


class PersistenceConfigSuite(Suite):
    def __init__(self):
        super().__init__("01-persistence-config", port_base=41500)

    # -- 公共操作 -------------------------------------------------------------

    @staticmethod
    def _pause_at_progress(app: EzrApp, min_pct: float, timeout: float = 40.0) -> None:
        deadline = time.time() + timeout
        while time.time() < deadline:
            app.pump(0.2)
            pct = task_pct(app)
            if pct is not None and pct >= min_pct:
                break
        app.send("space")
        assert app.wait_for("已暂停", 5), "暂停后应显示已暂停"

    @staticmethod
    def _wait_sidecar(app: EzrApp, sc: str, timeout: float = 15.0) -> None:
        """等待 sidecar 首次周期落盘（2s 周期）。

        Space 暂停不触发 sidecar 写（快路径暂停可发生在首个 2s 周期之前），
        「Q 后 sidecar 保留」断言前必须等到底层已有周期落盘产物，否则
        慢速门控下的退出窗口会落在首刷之前（v138 QA 会话实测）。
        """
        deadline = time.time() + timeout
        while time.time() < deadline:
            app.pump(0.2)
            if file_bytes(sc) is not None:
                return
            time.sleep(0.1)
        raise AssertionError(f"{timeout}s 内 sidecar 未落盘: {sc}")

    @staticmethod
    def _quit_and_check(app: EzrApp, key: str) -> int:
        """按 key（q/esc/ctrl_c）优雅退出并回收退出码。"""
        app.send(key)
        deadline = time.time() + 8
        while time.time() < deadline:
            app.pump(0.1)
            if app.exit_code is not None:
                break
        code = app.exit_code
        app.close()
        return code if code is not None else -1

    # -- 用例 -----------------------------------------------------------------

    def run(self) -> list[CaseResult]:
        for i in range(1, 16):
            getattr(self, f"_case_{i:02d}")()
        return self.results

    def _case_01(self):
        """QA-PC-01 预置各状态任务→优雅退出→重启：任务/历史/顺序与续传点还原。

        口径注记（已修正）：重启后默认页签为「正在下载」（全部非终态任务），
        已完成任务在第二页签——按 Tab 验证含历史在内的全部还原
        （Gherkin：全部任务（含已完成与已失败历史）与列表顺序完整还原）。
        """
        @self.case("QA-PC-01")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            add_task_via_dialog(app, env, env.fixture.url("small.bin"))
            assert app.wait_for("已完成", 10)
            add_task_via_dialog(app, env, env.fixture.url("ghost-404.bin"))
            assert app.wait_for("已失败", 10)
            add_task_via_dialog(app, env, env.fixture.url("five-m.bin?speed=800000"))
            self._pause_at_progress(app, min_pct=25.0)
            paused_pct = detail_text(app)
            add_task_via_dialog(app, env, env.fixture.url("three-m.bin?speed=800000"))
            assert app.wait_for("下载中", 8)
            code = self._quit_and_check(app, "q")
            assert code == 0, f"优雅退出码应为 0，得到 {code}"
            # 重启还原：默认页签含失败/暂停/下载中（自动续传）任务
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                assert app.wait_for("ghost-404", 8), "失败任务应还原"
                text = app.text()
                assert_in("已失败", text, "失败状态保持")
                assert_in("已暂停", text, "暂停状态保持")
                # v1.13 页签行计数：1 已完成 + 3 非完成（失败/暂停/下载中）= 全部 4 任务
                assert_in("正在下载 (3)", text, "非完成 3 任务还原（v1.13 页签行口径）")
                assert_in("已完成 (1)", text, "已完成 1 任务还原")
                # 下载中任务重启后自动续传至完成（结果口径，避免速率竞速）
                assert app.wait_for("已完成 (2)", 90), "退出前下载中的任务应续传至完成（v1.13 页签行口径）"
                # 已完成历史（含顺序：small.bin 先于 three-m）在第二页签
                # （v1.30：Tab 改面板焦点，页签键 ] 承载切页）
                app.send("]")
                app.pump(0.3)
                text = app.text()
                assert_in("small.bin", text, "已完成历史应还原（第二页签）")
                assert_in("three-m.bin", text, "续传完成任务应还原（第二页签）")
                assert text.index("small.bin") < text.index("three-m.bin"), \
                    "列表顺序应与添加顺序一致"
            finally:
                app.graceful_quit()

    def _case_02(self):
        """QA-PC-02 添加任务后检查主目录：.ezr/state 注册表；config 缺失或合法；sidecar。"""
        @self.case("QA-PC-02")
        def go(env: Env):
            # 引擎侧限速拉开下载窗：sidecar 随首块落盘，完成前有稳定观察窗
            env.write_config('[common]\nglobal_max_download_speed = "1 MiB/s"\n')
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(app, env, env.fixture.url("three-m.bin?speed=700000"))
                assert app.wait_for("下载中", 8)
                state_dir = os.path.join(env.home, ".ezr", "state")
                assert os.path.isdir(state_dir), "应存在 .ezr/state 目录"
                reg = os.path.join(state_dir, "registry.json")
                assert file_bytes(reg) is not None, "应存在注册表文件 registry.json"
                cfg = os.path.join(env.home, ".ezr", "config.toml")
                if file_bytes(cfg) is not None:
                    text = open(cfg, encoding="utf-8").read()
                    assert "==" not in text.replace("== ", ""), "配置应为合法 TOML"
                # sidecar 随首块落盘（有界轮询，完成前可观察；不预设固定延迟）
                sc = os.path.join(env.save_dir, "three-m.bin.ezr")
                deadline = time.time() + 10
                while time.time() < deadline and file_bytes(sc) is None:
                    app.pump(0.2)
                assert file_bytes(sc) is not None, "sidecar 应随目标文件"
                app.send("space")
                app.wait_for("已暂停", 5)
            finally:
                app.graceful_quit()

    def _case_03(self):
        """QA-PC-03 删除 config 后下载：默认并发 8/槽位 5/动态分段/download_dir 默认
        （v1.66 同步：默认并发 8（v1.62）、动态分段标签（D83，块口径退役））。"""
        @self.case("QA-PC-03")
        def go(env: Env):
            cfg = os.path.join(env.home, ".ezr", "config.toml")
            if file_bytes(cfg) is not None:
                os.remove(cfg)
            app = EzrApp(env.home, save_dir=None)  # 保存目录留空 → 走默认下载目录
            try:
                # 对话框目录字段留空（save_dir=""）→ 默认 download_dir
                add_task_via_dialog(app, env, env.fixture.url(f"five-m.bin?speed=900000"),
                                    save_dir="")
                assert app.wait_for("下载中", 8)
                d = detail_text(app)
                # v1.14：详情类型行无并发数；默认并发 8 生效经注册表落盘
                # concurrency 核验（头部全量活跃 8 在 5 MB 斜坡语义下不可达，
                # 偏差登记 handoff 待批，同 _case_12 注记）
                deadline = time.time() + 15.0
                _active = False
                while time.time() < deadline:
                    app.pump(0.1)
                    if re.search(r"并发 [1-9]", app.text()):
                        _active = True
                        break
                assert _active, "头部应显示活跃并发（数据面）"
                _reg = os.path.join(env.home, ".ezr", "state", "registry.json")
                with open(_reg, encoding="utf-8") as _f:
                    _tasks = json.load(_f).get("tasks", [])
                assert _tasks and _tasks[0].get("concurrency") == 8, \
                    "默认并发 8（FR-05-05，注册表核验）"
                assert_in("动态分段", d, "动态分段标签（D83）")
                text = app.text()
                assert_in("下载槽位", text, "槽位栏存在")
                m = re.search(r"下载槽位 (\d+)/(\d+)", text)
                assert m and m.group(2) == "5", f"默认槽位 5: {m.group(0) if m else '未见'}"
                target = os.path.join(env.home, "Downloads", "five-m.bin")
                wait_file_size(target, FIVE_M, 90, app=app)
                assert_file_content(target, FIVE_M)
            finally:
                app.graceful_quit()

    def _case_04(self):
        """QA-PC-04 非法配置拒绝启动并报错（v1.21 行为翻转，FR-01-71 v1.47 回退臂退役；FR-02-35）。

        v1.24 QA 终验轮同步（FR-02-40②）：seed_duration_secs 已退役（按未知键口径直接废弃，
        零迁移零警告不报错不生效），拒绝行改判 default_seed_duration_m = 0（新键标量非法）；
        退役键静默忽略改为独立正探针（启动成功）。feature 场景 04 残留旧行与规程
        QA-PC-04 旧键表述已由 specifier 同步结案（v1.24/v1.25，待批① 裁决 20261116——
        max_speed 退役键拒绝行删除、退役键不入拒绝集）；本注记结案回填 = v1.26 同步轮
        （20261116，runner 面沿 20261112 锚点对齐轮先例）。
        """
        @self.case("QA-PC-04")
        def go(env: Env):
            # v1.21 修订（FR-02-35/D70）：任一键的语义非法值（0/负/越界/非法字符串值/
            # 非法单位写法/白名单外 scheme/重复项）= 启动失败并报错（错误含配置文件路径、
            # 键点路径与非法原因；非零退出码退出；配置文件字节级不变）。
            # 已知偏差已结案（v1.25，待批① 裁决 20261116）：Examples 的 common.max_speed
            # 行已由 specifier 删除（退役键不入拒绝集，按未知键静默忽略——场景 12 与单测
            # legacy_max_speed_key_retired_as_unknown 同口径）；本套件行集 32 行为终态锚。
            rows = (
                ("common.download_slots", "0"),
                ("http.max_retries", "-1"),
                ("http.http_concurrency", "129"),
                ("http.progress_tick_ms", "0"),
                ("http.sidecar_flush_secs", "0"),
                ("bt.bt_concurrency", "0"),
                ("bt.bt_concurrency", "99"),
                ("bt.peer_pipeline", "0"),
                ("bt.upload_slots", "0"),
                ("bt.upload_read_concurrency", "0"),
                ("bt.idle_eviction_secs", "-1"),
                ("bt.connect_timeout_secs", "0"),
                ("bt.handshake_timeout_secs", "0"),
                ("bt.request_timeout_secs", "0"),
                ("bt.requests_per_piece", "0"),
                ("bt.rechoke_interval_secs", "0"),
                ("bt.optimistic_interval_secs", "0"),
                ("bt.progress_emit_min_interval_ms", "0"),
                ("bt.tracker_numwant", "0"),
                ("bt.peer_retry_base_secs", "0"),
                ("bt.peer_retry_cap_secs", "0"),
                ("bt.tracker_backoff_start_secs", "0"),
                ("bt.tracker_backoff_cap_secs", "0"),
                ("bt.udp_base_timeout_secs", "0"),
                ("bt.udp_retries", "0"),
                ("bt.default_seed_duration_m", "0"),
                ("bt.trackers", '["ftp://x/ann"]'),
                ("bt.peer_connection_protocol", '["tcp","tcp"]'),
            )
            for key_point, value in rows:
                table, key = key_point.split(".", 1)
                env.write_config(f"[{table}]\n{key} = {value}\n")
                cfg_path = env.config_path()
                before = open(cfg_path, "rb").read()
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    deadline = time.time() + 8
                    while app.exit_code is None and time.time() < deadline:
                        app.pump(0.2)
                    assert app.exit_code is not None, \
                        f"{key_point} = {value} 应拒绝启动（8s 内退出）"
                    assert app.exit_code != 0, \
                        f"{key_point} = {value} 退出码应非零，实得 {app.exit_code}"
                    text = app.text()[-2000:]
                    flat = "".join(text.split("\n"))
                    assert_in("配置文件", text, f"{key_point}：报错含配置文件语义")
                    assert_in(key_point, flat,
                              f"{key_point}：报错含键点路径（终端换行归一后断言）")
                    assert_in("拒绝启动", text, f"{key_point}：报错含拒绝启动原因")
                    after = open(cfg_path, "rb").read()
                    assert after == before, f"{key_point}：配置文件应字节级不变"
                finally:
                    if app.exit_code is None:
                        app.graceful_quit()
            env.write_config("[bt]\nseed_duration_secs = 0\n")
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                assert app.wait_for("EZR Downloader", 8), \
                    "退役键 seed_duration_secs 按未知键口径静默忽略（不报错不生效，FR-02-40②）"
            finally:
                app.graceful_quit()

            # v1.66 同步（v1.65/D97①/notes:1143 探针矩阵）：MDM 移植四退役键
            # 拒绝启动矩阵——各一行「合法值 + 键名」组合（值无关性证明，与
            # 非法值拒绝相区分）+ min_split_kib=0 标量非法行
            retired_rows = (
                ("http.block_size_http", "1048576"),
                ("http.throttle_burst_secs", "1.0"),
                ("http.throttle_sleep_ms", "20"),
                ("http.dns_race_grace_ms", "1000"),
                ("http.min_split_kib", "0"),
            )
            for key_point, value in retired_rows:
                table, key = key_point.split(".", 1)
                env.write_config(f"[{table}]\n{key} = {value}\n")
                cfg_path = env.config_path()
                before = open(cfg_path, "rb").read()
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    deadline = time.time() + 8
                    while app.exit_code is None and time.time() < deadline:
                        app.pump(0.2)
                    assert app.exit_code is not None, \
                        f"{key_point} = {value} 应拒绝启动（8s 内退出）"
                    assert app.exit_code != 0, \
                        f"{key_point} = {value} 退出码应非零，实得 {app.exit_code}"
                    text = app.text()[-2000:]
                    flat = "".join(text.split("\n"))
                    assert_in(key_point, flat,
                              f"{key_point}：报错含键点路径（终端换行归一后断言）")
                    after = open(cfg_path, "rb").read()
                    assert after == before, f"{key_point}：配置文件应字节级不变"
                finally:
                    if app.exit_code is None:
                        app.graceful_quit()

    def _case_05(self):
        """QA-PC-05（v1.66 同步 D83/D92/D97②）[http] 合法 min_split_kib 值两轮：
        启动零警告 + 下载完成 + 详情动态分段标签（块概念退役，切分粒度无 UI
        展示面——生效面由引擎单元测试承载，本用例承载配置接受与下载健康）。"""
        @self.case("QA-PC-05")
        def go(env: Env):
            # 每轮独立子目录 + 查询参数差异化 URL（判重同 URL 即任务身份）
            for seq, msk in enumerate((512, 64)):
                sub = os.path.join(env.save_dir, f"msk{seq}")
                env.write_config(f"[http]\nmin_split_kib = {msk}\n")
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    add_task_via_dialog(
                        app, env, env.fixture.url(f"five-m.bin?speed=900000&r={seq}"),
                        save_dir=sub)
                    assert app.wait_for("下载中", 8)
                    assert_in("动态分段", detail_text(app)), \
                        f"msk={msk} 详情应有动态分段标签"
                    target = os.path.join(sub, "five-m.bin")
                    wait_file_size(target, QA_FILE_SIZES["five-m.bin"], 60, app=app)
                    assert file_bytes(target) == QA_FILE_SIZES["five-m.bin"], \
                        f"msk={msk} 下载应完整落盘"
                    app.send("space")
                    app.wait_for("已暂停", 5)
                    app.graceful_quit()
                except Exception:
                    app.graceful_quit()
                    raise

    def _case_06(self):
        """QA-PC-06 download_slots=2 添加 4 任务：前 2 下载；槽位栏 n/2；其余排队。"""
        @self.case("QA-PC-06")
        def go(env: Env):
            # 引擎侧限速：fixture ?speed 为单请求口径，多连接聚合后失效；
            # global_max_download_speed 保证任务占用槽位的时间窗（TP-01 权威口径）
            # v1.66 同步：http_concurrency=1 钉单连接 + 总闸 256KiB/s（默认 8
            # 连接聚合下 4×3MB 在观察窗内完成 → 槽位空 → 满载形态不可观察）
            env.write_config('[common]\ndownload_slots = 2\nglobal_max_download_speed = "256 KiB/s"\n\n[http]\nhttp_concurrency = 1\n')
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                for i in range(4):
                    add_task_via_dialog(
                        app, env,
                        env.fixture.url(f"three-m.bin?swapsize={3000000 + i}"))
                assert app.wait_for("下载槽位 2/2", 12), "应满载 2/2"
                text = app.text()
                assert_in("排队第", text, "第 3/4 个任务应排队")
                assert text.count("下载中") >= 2, "应恰有 2 个下载中（占满槽位）"
            finally:
                app.graceful_quit()

    def _case_07(self):
        """QA-PC-07 运行中二次启动：第二实例「ezr 已在运行」非零退出；首实例正常（AC-11）。"""
        @self.case("QA-PC-07")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(app, env, env.fixture.url("five-m.bin?speed=600000"))
                assert app.wait_for("下载中", 8)
                env_full = {
                    "HOME": env.home, "TERM": "xterm-256color",
                    "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
                    "LANG": "C.UTF-8",
                }
                r = subprocess.run([EZR_BIN, "--version"], capture_output=True,
                                   text=True, env=env_full, timeout=15)
                # --version 快速路径不持锁；用真实启动（无参数）触发锁冲突
                r2 = subprocess.run([EZR_BIN], input="", capture_output=True,
                                    text=True, env=env_full, timeout=15)
                assert r2.returncode != 0, "第二实例应非零退出"
                assert "ezr 已在运行" in r2.stderr, \
                    f"第二实例应提示已在运行: {r2.stderr!r}"
                app.pump(0.5)
                assert_in("下载中", app.text(), "首实例应不受影响")
            finally:
                app.graceful_quit()

    def _case_08(self):
        """QA-PC-08 下载至 30% Q→重启：断点保留、终端恢复、续传完成（AC-9）。"""
        @self.case("QA-PC-08")
        def go(env: Env):
            # 引擎侧限速：续传窗口多秒级，「下载中」徽标可被多帧捕获；
            # 1 MB/s 保证退出时任务仍在途（sidecar 未删除）
            env.write_config('[common]\nglobal_max_download_speed = "1 MiB/s"\n')
            app = EzrApp(env.home, save_dir=env.save_dir)
            add_task_via_dialog(app, env, env.fixture.url("five-m.bin"))
            self._pause_at_progress(app, min_pct=30.0)
            app.send("space")
            assert app.wait_for("下载中", 5)
            sc = os.path.join(env.save_dir, "five-m.bin.ezr")
            self._wait_sidecar(app, sc)  # 等首个周期落盘，Q 时刻断点必然在盘
            code = self._quit_and_check(app, "q")
            assert code == 0, f"Q 优雅退出码 0，得到 {code}"
            assert file_bytes(sc) is not None, "Q 后 sidecar 应保留断点"
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                assert app.wait_for("下载中", 15), "重启应续传"
                wait_file_size(os.path.join(env.save_dir, "five-m.bin"), FIVE_M,
                               90, app=app)
                assert_file_content(os.path.join(env.save_dir, "five-m.bin"), FIVE_M)
            finally:
                app.graceful_quit()

    def _case_09(self):
        """QA-PC-09 Esc 主界面无操作 + Ctrl+C 优雅退出：停传、保断点、存注册表、无花屏。

        退出语义（01-tui-display-07 v1.30 口径，操作者 20261027 裁决定稿）：
        Esc 主界面无任何动作，退出仅 Q/Ctrl+C；Ctrl+C 全局直通 = 优雅退出，
        keys.rs 同 q 置 quit，AC-9 终端哨兵照常覆盖。
        01-persistence-config-09 feature 场景已按裁决同步修订
        （Esc 主界面无动作 + Ctrl+C 优雅退出）。
        """
        @self.case("QA-PC-09")
        def go(env: Env):
            # 每轮独立子目录 + 查询参数差异化 URL：v1.46 判重同 URL 即任务身份、
            # 与目录解耦（bug27 轮），独立子目录不再避开守卫；fixture 忽略未知键；
            # 引擎侧限速保证续传窗口（同 PC-08 口径）
            for seq, key in enumerate(("esc", "ctrl_c")):
                sub = os.path.join(env.save_dir, f"k{seq}")
                env.write_config('[common]\nglobal_max_download_speed = "1 MiB/s"\n')
                app = EzrApp(env.home, save_dir=env.save_dir)
                add_task_via_dialog(app, env, env.fixture.url(f"five-m.bin?r={seq}"),
                                    save_dir=sub)
                self._pause_at_progress(app, min_pct=20.0)
                app.send("space")
                assert app.wait_for("下载中", 5)
                sc = os.path.join(sub, "five-m.bin.ezr")
                self._wait_sidecar(app, sc)  # 等首个周期落盘（同 PC-08 口径）
                if key == "esc":
                    # v1.30：Esc 主界面无操作——应用不退出、任务继续下载；
                    # 收尾改以 Q 优雅退出验证断点保留（停传、存注册表同口径）
                    app.send("esc")
                    app.pump(1.0)
                    assert app.exit_code is None,                         "Esc 不应退出应用（v1.30 主界面无操作）"
                    assert app.wait_for("下载中", 5), "Esc 后任务应继续下载"
                    code = self._quit_and_check(app, "q")
                else:
                    code = self._quit_and_check(app, key)
                assert code == 0, f"{key} 轮优雅退出码应为 0，得到 {code}"
                assert file_bytes(sc) is not None, f"{key} 后 sidecar 应保留"
                # 重启无花屏：画面正常渲染并可恢复下载（续传至完成）
                app2 = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    assert app2.wait_for("下载中", 15), f"{key} 后重启应续传"
                    text = app2.text()
                    assert_in("EZR Downloader", text, f"{key} 后重启画面应正常渲染")
                    wait_file_size(os.path.join(sub, "five-m.bin"), FIVE_M,
                                   90, app=app2)
                    assert_file_content(os.path.join(sub, "five-m.bin"), FIVE_M)
                finally:
                    app2.graceful_quit()


    def _ezr_pids(self) -> set[int]:
        """按 /proc/<pid>/exe 精确匹配 EZR_BIN 的进程集（主进程 + 哨兵子进程）。"""
        pids: set[int] = set()
        for d in os.listdir("/proc"):
            if not d.isdigit():
                continue
            try:
                if os.readlink(f"/proc/{d}/exe") == EZR_BIN:
                    pids.add(int(d))
            except OSError:
                continue
        return pids

    def _case_10(self):
        """QA-PC-10（v1.27 补行可执行化，待批② 裁决 20261116；场景 v1.3/D16）
        EZR_HOME 环境变量重定位 .ezr 目录。

        主臂：EZR_HOME 指向空目录 → 首启生成模板到 $EZR_HOME/config.toml、
        注册表与锁写入 $EZR_HOME/state/、默认 ~/.ezr 未创建；改值生效环
        （download_slots=2 → 队列栏 0/2）承载「配置读取自 $EZR_HOME/config.toml」
        行为证据。空串臂：EZR_HOME="" 回退缺省 ~/.ezr（D16 缺省口径）。
        隔离臂：A 实例运行中 B 实例（不同 EZR_HOME）可启动——各自持有
        各自的锁与注册表（单实例保护按 EZR_HOME 隔离，互不冲突）。
        """
        @self.case("QA-PC-10")
        def go(env: Env):
            ezr_home = os.path.join(env.home, "ezrhome-a")
            os.makedirs(ezr_home)
            app = EzrApp(env.home, env_extra={"EZR_HOME": ezr_home},
                         save_dir=env.save_dir)
            try:
                assert app.wait_for("EZR Downloader", 10), "EZR_HOME 启动应正常"
                assert os.path.isfile(os.path.join(ezr_home, "config.toml")), \
                    "首启应生成模板到 $EZR_HOME/config.toml（v1.4/FR-01-85）"
                add_task_via_dialog(app, env, env.fixture.url("small.bin?r=10a"))
                assert app.wait_for("已完成", 20), \
                    "任务应完成（small.bin 本地秒传；注册表随添加动作写入）"
                state = os.path.join(ezr_home, "state")
                assert os.path.isfile(os.path.join(state, "registry.json")), \
                    "注册表应写入 $EZR_HOME/state/registry.json"
                assert os.path.isfile(os.path.join(state, "ezr.lock")), \
                    "单实例锁应位于 $EZR_HOME/state/ezr.lock"
                assert not os.path.exists(os.path.join(env.home, ".ezr")), \
                    "主目录默认路径 .ezr/ 未被创建"
            finally:
                app.graceful_quit()
            cfgp = os.path.join(ezr_home, "config.toml")
            with open(cfgp, encoding="utf-8") as f:
                body = f.read()
            edited = body.replace("download_slots = 5", "download_slots = 2")
            assert edited != body, "生成的活跃模板应含 download_slots 键"
            with open(cfgp, "w", encoding="utf-8") as f:
                f.write(edited)
            app = EzrApp(env.home, env_extra={"EZR_HOME": ezr_home},
                         save_dir=env.save_dir)
            try:
                assert app.wait_for("EZR Downloader", 10), "改值重启应正常"
                assert_in("0/2", app.text(),
                          "download_slots=2 生效（配置读取自 $EZR_HOME/config.toml）")
            finally:
                app.graceful_quit()
            app = EzrApp(env.home, env_extra={"EZR_HOME": ""},
                         save_dir=env.save_dir)
            try:
                assert app.wait_for("EZR Downloader", 10), "空串臂应回退缺省"
                assert os.path.isfile(env.config_path()), \
                    "EZR_HOME 空串应回退缺省 ~/.ezr/config.toml（D16）"
            finally:
                app.graceful_quit()
            home_b = os.path.join(env.home, "ezrhome-b")
            os.makedirs(home_b)
            app_a = EzrApp(env.home, env_extra={"EZR_HOME": ezr_home},
                           save_dir=env.save_dir)
            try:
                assert app_a.wait_for("EZR Downloader", 10), "A 实例（EZR_HOME-A）"
                app_b = EzrApp(env.home, env_extra={"EZR_HOME": home_b},
                               save_dir=env.save_dir)
                try:
                    assert app_b.wait_for("EZR Downloader", 10), \
                        "B 实例（不同 EZR_HOME）应可启动（单实例锁按 EZR_HOME 隔离）"
                    assert os.path.isfile(os.path.join(home_b, "state", "ezr.lock")), \
                        "B 实例应持有自己的锁"
                finally:
                    app_b.graceful_quit()
                assert os.path.isfile(
                    os.path.join(ezr_home, "state", "ezr.lock")), \
                    "A 实例锁不受 B 启退影响"
            finally:
                app_a.graceful_quit()

    def _case_11(self):
        """QA-PC-11（v1.27 补行可执行化，待批② 裁决 20261116；场景 v1.3/FR-01-84）
        kill -9 异常终止终端自恢复。

        kill 前 TUI 运行（raw mode、鼠标捕获、bracketed paste、备用屏幕）；
        SIGKILL 主进程后哨兵子进程检测 wake 管道 EOF → 向 /dev/tty 写
        RESTORE_SEQUENCE（?1006l/?1015l/?1003l/?1002l/?1000l/?2004l/?1049l
        全关闭臂，sentinel.rs）并恢复 termios → 退出。断言面：主进程非零
        终止；恢复序列全量出现在原始输出尾流（不认 pyte 显示文本——
        序列被终端仿真消费）；cooked 回显探针（恢复后按键回显生效）；
        主进程与哨兵均退出无残留；重启正常。「Ctrl+C 产生 SIGINT」由
        哨兵 stty 全量恢复的 termios 承载（ISIG 在内；kill 后无前台进程
        组可观察 SIGINT 投递，runner 面收缩为恢复序列 + 回显证据）。
        """
        @self.case("QA-PC-11")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            assert app.wait_for("EZR Downloader", 10), "TUI 应运行"
            pids0 = self._ezr_pids()
            assert app.pid in pids0, "主进程应在位"
            assert len(pids0) >= 2, \
                f"kill 前应主进程 + 哨兵 ≥2 个 ezr 进程，实得 {pids0}"
            os.kill(app.pid, signal.SIGKILL)
            base0 = len(app.raw_text())
            deadline = time.time() + 6
            while time.time() < deadline and app.exit_code is None:
                app.pump(0.15)
            assert app.exit_code is not None and app.exit_code != 0, \
                f"SIGKILL 后主进程应非零终止，实得 {app.exit_code}"
            raw = app.raw_text()
            tail = raw[base0:]
            for seq in ("?1006l", "?1015l", "?1003l", "?1002l",
                        "?1000l", "?2004l", "?1049l"):
                assert_in(seq, tail,
                          f"哨兵应写终端恢复序列 {seq}（原始字节流，kill 后新增段）")
            for seq in ("?1000h", "?1002h", "?1003h", "?1006h", "?2004h", "?1049h"):
                assert_not_in(seq, tail,
                              f"kill 后新增尾流不得再现开启序列 {seq}（无残影回开启）")
            base = len(raw)
            os.write(app.fd, b"j")
            echoed = False
            deadline = time.time() + 2
            while time.time() < deadline:
                app.pump(0.1)
                if "j" in app.raw_text()[base:]:
                    echoed = True
                    break
            assert echoed, "cooked 回显探针：termios 恢复后按键应回显"
            deadline = time.time() + 4
            while time.time() < deadline and self._ezr_pids():
                time.sleep(0.2)
                app.pump(0.1)
            assert not self._ezr_pids(), \
                f"主进程与哨兵均应退出（无残留）：{self._ezr_pids()}"
            app.close()
            app2 = EzrApp(env.home, save_dir=env.save_dir)
            try:
                assert app2.wait_for("EZR Downloader", 10), "kill -9 后重启应正常"
            finally:
                app2.graceful_quit()

    def _case_12(self):
        """QA-PC-12（v1.27 可执行化，待批② 裁决 20261116；场景 v1.17/v1.21/v1.24）
        旧格式顶层键与旧 [[proxies]] 表按未知键忽略（UI 层观察面）。

        解析行为（旧键回退默认/新表不受干扰）由 hardening_v115.rs 集成锚
        锁死；本用例承载端到端 UI 面：旧格式启动不报错零警告零迁移 +
        全部配置项按默认值生效（槽位 5/动态分段/并发 8，v1.66 同步）+ 旧 [[proxies]]
        条目不出现在代理下拉 + 同文件追加新表头后新键生效。
        """
        @self.case("QA-PC-12")
        def go(env: Env):
            cfgp = env.config_path()
            with open(cfgp, "w", encoding="utf-8") as f:
                f.write(
                    "download_slots = 2\n"
                    "block_size_http = 4194304\n"
                    "http_concurrency = 8\n"
                    'max_speed = "1 MB/s"\n'
                    "\n"
                    "[[proxies]]\n"
                    'name = "QA12-OLD"\n'
                    'type = "http"\n'
                    'ip = "127.0.0.1"\n'
                    "port = 18801\n"
                )
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                assert app.wait_for("EZR Downloader", 10), "旧格式不阻断启动"
                assert_not_in("已忽略", app.text(),
                              "未知键静默忽略：零警告零迁移（FR-01-71）")
                assert_in("0/5", app.text(), "旧 download_slots=2 忽略 → 默认槽位 5")
                add_task_via_dialog(
                    app, env, env.fixture.url("five-m.bin?speed=900000&r=12"))
                assert app.wait_for("下载中", 8)
                assert_in("动态分段", detail_text(app),
                          "旧 block_size_http 忽略 → 动态分段默认引擎（v1.66 同步 D83）")
                # v1.62 同步 + 偏差登记（handoff 待批）：头部「并发 8」全量
                # 活跃在 5 MB 文件下不可达（动态分段斜坡 + min_split 钳制，
                # planner_hard 钉死为预期）——默认并发 8 生效改经注册表落盘
                # concurrency 核验（磁盘产物，harness 端到端口径允许）
                deadline = time.time() + 15.0
                active = False
                while time.time() < deadline:
                    app.pump(0.1)
                    if re.search(r"并发 [1-9]", app.text()):
                        active = True
                        break
                assert active, "头部应显示活跃并发（数据面）"
                reg = os.path.join(env.home, ".ezr", "state", "registry.json")
                with open(reg, encoding="utf-8") as _f:
                    _tasks = json.load(_f).get("tasks", [])
                assert _tasks and _tasks[0].get("concurrency") == 8, \
                    "旧 http_concurrency=8 忽略 → 默认并发 8（FR-05-05，注册表核验）"
                open_add_dialog_via_cmd(
                    app, env.fixture.url("small.bin?r=12b"))
                app.send(*(["tab"] * 6))
                app.send("enter")
                assert app.wait_for("选择代理", 3), "代理下拉应展开"
                text = app.text()
                assert_in("直连", text, "下拉含直连项（下拉本身工作）")
                assert_not_in("QA12-OLD", text,
                              "旧 [[proxies]] 条目不出现在代理下拉")
                app.send("esc", "esc")
                app.pump(0.3)
            finally:
                app.graceful_quit()
            with open(cfgp, "a", encoding="utf-8") as f:
                f.write("\n[common]\ndownload_slots = 3\n")
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                assert app.wait_for("EZR Downloader", 10), "追加后重启应正常"
                assert_not_in("已忽略", app.text(), "新旧混合零警告")
                # v1.62 同步注记：重启时未完成任务自动续传占槽（恢复语义），
                # 「0/3」首帧可能为 1/3——download_slots=3 生效由「/3」承载，
                # 「0/」等任务完成后槽位释放，用有界轮询窗口
                deadline = time.time() + 25.0
                saw_3 = False
                freed = False
                while time.time() < deadline:
                    app.pump(0.3)
                    t = app.text()
                    m = re.search(r"下载槽位 (\d+)/3", t)
                    if m:
                        saw_3 = True
                        if m.group(1) == "0":
                            freed = True
                            break
                assert saw_3, "追加 [common] download_slots=3 应生效（/3）"
                assert freed, \
                    "同文件追加新表头后 download_slots=3 生效且任务完成后槽位释放（0/3）"
            finally:
                app.graceful_quit()

    def _case_13(self):
        """QA-PC-13（v1.18 新增，v1.29 键集补齐 45 键）全量 45 键合法非默认值生效冒烟（D62③）。

        零警告 + 可观察键逐项生效（download_dir 预填/落盘、download_slots、min_split_kib
        （v1.66 同步 D97①：block_size_http/throttle_burst_secs/throttle_sleep_ms/
        dns_race_grace_ms 四退役键移出键集，41 → 37 键）、
        http_concurrency 回填、global_max_download_speed、task_max_download_speed/
        task_max_upload_speed 对话框限速预填）+ BT 键预填生效（bt_concurrency、trackers 单键
        ——v1.21：http/udp_trackers 退役不并入，v1.26 判据改标对齐）+ 下载完成产物完整。
        v1.26 键集补齐（规程/feature v1.26，操作者批准 B 案，QA 同步轮 20261116）：[common]
        补 global_max_upload_speed / task_max_download_speed / task_max_upload_speed，[bt]
        补 listen_port（空闲端口探针选值防占用回退警告），退役键 seed_duration_secs 残留改
        default_seed_duration_m = 25；peer_connection_protocol 改写单值臂 ["webrtc"]（原写
        模板默认值 ["tcp","webrtc"] 违反非默认口径，合法单值以单测 peer_connection_protocol_
        validation 为锚）；listen_port 生效断言由 fixture announce port 观察
        承载、default_seed_duration_m 生效断言由引擎级承载（规程通过准则调优键同款）。
        v1.27 补 BT 下载流程（观察项收口，操作者裁决 20261116）：复用
        suite_modify_bt tracker driver 基建（_Tracker/LtPeer/mktorrent）——真实
        tracker 进 cfg trackers 首位（预填断言不变），BT 对话框确认下载 → 从
        seeder 完成四文件字节级校验 + 自动做种态 + tracker 日志 announce port
        = listen_port 断言（规程判据「fixture announce port 可观察」字面承载）。
        改判披露：peer_connection_protocol 非默认单值臂由 ["webrtc"] 改
        ["tcp"]——合法单值（白名单内）且非默认（≠ 模板默认双值）；WebRTC
        单值臂下 ezr 无跨协议回退，无法与 libtorrent seeder（TCP only）建立
        连接，BT 下载流程不可达成；判据「[bt] 其余键 = 下载做种全程无错误」
        在 TCP 臂下达成。
        v1.29 键集补齐（QA 销项轮 20261220，销收口三轮登记待办「runner _case_13
        键集补齐 +8 键」）：[bt] 补发现四键 use_dht/use_pex/use_lsd = false（默认
        true）+ dht_entries 单条目 "router.bittorrent.com:6881"（默认 = qBt 5.3.1
        三节点集，单条目即非默认；host:port 合法形态以 config.rs dht_entries_val
        校验为锚）+ 回补四键 super_seeding/anonymous_mode/upnp/natpmp = true
        （默认 false）。anonymous_mode=true 与 upnp/natpmp=true 并存自洽：
        FR-02-41 匿名模式同与门在 BtTunables 构建处关断 DHT/LSD/PEX/UPnP/
        NAT-PMP（写值合法性与非默认性不受生效门控影响，判据「[bt] 其余键 =
        下载做种全程无错误」同臂承载）；键数 37 → 45（[bt] 23 → 31，对齐
        features/01-config-template v1.69 钦定 45 键口径）。
        """
        @self.case("QA-PC-13")
        def go(env: Env):
            cfg_dir = os.path.join(env.home, "qa13-dl")
            listen_port = _free_listen_port()
            tr_port = self._next_port()
            seed_port = self._next_port()
            tracker_log = os.path.join(env.fixture_root, "qa13-tracker.jsonl")
            tracker = _Tracker(tr_port, tracker_log)
            seeder = None
            try:
                assert tracker.wait_ready(), "qa13 tracker 就绪超时"
                pay = _make_payload(env.fixture_root)
                torrent = _make_torrent(
                    pay, f"http://127.0.0.1:{tr_port}/announce")
                seeder = LtPeer("seeder13", seed_port, torrent, pay)
                assert seeder.wait_total_done(4 * FSIZE, 25), "seeder13 校验超时"
            except Exception:
                if seeder is not None:
                    seeder.shutdown()
                tracker.stop()
                raise
            cfg = (
                "[common]\n"
                f'download_dir = "{cfg_dir}"\n'
                "download_slots = 3\n"
                'global_max_download_speed = "2 MiB/s"\n'
                'global_max_upload_speed = "1 MiB/s"\n'
                'task_max_download_speed = "512 KiB/s"\n'
                'task_max_upload_speed = "256 KiB/s"\n'
                "\n"
                '[[common.proxy]]\n'
                'name = "QA13-HTTP"\n'
                'type = "http"\n'
                'ip = "127.0.0.1"\n'
                "port = 18801\n"
                "\n"
                '[[common.proxy]]\n'
                'name = "QA13-SOCKS5"\n'
                'type = "socks5"\n'
                'ip = "127.0.0.2"\n'
                "port = 11802\n"
                'username = "qa13"\n'
                'password = "secret"\n'
                "\n"
                "[http]\n"
                "min_split_kib = 512\n"
                "http_concurrency = 6\n"
                "max_retries = 7\n"
                "auto_retry = false\n"
                "backoff_initial = 4.5\n"
                "backoff_cap = 40.0\n"
                "progress_tick_ms = 120\n"
                "sidecar_flush_secs = 3\n"
                "\n"
                "[bt]\n"
                f'trackers = ["http://127.0.0.1:{tr_port}/announce", "http://cfg13a/ann", '
                '"http://cfg13b/ann", "udp://cfg13u:6969/ann"]\n'
                "use_dht = false\n"
                "use_pex = false\n"
                "use_lsd = false\n"
                'dht_entries = ["router.bittorrent.com:6881"]\n'
                'peer_connection_protocol = ["tcp"]\n'
                "bt_concurrency = 61\n"
                "peer_pipeline = 32\n"
                "upload_slots = 5\n"
                "upload_read_concurrency = 96\n"
                "idle_eviction_secs = 45\n"
                "connect_timeout_secs = 4\n"
                "handshake_timeout_secs = 11\n"
                "request_timeout_secs = 18\n"
                "requests_per_piece = 5\n"
                "rechoke_interval_secs = 9\n"
                "optimistic_interval_secs = 25\n"
                "progress_emit_min_interval_ms = 240\n"
                "tracker_numwant = 150\n"
                "peer_retry_base_secs = 6\n"
                "peer_retry_cap_secs = 100\n"
                "tracker_backoff_start_secs = 7\n"
                "tracker_backoff_cap_secs = 50\n"
                "udp_base_timeout_secs = 12\n"
                "udp_retries = 2\n"
                f"listen_port = {listen_port}\n"
                "default_seed_duration_m = 25\n"
                "super_seeding = true\n"
                "anonymous_mode = true\n"
                "upnp = true\n"
                "natpmp = true\n"
            )
            env.write_config(cfg)
            app = EzrApp(env.home, save_dir=None)
            try:
                # 全量合法值 → 零警告（toast 3s 窗内断言）
                assert app.wait_for("EZR Downloader", 10), "应正常启动"
                assert_not_in("已忽略", app.text(),
                              "全量合法配置不得出现任何忽略类警告")
                # download_dir 预填 + http_concurrency 回填 + 下载落盘
                open_add_dialog_via_cmd(app, env.fixture.url("small.bin"))
                app.send("tab")
                # 字段超宽左截断显示（…+尾部）：按尾部可见段断言
                assert_in(cfg_dir[-16:], app.text(),
                          "保存目录字段应预填配置 download_dir（D62②，字段超宽左截断按尾部断言）")
                assert_in("6", app.text(), "并发应自动回填 http_concurrency=6")
                assert re.search(r"下载限速\s*>\s*512 KiB/s\b", app.text()), \
                    "下载限速应预填 config task_max_download_speed（v1.26 键集补齐）"
                app.send("enter")
                assert app.wait_for("（无校验）", 60), "small.bin 应下载完成"
                assert file_bytes(os.path.join(cfg_dir, "small.bin")) is not None, \
                    "下载应落配置 download_dir（预填链生效）"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise
            # BT 键生效 + BT 下载流程（v1.27 补，观察项收口）：BT 对话框预填
            # （bt_concurrency=61 + trackers 合并 + 目录预填）→ 确认下载 →
            # seeder 完成四文件字节级校验 + 自动做种 + announce port 断言。
            # 视口 rows=50：文件勾选修订轮后对话框含选择文件树，rows=34 下 trackers
            # 盒（7 行）在视口外被裁剪；高视口仍是纯用户界面层观察。
            app = EzrApp(env.home, save_dir=None, rows=50)
            try:
                app.send("a")
                assert app.wait_for("请输入命令或链接", 5), "命令窗口应打开"
                app.type_text(torrent)
                app.send("enter")
                assert app.wait_for("添加任务：BT", 5), "应分流打开 BT 对话框"
                assert_in("61", app.text(), "并发应预填 [bt] bt_concurrency=61")
                assert re.search(r"下载限速\s*>\s*512 KiB/s\b", app.text()), \
                    "BT 对话框下载限速应预填 task_max_download_speed（v1.26 键集补齐）"
                assert re.search(r"上传限速\s*>\s*256 KiB/s\b", app.text()), \
                    "BT 对话框上传限速应预填 task_max_upload_speed（v1.26 键集补齐）"
                # trackers 预填断言走原始字节流：break_links 给 http(s):// 插入的
                # VS15 使 pyte 把同 chunk 余下绘制丢弃（harness.raw_text 口径）
                raw = app.raw_text()
                assert_in(f"http://127.0.0.1:{tr_port}/announce", raw,
                          "trackers 应预填种子 announce（配置 trackers 与种子 announce 合并）")
                assert_in("http://cfg13a/ann", raw,
                          "trackers 应预填 [bt] trackers 键值（v1.21 单键口径，原始字节流）")
                assert_in("udp://cfg13u:6969/ann", raw,
                          "trackers 应预填 udp 条目（udp 须带端口，实现/单测/属性测试三方口径）")
                assert_in(cfg_dir[-16:], app.text(),
                          "保存到应预填配置 download_dir（D48，字段超宽左截断按尾部断言）")
                _tab_to_button(app, "立即下载")
                app.send("enter")
                assert app.wait_for("已添加任务", 6), "确认应创建 BT 任务"
                src = lambda n: os.path.join(pay, "root", n)

                def bt_done() -> bool:
                    for n in FILES:
                        disk = _disk_file(cfg_dir, n)
                        if disk is None:
                            return False
                        if open(disk, "rb").read() != open(src(n), "rb").read():
                            return False
                    return True

                deadline = time.time() + 90
                ok = False
                while time.time() < deadline:
                    if bt_done():
                        ok = True
                        break
                    app.pump(0.4)
                assert ok, (
                    "BT 下载应在 90s 内完成且四文件字节级完整"
                    "（全量配置下核心链路不致病；v1.27 补 BT 下载流程）")
                assert _cycle_to_visible(app, "做种", 20), \
                    "下载完成应自动做种（D45）；default_seed_duration_m=25 生效由引擎级承载"
            finally:
                app.graceful_quit()
                if seeder is not None:
                    seeder.shutdown()
                tracker.stop()
            rows = _read_driver_announces(tracker_log, listen_port)
            assert rows, (
                f"tracker 日志应含 ezr 以 listen_port={listen_port} 的 announce"
                "（listen_port 生效断言，fixture announce port 可观察，v1.27）")

    def _case_14(self):
        """QA-PC-14（v1.19 新增，D63②）活跃模板起步改值生效链。

        首启生成 v1.13 活跃模板 → 直接改 bt_concurrency=10 / http_concurrency=3 /
        download_slots=2 / download_dir → 重启 → 槽位 2 生效 + BT 对话框并发预填 10
        （修 bug：改值后仍显示默认）+ HTTP 对话框并发 3 与目录预填。
        v1.29 同步（QA 销项轮 20261220）：bt_concurrency 断言/替换由字面 "20" 改活跃
        行正则锚（模板默认已随 FR-02-25 v1.22 20→64，字面锚属 runner 同步欠账——
        正则锚只锁「活跃键值行在位 + 改值生效」语义，不再耦合模板默认值）。
        """
        @self.case("QA-PC-14")
        def go(env: Env):
            dl_dir = os.path.join(env.home, "qa14-dl")
            app = EzrApp(env.home, save_dir=None)
            try:
                assert app.wait_for("EZR Downloader", 10), "首启应生成模板"
                cfgp = env.config_path()
                assert os.path.exists(cfgp), "v1.13 活跃模板应已生成"
                with open(cfgp, encoding="utf-8") as f:
                    body = f.read()
                assert re.search(r"(?m)^bt_concurrency = \d+$", body), \
                    "活跃键值行应在位（bt_concurrency）"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise
            edited = (
                re.sub(r"(?m)^bt_concurrency = \d+$", "bt_concurrency = 10", body)
                .replace("http_concurrency = 8", "http_concurrency = 3")
                .replace("download_slots = 5", "download_slots = 2")
                .replace('download_dir = ""', f'download_dir = "{dl_dir}"')
            )
            assert edited != body, "活跃模板应含全部待改键"
            with open(cfgp, "w", encoding="utf-8") as f:
                f.write(edited)
            app = EzrApp(env.home, save_dir=None)
            try:
                assert app.wait_for("EZR Downloader", 10), "重启应正常启动"
                assert_not_in("已忽略", app.text(), "合法改值零警告")
                assert_in("0/2", app.text(),
                          "下载槽位应显示 0/2（download_slots=2 生效）")
                open_add_dialog_via_cmd(app, env.fixture.url("small.bin"))
                app.send("tab")
                assert_in(dl_dir[-16:], app.text(),
                          "保存目录应预填改值 download_dir（字段超宽按尾部断言）")
                assert_in("3", app.text(), "并发应回填 http_concurrency=3")
                app.send("esc")
                app.pump(0.3)
            except Exception:
                app.graceful_quit()
                raise
            # BT 对话框并发预填 = 10（操作者 bug14 复现路径的证据环）
            app.send("a")
            assert app.wait_for("请输入命令或链接", 5), "命令窗口应打开"
            tdir = os.path.join(env.home, "qa14-torrents")
            os.makedirs(tdir, exist_ok=True)
            tpath = os.path.join(tdir, "qa14.torrent")
            with open(tpath, "wb") as f:
                f.write(_mini_torrent("qa14"))
            app.type_text(tpath)
            app.send("enter")
            assert app.wait_for("添加任务：BT", 5), "应分流打开 BT 对话框"
            screen = app.text()
            assert_in("10", screen, "BT 并发应预填改值 bt_concurrency=10（D63②）")
            row = next((l for l in screen.split("\n") if "并发" in l and "10" in l), "")
            assert row, "并发字段行应含预填值 10: " + repr(
                [l for l in screen.split("\n") if "并发" in l])
            app.send("esc")
            app.pump(0.3)
            app.graceful_quit()

    @staticmethod
    def _tw_sticky_rows(app: EzrApp) -> "list[str]":
        """打开 trackers 窗口并返回内容区非空文本行（含 sticky 三行与 tracker 行）。"""
        app.send("t")
        assert app.wait_for(" Trackers ", 5), "t 应打开 trackers 窗口"
        ty = app.find_row(" Trackers ")
        assert ty is not None, "trackers 窗口标题应在位"
        l = next(x for x in range(app.screen.columns) if _cell(app, ty, x) == "╭")
        r = next(x for x in range(l + 1, app.screen.columns) if _cell(app, ty, x) == "╮")
        by = next(y for y in range(ty + 1, app.screen.lines)
                  if _cell(app, y, l) == "╰")
        rows = []
        for y in range(ty + 1, by):
            s = _row_text(app, y, l + 3, r - 2).strip()
            if s:
                rows.append(s)
        app.send("esc")
        app.pump(0.3)
        return rows

    def _case_15(self):
        """QA-PC-15（期号 03 新增，FR-03-11/D131）发现四键严格校验与生效四组冒烟。

        ①四键全缺省 → 默认 true 全生效（sticky 三行全「工作中」）；
        ②三 bool 全 false + dht_entries 缺省 → 三行全「停用」；
        ③dht_entries 双重复条目 → 拒绝启动（FR-02-35；specifier 20261221 互斥裁决落定，
        原「去重后单条目引导（恰 1 帧 ping）」判词随裁决退役）；
        ④dht_entries = [] → 启动成功零警告、仅监听被动接入（DHT 行非停用）。
        每轮独立 HOME 写 config → 启动 → 加 BT 任务 → 开窗观察 → Ctrl+R 翻转
        use_dht → 重启后翻转生效。
        C 类需重启语义双层观察口径（实现事实为锚，QA 20261221 轮实证）：
        sticky 行 = 配置镜像显示（reload 后即时反映翻转值，popups.rs 读
        app.cfg）；引擎门 = 任务启动快照（BtTunables，engine/mod.rs 门控读于
        引擎 start）——引擎层不热停/不热启由 node 流量观察承载：② 翻转臂
        补 dht_entries 指向本地 node（配置合法；dht_entries 亦 C 类），reload
        后运行中引擎零帧（无热启）、重启后恰 1 帧 find_node（单条目引导；
        bootstrap = find_node + tick 表校验 ping，dht.rs 实现事实）。
        ③ 重复条目臂按实现口径断言拒绝启动（FR-02-35；与 QA-PC-04 行集/
        config.rs dht_entries_val 单测/模板注释「非法元素或重复项拒绝启动」
        四方一致）——规程与 feature 的「启动成功、字符串精确去重」臂与
        FR-02-35 互斥（其引用的 tracker 池同为拒绝语义），互斥条款
        specifier 20261221 裁决落定：操作者钦定「规格随实现：拒绝启动」，
        D126/feature 场景 15/规程行三层同步修订，产品源码零改动，
        runner 断言不变。
        期号 03 规程注记「runner 同步归下一 coder/QA 轮」欠账由本轮（QA
        20261221）补齐；MiniDhtNode 每轮独立实例先于被测进程就位。
        """
        @self.case("QA-PC-15")
        def go(env: Env):
            dht_port = self._next_port()
            for round_no, label, bt_body in [
                (1, "①四键全缺省", ""),
                (2, "②三bool全false",
                 "use_dht = false\nuse_pex = false\nuse_lsd = false\n"),
                (3, "③dht_entries双重复",
                 f'dht_entries = ["127.0.0.1:{dht_port}", '
                 f'"127.0.0.1:{dht_port}"]\n'),
                (4, "④dht_entries空数组", "dht_entries = []\n"),
            ]:
                node = MiniDhtNode(dht_port)
                try:
                    self._pc15_round(env, round_no, label, bt_body, node)
                finally:
                    node.stop()

    def _pc15_round(self, env: Env, round_no: int, label: str, bt_body: str,
                    node: MiniDhtNode) -> None:
        home = os.path.join(env.home, f"qa15-r{round_no}")
        os.makedirs(os.path.join(home, ".ezr"), exist_ok=True)
        cfg = os.path.join(home, ".ezr", "config.toml")
        body = '[common]\ndownload_dir = "' + os.path.join(home, "dl") + '"\n'
        if bt_body:
            body += "\n[bt]\n" + bt_body
        with open(cfg, "w", encoding="utf-8") as f:
            f.write(body)
        if round_no == 3:
            before = open(cfg, "rb").read()
            app = EzrApp(home, save_dir=None)
            try:
                deadline = time.time() + 8
                while app.exit_code is None and time.time() < deadline:
                    app.pump(0.2)
                assert app.exit_code is not None, \
                    f"{label} 重复条目应拒绝启动（8s 内退出，FR-02-35）"
                assert app.exit_code != 0, \
                    f"{label} 退出码应非零，实得 {app.exit_code}"
                flat = "".join(app.text()[-2000:].split("\n"))
                assert_in("bt.dht_entries", flat,
                          f"{label} 报错应含键点路径: {flat[-200:]!r}")
                assert_in("重复", flat,
                          f"{label} 报错应含重复项说明: {flat[-200:]!r}")
                after = open(cfg, "rb").read()
                assert after == before, f"{label} 配置文件应字节级不变"
            finally:
                if app.exit_code is None:
                    app.graceful_quit()
            return
        tdir = os.path.join(home, "torrents")
        os.makedirs(tdir, exist_ok=True)
        tpath = os.path.join(tdir, f"qa15-{round_no}.torrent")
        with open(tpath, "wb") as f:
            f.write(_mini_torrent(f"qa15-{round_no}"))
        if round_no == 1:
            flipped = body + "\n[bt]\nuse_dht = false\n"
        elif round_no == 2:
            flipped = (body.replace("use_dht = false", "use_dht = true")
                       + f'dht_entries = ["127.0.0.1:{node.port}"]\n')
        else:
            flipped = body + "use_dht = false\n"
        assert flipped != body, f"{label} 翻转写盘应产生变更"
        app = EzrApp(home, save_dir=None)
        try:
            assert app.wait_for("下载槽位", 10), f"{label} 启动就绪"
            if round_no in (1, 4):
                assert_not_in("⚠", app.text(), f"{label} 合法配置零警告")
            app.send("a")
            assert app.wait_for("请输入命令或链接", 5)
            app.type_text(tpath)
            app.send("enter")
            assert app.wait_for("添加任务：BT", 5)
            _tab_to_button(app, "立即下载")
            app.send("enter")
            assert app.wait_for("已添加任务", 6)
            app.pump(1.0)
            rows = self._tw_sticky_rows(app)
            dht = next((r for r in rows if "[DHT]" in r), "")
            pex = next((r for r in rows if "[PeX]" in r), "")
            lsd = next((r for r in rows if "[LSD]" in r), "")
            assert dht and pex and lsd, \
                f"{label} sticky 三行应在位: {rows!r}"
            if round_no == 1:
                assert all("工作中" in r for r in (dht, pex, lsd)), \
                    f"{label} 默认 true 三行应全工作中: {[dht, pex, lsd]!r}"
            elif round_no == 2:
                assert all("停用" in r for r in (dht, pex, lsd)), \
                    f"{label} 三 bool false 三行应全停用: {[dht, pex, lsd]!r}"
            else:
                assert dht and "停用" not in dht, \
                    (f"{label} 空数组仅监听被动接入（DHT 行非停用）: {dht!r}，"
                     f"rows={rows!r}")
            with open(cfg, "w", encoding="utf-8") as f:
                f.write(flipped)
            app.send(CTRL_R)
            assert app.wait_for(TOAST_OK, 5), f"{label} 热加载成功 toast"
            app.pump(0.6)
            rows2 = self._tw_sticky_rows(app)
            dht2 = next((r for r in rows2 if "[DHT]" in r), "")
            assert dht2, f"{label} 热加载后 sticky 三行应在位: {rows2!r}"
            if round_no == 2:
                assert "工作中" in dht2, \
                    (f"{label} sticky 行为配置镜像：reload 后应即时反映翻转值 "
                     f"true（工作中）: {dht2!r}")
                pings2 = list(node.log)
                assert not pings2, \
                    (f"{label} C 类无热启：reload 后运行中引擎不得发起任何 DHT "
                     f"引导帧（实测 {len(pings2)} 帧，node.log={node.log!r}）")
            else:
                assert "停用" in dht2, \
                    (f"{label} sticky 行为配置镜像：reload 后应即时反映翻转值 "
                     f"false（停用）: {dht2!r}")
        finally:
            app.graceful_quit()
        app2 = EzrApp(home, save_dir=None)
        try:
            assert app2.wait_for("下载槽位", 10), f"{label} 重启就绪"
            app2.pump(0.5)
            rows3 = self._tw_sticky_rows(app2)
            dht3 = next((r for r in rows3 if "[DHT]" in r), "")
            assert dht3, f"{label} 重启后 sticky 三行应在位: {rows3!r}"
            if round_no == 2:
                assert "工作中" in dht3, \
                    f"{label} 重启后翻转生效（true → 工作中）: {dht3!r}"
                deadline = time.time() + 8
                while time.time() < deadline and not node.log:
                    app2.pump(0.3)
                app2.pump(2.0)
                finds3 = [e for e in node.log if e[1] == "find_node"]
                assert len(finds3) == 1, \
                    (f"{label} 重启后新引擎应按单条目引导恰 1 帧 find_node"
                     f"（实测 {len(finds3)} 帧，node.log={node.log!r}）")
            else:
                assert "停用" in dht3, \
                    f"{label} 重启后翻转生效（false → 停用）: {dht3!r}"
        finally:
            app2.graceful_quit()



if __name__ == "__main__":
    suite = PersistenceConfigSuite()
    results = suite.run()
    p, f, s = suite.summary()
    print(f"== {suite.name}: P={p} F={f} S={s} ==")
    for r in results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note}")
    raise SystemExit(1 if f else 0)
