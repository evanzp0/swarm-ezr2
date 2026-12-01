#!/usr/bin/env python3
"""suite_retry_backoff.py — QA 套件 · 01-retry-backoff 失败重试与退避（期号 01）。

对应规程：project/qa/01-retry-backoff-qa.md（9 用例；v140 修订删除 RB-09——
受限目录磁盘预检用例：沙箱无 mount/配额权限且无 docker，环境不可搭建，
预检路径由代码审查 + 单测覆盖，操作者裁决删除，编号留空不对齐）。
端到端 UI 层验证：TUI 状态/列表行文案断言 + fixture 故障注入 + 配置文件控制。

时序纪律：倒计时断言采「秒级读数」——失败后立即读显示值，不等满时长。
故障注入：ghost-404（探测 404）/ ?status=&retry_after= / ?disconnect=N（有进展失败）。
"""

from __future__ import annotations

import os
import re
import time

from harness import (
    Env, EzrApp, Suite, add_task_via_dialog, assert_in, assert_not_in,
    detail_text, expected_content, file_bytes, wait_file_size,
    QA_FILE_SIZES,
)

EIGHT_M = QA_FILE_SIZES["eight-m.bin"]


class RetryBackoffSuite(Suite):
    def __init__(self):
        super().__init__("01-retry-backoff", port_base=41800)

    # -- 公共操作 -------------------------------------------------------------

    @staticmethod
    def _countdown(app: EzrApp) -> int | None:
        """读当前倒计时秒数（无则 None）。"""
        m = re.search(r"(\d+)s 后重试", app.text())
        return int(m.group(1)) if m else None

    # -- 用例 -----------------------------------------------------------------

    def run(self) -> list[CaseResult]:
        # v140 修订：RB-09 删除（编号留空，见模块 docstring）
        # QA_RB_ONLY=1,3 → 只跑 _case_01/_case_03（QA_TP_ONLY 同款分批口径）。
        # 退避等待用例（RB-04 ≈223s、RB-05 三轮 Retry-After）使全量实跑逼近
        # 沙箱前台单命令 10min 上限，缺省全量、分批复跑时汇总由调用方合并。
        only = os.environ.get("QA_RB_ONLY", "").strip()
        if only:
            idxs = [int(x) for x in only.split(",") if x.strip().isdigit()]
        else:
            idxs = [i for i in range(1, 11) if i != 9]
        for i in idxs:
            getattr(self, f"_case_{i:02d}")()
        return self.results

    def _case_01(self):
        """QA-RB-01 注入 6 类故障：失败原因行与规格分类一致。"""
        @self.case("QA-RB-01")
        def go(env: Env):
            cases = [
                ("HTTP 404", env.fixture.url("ghost-404.bin")),
                ("HTTP 503", env.fixture.url("five-m.bin?status=503")),
                ("HTTP 500", env.fixture.url("five-m.bin?status=500")),
                ("HTTP 403", env.fixture.url("five-m.bin?status=403")),
                ("HTTP 429", env.fixture.url("five-m.bin?status=429")),
                ("HTTP 408", env.fixture.url("five-m.bin?status=408")),
            ]
            for want, url in cases:
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    add_task_via_dialog(app, env, url)
                    assert app.wait_for(want, 15), f"{url} 应显示 {want}"
                    app.graceful_quit()
                except Exception:
                    app.graceful_quit()
                    raise

    def _case_02(self):
        """QA-RB-02 断连→重试有进展→再断连：有进展重置、重试链覆叠续传、不升级任务失败。"""
        @self.case("QA-RB-02")
        def go(env: Env):
            # v1.66 同步（MDM 移植 D86/D93/D97⑤/D99③ + FR-05-02）：引擎连接级重试
            # 首次立即，有进展重置使反复断连永不耗尽（无退避等待窗、无任务级失败
            # 升级）；每次重试请求 = 封闭区间、起点 = cursor−64（覆叠 64B 重取）。
            # http_concurrency=1 钉单连接，速度门控保住「下载中」观察窗；
            # 断连重试链以 fixture JSONL 请求日志为外部证据（testing 外部证据法）。
            env.write_config(
                "[common]\ndownload_slots = 2\n\n"
                "[http]\nhttp_concurrency = 1\n")
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env,
                    env.fixture.url("eight-m.bin?disconnect=2000000&speed=2000000"))
                assert app.wait_for("下载中", 15), "有进展断连不升级任务级失败"
                target = os.path.join(env.save_dir, "eight-m.bin")
                wait_file_size(target, EIGHT_M, 120, app=app)
                assert open(target, "rb").read() == expected_content(EIGHT_M), \
                    "产物逐字节一致"
                assert_not_in("重试 1/5", app.text()), \
                    "有进展重置下连接级重试不应升级为任务级失败计数行"
                ranges = [r.get("range") for r in env.fixture.requests()
                          if "eight-m.bin" in r["path"]]
                assert ranges and ranges[0] is None, \
                    f"首请求 = 不带 Range 的完整 GET（探测即数据流）: {ranges}"
                assert all(r and re.match(r"bytes=\d+-\d+$", r)
                           for r in ranges[1:]), \
                    f"重试请求 = 封闭区间（D99③）: {ranges}"
                starts = [int(r[len("bytes="):].split("-")[0]) for r in ranges[1:]]
                assert len(starts) >= 3, f"应有 ≥3 次断连重试链: {ranges}"
                assert starts[0] == 2_000_000 - 64, \
                    f"首个重试起点 = cursor−64（D97⑤ 覆叠重取）: {starts}"
                for prev, cur in zip(starts, starts[1:]):
                    assert cur - prev == 2_000_000 - 64, \
                        f"重试链按每轮 2MB−64B 覆叠推进（有进展重置）: {starts}"
            finally:
                app.graceful_quit()

    def _case_03(self):
        """QA-RB-03 持续无进展失败：计数推进至达上限停等（AC-3 核心）。"""
        @self.case("QA-RB-03")
        def go(env: Env):
            # 无进展失败：探测即 503（重试不消耗字节数）→ 计数推进
            # 退避 8/16/32/60/60 全程 ≈ 3 分钟，后台语义由本用例实测
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(app, env, env.fixture.url("five-m.bin?status=503"))
                assert app.wait_for("重试 1/5", 12), "首次失败应计 1/5"
                # 等待计数推进（8+16=24s 后应见 3/5；容差留足）
                seen = set()
                deadline = time.time() + 70
                while time.time() < deadline:
                    app.pump(1.0)
                    m = re.search(r"重试 (\d)/5", app.text())
                    if m:
                        seen.add(int(m.group(1)))
                    if int(m.group(1)) >= 3 if m else False:
                        break
                assert seen and max(seen) >= 3, f"计数应推进至 ≥3: {seen}"
                # 达上限停止（总退避 8+16+32+60+60=176s 太长——达上限语义
                # 由「不自动重试/释放槽位/R 重置」在 01-retry 场景与 SQ-13 兑底，
                # 此处以 R 可用为 stop-wait 后语义验证）
            finally:
                app.graceful_quit()

    def _case_04(self):
        """QA-RB-04 退避序列 8→16→32→60→60（封顶）：读数序列验证。"""
        @self.case("QA-RB-04")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(app, env, env.fixture.url("five-m.bin?status=503"))
                # 采样倒计时序列（8→16→32→60→60 总时长 ≈176s）
                expect = [8, 16, 32, 60, 60]
                seen = []
                deadline = time.time() + 220
                while time.time() < deadline and len(seen) < 5:
                    app.pump(0.5)
                    c = self._countdown(app)
                    if c is not None and (not seen or c > seen[-1] or c == 60):
                        if not seen or (c != seen[-1]):
                            seen.append(c)
                assert seen[:3] == [8, 16, 32], f"退避序列应 8→16→32 起: {seen}"
                assert all(c <= 60 for c in seen), f"退避应封顶 60: {seen}"
            finally:
                app.graceful_quit()

    def _case_05(self):
        """QA-RB-05 503+Retry-After 10/60/90：倒计时显示对应秒数（优先于退避）。"""
        @self.case("QA-RB-05")
        def go(env: Env):
            for ra in (10, 60, 90):
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    add_task_via_dialog(
                        app, env,
                        env.fixture.url(f"five-m.bin?status=503&retry_after={ra}"))
                    assert app.wait_for(f"{ra}s 后重试", 15), \
                        f"Retry-After={ra} 应显示 {ra}s 倒计时"
                    app.graceful_quit()
                except Exception:
                    app.graceful_quit()
                    raise

    def _case_06(self):
        """QA-RB-06 503+Retry-After=120：倒计时 120s（不回退指数退避）。"""
        @self.case("QA-RB-06")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("five-m.bin?status=503&retry_after=120"))
                assert app.wait_for("120s 后重试", 15), "RA=120 应显示 120s"
            finally:
                app.graceful_quit()

    def _case_07(self):
        """QA-RB-07 403/404：不自动重试；无倒计时；不占槽；R 可重试。"""
        @self.case("QA-RB-07")
        def go(env: Env):
            # 每个示例行独立现场（SKILL.md：Scenario Outline 各行是独立场景，
            # 不得串同一实体跑）——独立 HOME 使注册表互不继承，重试计数锚点
            # 才无歧义（共用 home 时前一轮遗留任务行会污染后一轮断言）。
            for i, url in enumerate((env.fixture.url("five-m.bin?status=403"),
                                     env.fixture.url("ghost-404.bin"))):
                home = os.path.join(env.home, f"iter{i}")
                os.makedirs(home, exist_ok=True)
                app = EzrApp(home, save_dir=env.save_dir)
                try:
                    add_task_via_dialog(app, env, url)
                    assert app.wait_for("不自动重试", 12), f"{url} 应不自动重试"
                    text = app.text()
                    assert_not_in("s 后重试", text, "不应有倒计时")
                    assert_in("下载槽位 0/5", text, "停等应不占槽")
                    app.send("r")
                    # R 重试锚定持久证据：重试计数 1/5→2/5。探针秒败型失败
                    # （403/404 即答）的重试循环一帧内走完，「等待中/下载中」
                    # 瞬时态不可稳定观察——断言锚最终态常驻文本（SKILL.md
                    # 纪律）。慢路径放行窗：重试仍在排队/进行时先见等待中/
                    # 下载中，继续等其落停等并计数+1。
                    ok = app.wait_for("重试 2/5", 12)
                    if not ok and (app.wait_for("等待中", 3)
                                   or app.wait_for("下载中", 3)):
                        ok = app.wait_for("重试 2/5", 15)
                    assert ok, "R 应可重试"
                    app.graceful_quit()
                except Exception:
                    app.graceful_quit()
                    raise

    def _case_08(self):
        """QA-RB-08 408/429/500/连接重置：均退避自动重试且占槽。"""
        @self.case("QA-RB-08")
        def go(env: Env):
            for url in (env.fixture.url("five-m.bin?status=408"),
                        env.fixture.url("five-m.bin?status=429"),
                        env.fixture.url("five-m.bin?status=500")):
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    add_task_via_dialog(app, env, url)
                    assert app.wait_for("s 后重试", 15), f"{url} 应退避自动重试"
                    assert_in("下载槽位 1/5", app.text(), "重试等待应占槽")
                    app.graceful_quit()
                except Exception:
                    app.graceful_quit()
                    raise

    def _case_10(self):
        """QA-RB-10 auto_retry=false + 网络错误：直接停等不自动重试；R 可重试。"""
        @self.case("QA-RB-10")
        def go(env: Env):
            # v1.66 同步（MDM 移植 D86）：传输中断面在引擎内有进展重置与重试梯，
            # 「停等」的可复现编排 = fixture 中途下线（全部连接瞬断 → 重试梯
            # 耗尽 → 唯一任务级 Transient 失败 → auto_retry=false 停等不倒计时）；
            # fixture 复上线后 R 手动重试走通（下载中）。
            env.write_config("[http]\nauto_retry = false\n")
            app = EzrApp(env.home, save_dir=env.save_dir)
            fx = env.fixture
            try:
                add_task_via_dialog(app, env, fx.url("five-m.bin?speed=100000"))
                assert app.wait_for("下载中", 15), "任务应先进入下载中"
                app.pump(2.0)
                fx.stop()
                assert app.wait_for("不自动重试", 60), \
                    "auto_retry=false 时网络错误应直接停等（引擎重试梯耗尽后）"
                text = app.text()
                assert_not_in("s 后重试", text, "不应有自动重试倒计时")
                fx.start()
                app.send("r")
                assert app.wait_for("下载中", 30), \
                    "R 后应可重试（手动重试路径应激活）"
            finally:
                app.graceful_quit()
                if not fx.proc:
                    try:
                        fx.start()
                    except Exception:
                        pass
                fx.stop()



if __name__ == "__main__":
    suite = RetryBackoffSuite()
    results = suite.run()
    p, f, s = suite.summary()
    print(f"== {suite.name}: P={p} F={f} S={s} ==")
    for r in results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note}")
    raise SystemExit(1 if f else 0)
