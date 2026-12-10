#!/usr/bin/env python3
"""suite_resume_sidecar.py — QA 套件 · 01-resume-sidecar 断点续传与 sidecar（期号 01）。

对应规程：project/qa/01-resume-sidecar-qa.md（15 用例 = QA-RS-01…15；v1.45 补齐 RS-15 可执行化）。
端到端 UI 层验证：TUI 状态 + 磁盘产物（目标文件/.ezr sidecar/注册表）+ kill/重启操作
+ fixture 不变量控制。只经用户可达入口（TUI 按键 / CLI 参数 / 磁盘文件），不进入项目内部 API。

时序纪律：门控 Given（fixture ?speed= 维持确定状态）→ 有界 wait_for 正探 → 单发 wait_gone 负探。
一致性头变更用受控 _Mutator 服务器（QA 工具入口）：ETag/LM/大小/最终 URL 均可在暂停后热变更。
"""

from __future__ import annotations

import os
import re
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from harness import (
    clear_dir_prefill,
    Env, EzrApp, Suite, DUMMY_URL, TMP_ROOT, add_task_via_dialog, assert_file_content,
    open_add_dialog_via_cmd,
    assert_in, assert_not_in, detail_text, expected_content, file_bytes,
    read_file, wait_file_size, task_pct, QA_FILE_SIZES,
)

EIGHT_M = QA_FILE_SIZES["eight-m.bin"]  # 8,000,000（十进制口径）


class _Mutator:
    """受控 HTTP 服务器：ETag / Last-Modified / 大小 / 重定向目标均可热变更。

    QA 工具入口（规程「环境前置」要求的一致性头动态变更能力，fixture 以查询
    参数注入而任务 URL 固定无法中途改参，故以此受控服务器补齐）。
    """

    def __init__(self, port: int = 0, root_dir: str = "/tmp"):
        # port=0 → OS 动态分配（避免跨用例/跨进程端口残留占用 EADDRINUSE）
        self.port = port
        self.root = root_dir
        self.etag = '"v1"'
        self.lm = "Mon, 09 Feb 2026 08:00:00 GMT"
        self.size = 2_000_000
        self.send_headers = True       # False = 不返回一致性头（noheaders 形态）
        self.speed = 256 * 1024        # 每连接节流 B/s（None = 不限速）
        self.redirect_path: str | None = None  # 仅该路径 302，其余路径直出
        self.redirect_to: str | None = None
        self._srv: ThreadingHTTPServer | None = None

    def url(self, path: str) -> str:
        return f"http://127.0.0.1:{self.port}/{path}"

    def start(self) -> None:
        mut = self

        class H(BaseHTTPRequestHandler):
            def do_GET(self):
                path = self.path.split("?")[0].lstrip("/")
                if (mut.redirect_path is not None and path == mut.redirect_path
                        and mut.redirect_to is not None):
                    self.send_response(302)
                    self.send_header("Location", mut.redirect_to)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                rng = self.headers.get("Range")
                total = mut.size
                data_mode = True
                start, end = 0, total - 1
                status = 200
                if rng and rng.startswith("bytes="):
                    m = re.match(r"bytes=(\d+)-(\d*)", rng)
                    if m:
                        start = int(m.group(1))
                        end = int(m.group(2)) if m.group(2) else total - 1
                        end = min(end, total - 1)
                        status = 206
                if start >= total:
                    self.send_response(416)
                    self.send_header("Content-Length", "0")
                    self.end_headers()
                    return
                self.send_response(status)
                self.send_header("Accept-Ranges", "bytes")
                self.send_header("Content-Length", str(end - start + 1))
                if status == 206:
                    self.send_header("Content-Range", f"bytes {start}-{end}/{total}")
                if mut.send_headers:
                    self.send_header("ETag", mut.etag)
                    self.send_header("Last-Modified", mut.lm)
                self.end_headers()
                # 分批写确定性内容（16KB/批，按 mut.speed 每连接节流：
                # v1.66 同步——默认并发 8 聚合提速曾使 2MB 在首个采样前完成，
                # 「下载中」观察窗丢失；256KB/s/连接 → 2MB 全程 ≈8s）
                pos = start
                try:
                    while pos <= end:
                        n = min(16 * 1024, end - pos + 1)
                        chunk = bytes(((pos + i) % 251) for i in range(n))
                        self.wfile.write(chunk)
                        pos += n
                        if mut.speed:
                            time.sleep(n / mut.speed)
                except OSError:
                    pass

            def log_message(self, *a):
                pass

        self._srv = ThreadingHTTPServer(("127.0.0.1", self.port), H)
        self.port = self._srv.server_address[1]  # 实际绑定端口（port=0 时）
        threading.Thread(target=self._srv.serve_forever, daemon=True).start()
        self.root = self.root  # 占位：内容按 i%251 现算，与 fixture 模式一致

    def stop(self) -> None:
        if self._srv:
            self._srv.shutdown()
            self._srv = None

    def gen_local(self, name: str, size: int) -> str:
        """按 fixture 同模式生成本地文件（供内容一致性比对）。"""
        p = os.path.join(self.root, name)
        with open(p, "wb") as f:
            f.write(expected_content(size))
        return p


class ResumeSidecarSuite(Suite):
    def __init__(self):
        super().__init__("01-resume-sidecar", port_base=41400)
        self._cur_app: "EzrApp | None" = None  # 失败现场快照用

    def _snapshot(self, env: Env, case_id: str) -> None:
        """失败现场：把当前画面写入 .work/tmp/qa-run/<case>.screen.txt。"""
        if self._cur_app is None:
            return
        try:
            path = os.path.join(TMP_ROOT, f"{case_id}.screen.txt")
            with open(path, "w", encoding="utf-8") as f:
                f.write(self._cur_app.text())
        except Exception:
            pass

    # -- 公共操作 -------------------------------------------------------------

    @staticmethod
    def _wait_sidecar(env: Env, name: str, timeout: float = 8.0,
                      app: "EzrApp | None" = None) -> str:
        """等待 <name>.ezr sidecar 出现并返回路径（有界正探）。

        app 参数：轮询期间持续泵 PTY——阻塞式轮询会塞满 PTY 输出缓冲使应用
        写屏停摆（harness.wait_file_size 同款纪律，会话复盘教训）。
        """
        p = os.path.join(env.save_dir, f"{name}.ezr")
        deadline = time.time() + timeout
        while time.time() < deadline:
            if app is not None:
                app.pump(0.05)
            if file_bytes(p) is not None:
                return p
            time.sleep(0.05)
        raise AssertionError(f"sidecar 未出现: {p}")

    def _pause_at_progress(self, app: EzrApp, min_pct: float = 1.0,
                           timeout: float = 20.0) -> None:
        """等待进度达到 min_pct% 后 Space 暂停（播种稳定中间态纪律）。"""
        deadline = time.time() + timeout
        while time.time() < deadline:
            app.pump(0.2)
            pct = task_pct(app)
            if pct is not None and pct >= min_pct:
                break
        app.send("space")
        assert app.wait_for("已暂停", 5), "暂停后应显示已暂停"

    def _pause_soon(self, app: EzrApp, delay: float = 0.5) -> None:
        """定时暂停：先等任务真正回到下载中，再固定延时后 Space。

        一致性失效链只需暂停时 sidecar 携带探测基准（stamp 来自探测而非进度）。
        若在等待中/探测中暂停，sidecar 未重建，恢复将无基准可比 —— 故必须
        先见「下载中」再暂停。
        """
        assert app.wait_for("下载中", 12), "暂停前任务应回到下载中"
        self._cur_app = app
        app.pump(delay)
        app.send("space")
        assert app.wait_for("已暂停", 5), "暂停后应显示已暂停"

    # -- 用例 -----------------------------------------------------------------

    def run(self) -> list[CaseResult]:
        for i in range(1, 16):
            getattr(self, f"_case_{i:02d}")()
        return self.results

    def _case_01(self):
        """QA-RS-01 下载 8MB 至中段：sidecar 存在、内容齐全且不含任何 URL（v1.28）。"""
        @self.case("QA-RS-01")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                # 门控口径：?speed= 为每请求限速，聚合 = 速率 × min(并发, 块数)；
                # 8MB/4 worker 需 >4s 才能覆盖 sidecar 2s 周期落盘 → 400000/请求
                add_task_via_dialog(
                    app, env,
                    env.fixture.url("eight-m.bin?speed=400000&etag=rs01-etag"))
                assert app.wait_for("下载中", 8)
                sc = self._wait_sidecar(env, "eight-m.bin", timeout=8, app=app)
                text = read_file(sc).decode("utf-8", "replace")
                assert "8000000" in text, f"sidecar 应含大小 8000000: {text[:300]}"
                assert "rs01-etag" in text, "sidecar 应含 ETag"
                assert "last_modified" in text.lower() or "09 Feb 2026" in text, \
                    "sidecar 应含 Last-Modified"
                assert "segments" in text, "sidecar 应含动态段表（D98 平铺段）"
                # v1.28/FR-01-20：sidecar 不含任何 URL 字段（原始/最终 URL 键退役，
                # 持久化 URL 仅任务注册表中的原始 URL）。URL 字段检测查 URL 形态
                # 值与 *url* 键名，不含 "http" 裸子串（"protocol": "http" 为合法枚举值）
                assert "http://" not in text.lower(), f"sidecar 不应含 URL 值: {text[:300]}"
                assert "https://" not in text.lower(), f"sidecar 不应含 URL 值: {text[:300]}"
                assert "url" not in text.lower(), f"sidecar 不应含 URL 键: {text[:300]}"
                # 优雅暂停收尾，保留 sidecar
                app.send("space")
                assert app.wait_for("已暂停", 5)
            finally:
                app.graceful_quit()

    def _case_02(self):
        """QA-RS-02 下载期间 3 次 kill -9，每次重启续传；最终字节完整（NFR-2）。"""
        @self.case("QA-RS-02")
        def go(env: Env):
            name = "eight-m.bin"
            target = os.path.join(env.save_dir, name)
            # v1.66 同步：默认并发 8 后聚合速率翻倍会抢在轮次操作前完成——
            # http_concurrency=1 钉单连接，门控 250KB/s 按原注释口径成立
            env.write_config(
                "[http]\nhttp_concurrency = 1\n")
            # 门控：聚合 1×250KB/s（全程≈32s）；每轮「重启自动续传→
            # 暂停（即时落盘）→ kill9」，三轮后仍余大半
            for rnd in range(3):
                app = EzrApp(env.home, save_dir=env.save_dir)
                app.pump(0.5)
                if rnd == 0:
                    add_task_via_dialog(
                        app, env, env.fixture.url(f"{name}?speed=250000"))
                assert app.wait_for("下载中", 12), f"第 {rnd+1} 轮应恢复下载"
                app.pump(0.6)
                app.send("space")
                assert app.wait_for("已暂停", 5)
                sc = os.path.join(env.save_dir, f"{name}.ezr")
                if file_bytes(sc) is None:
                    raise AssertionError("kill 前 sidecar 应存在")
                app.kill9()
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                assert app.wait_for("下载中", 12), "最终轮重启应自动续传"
                wait_file_size(target, EIGHT_M, 120, app=app)
                assert_file_content(target, EIGHT_M)
            finally:
                app.graceful_quit()

    def _case_03(self):
        """QA-RS-03 8MB 下到 40% Space 暂停→继续：续传起点 ≈ 已完成处（覆叠容差）。"""
        @self.case("QA-RS-03")
        def go(env: Env):
            # v1.66 同步（MDM 移植 D97⑤/D99③）：块进度「n/8」随块概念退役（D83/D92），
            # 暂停触发改轮询行内百分比 ≥40；续传请求 = 封闭区间、起点 = cursor−64
            # （覆叠 64B 重取）→ 断言容差 = 64B 覆叠 + 百分比显示舍入 4KB。
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("eight-m.bin?speed=900000"))
                paused_pct = None
                deadline = time.time() + 60
                while time.time() < deadline:
                    app.pump(0.3)
                    m = re.search(r"(\d+(?:\.\d+)?)%", app.text())
                    if m and float(m.group(1)) >= 40.0:
                        paused_pct = float(m.group(1))
                        break
                assert paused_pct is not None, "未在窗口内到达 ≥40%"
                ts_pause = time.time()
                app.send("space")
                assert app.wait_for("已暂停", 5)
                app.send("space")
                assert app.wait_for("下载中", 5)
                ts_resume = time.time()
                target = os.path.join(env.save_dir, "eight-m.bin")
                wait_file_size(target, EIGHT_M, 90, app=app)
                resumed = [r for r in env.fixture.requests()
                           if r["range"] and "eight-m.bin" in r["path"]
                           and r["ts"] / 1000 >= ts_resume - 0.2]
                assert resumed, "恢复后应有 Range 续传数据请求"
                starts = []
                for r in resumed:
                    m = re.match(r"bytes=(\d+)-(\d+)$", r["range"])
                    assert m, f"续传请求应为封闭区间（D99③）: {r['range']}"
                    starts.append(int(m.group(1)))
                floor_bytes = paused_pct / 100.0 * EIGHT_M
                assert any(s >= floor_bytes - 64 - 4096 for s in starts), \
                    f"续传应从已完成前沿接续（覆叠容差内）: {sorted(starts)[:6]} vs {floor_bytes}"
                assert_file_content(target, EIGHT_M)
            finally:
                app.graceful_quit()

    def _case_04(self):
        """QA-RS-04 8MB 传输中注入断连：引擎级续传补齐、不升级任务失败、最终完整。"""
        @self.case("QA-RS-04")
        def go(env: Env):
            # v1.66 同步（MDM 移植 D86/D93/D97⑤）：断连=每请求切新 N 字节；探测流
            # 全量 GET 在 2MB 处被切 → 有进展重置吸收（连接级立即重试、无任务级
            # 失败）；重试请求 = 封闭区间、起点 cursor−64（覆叠 64B 重取）→
            # 断点续传补齐；以 fixture JSONL 请求日志为外部证据。
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("eight-m.bin?disconnect=2000000&speed=400000"))
                assert app.wait_for("下载中", 15), "断连由引擎重试吸收，任务应保持下载中"
                target = os.path.join(env.save_dir, "eight-m.bin")
                wait_file_size(target, EIGHT_M, 90, app=app)
                assert_not_in("重试 1/5", app.text()), \
                    "有进展重置下连接级重试不应升级为任务级失败计数行"
                ranges = [r.get("range") for r in env.fixture.requests()
                          if r.get("range") and "eight-m.bin" in r["path"]]
                starts = [int(r[len("bytes="):].split("-")[0]) for r in ranges]
                assert any(s >= 2_000_000 - 64 for s in starts), \
                    f"应有 ≈2MB−64 起点的续传（覆叠）请求: {sorted(starts)[:6]}"
                assert_file_content(target, EIGHT_M)
            finally:
                app.graceful_quit()

    def _case_05(self):
        """QA-RS-05 下到 30% kill -9→重启：回队列→获槽断点续传→完成（AC-2）。"""
        @self.case("QA-RS-05")
        def go(env: Env):
            name = "eight-m.bin"
            target = os.path.join(env.save_dir, name)
            # 门控：聚合 4×150KB/s=600KB/s → 全程 ≈13s；sidecar 2s 周期落盘
            # 在传输中段触发后于下载中态 kill；重启自动续传后剩余 ≈11s
            # 「下载中」窗口可观测
            app = EzrApp(env.home, save_dir=env.save_dir)
            add_task_via_dialog(app, env, env.fixture.url(f"{name}?speed=150000"))
            assert app.wait_for("下载中", 8)
            sc = self._wait_sidecar(env, name, timeout=8, app=app)
            assert file_bytes(sc) is not None, "kill 前 sidecar 应已周期落盘"
            app.kill9()
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                # 崩溃恢复：下载中→等待中→获槽续传；等待中态一闪而过，
                # 「下载中」为主判据、「等待中」为辅助判据（二者任一即可）
                recovered = app.wait_for("下载中", 12) or app.wait_for("等待中", 4)
                assert recovered, "重启后任务应恢复（下载中或等待中）"
                wait_file_size(target, EIGHT_M, 120, app=app)
                resumed = [r for r in env.fixture.requests()
                           if r["range"] and name in r["path"]
                           and r["range"] != "bytes=0-"]
                starts = [int(re.match(r"bytes=(\d+)-", r["range"]).group(1))
                          for r in resumed if re.match(r"bytes=(\d+)-", r["range"])]
                assert any(s >= 2_000_000 for s in starts), \
                    f"应从断点（≈40%）续传: {sorted(starts)}"
                assert_file_content(target, EIGHT_M)
            finally:
                app.graceful_quit()

    def _case_06(self):
        """QA-RS-06 预置 5 状态任务后 kill -9→重启：全部恢复；下载中→等待中。"""
        @self.case("QA-RS-06")
        def go(env: Env):
            add = add_task_via_dialog
            # v1.66 同步：默认并发 8 聚合提速会使 5 持有者在 setup 窗口内提前
            # 完成 → 槽位空闲 → 第 6 任务不排队；http_concurrency=1 沿原门控口径
            env.write_config(
                "[http]\nhttp_concurrency = 1\n")
            app = EzrApp(env.home, save_dir=env.save_dir)
            # ① 已完成：small.bin 全速
            add(app, env, env.fixture.url("small.bin"))
            assert app.wait_for("已完成", 10)
            # ② 已失败：ghost-404 探测必败
            add(app, env, env.fixture.url("ghost-404.bin"))
            assert app.wait_for("已失败", 10)
            # ③ 已暂停：five-m 慢速下载至暂停（聚合 1.2MB/s → 4.2s，窗口足够）
            add(app, env, env.fixture.url("five-m.bin?speed=300000"))
            app.pump(1.0)
            app.send("space")
            assert app.wait_for("已暂停", 5)
            # ④⑤ 下载中 ×5 占满 5 槽 + 第 6 个排队等待。
            #     体量/速度：5MB@60KB/s ≈ 83s —— 覆盖降速沙箱下 6 次对话框
            #     添加的 setup 窗口（曾观测 3MB@100KB/s=30s 在慢机上被 setup
            #     超时 → 持有者提前完成 → 槽位空闲 → 第 6 任务直接下载无排队）；
            #     kill9 即止，无收尾成本。
            #     每任务用 cd= 指定专名：derive_name 优先级 1 = Content-Disposition，
            #     五个持有者推导名互异，彻底绕开 FR-01-26 v1.28「异 URL 同推导名
            #     按路径基接续」边界（同路径多实例时，前一任务的周期 sidecar 一旦
            #     落盘（2s），后续添加会命中接续臂复用同名 → 两活任务共享 dl 文件
            #     互踩 → 提前 fatal → 槽位释放 → 排队前进 → 本用例判据失真。
            #     这是规格缺口（FR-01-22 兑底不覆盖并发写 sidecar），已移交
            #     specifier 修订；runner 侧以专名隔离不越权。
            for i in range(5):
                add(app, env,
                    env.fixture.url(
                        f"five-m.bin?cd=rs06-h{i}.bin&swapsize={5000000 + i}&speed=60000"))
            add(app, env, env.fixture.url("two-m.bin?speed=100000"))
            assert app.wait_for("排队第", 15), "第 6 个下载任务应排队等待"
            app.kill9()
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                # 恢复窗口：默认停在「正在下载」页签（已完成任务仅计入头部
                # 计数，名字在另一页签）；下载中 → 等待中一闪而过，以排队
                # 位次与头部计数为恢复判据
                assert app.wait_for("正在下载 (8)", 8), "全部 9 任务应恢复（8 非完成 + 1 已完成，v1.13 页签行口径）"
                assert app.wait_for("ghost-404", 8), "已失败任务应恢复"
                text = app.text()
                assert_in("已失败", text, "失败状态应保持")
                assert_in("已暂停", text, "暂停状态应保持")
                assert_in("已完成 (1)", text, "完成任务计数应保持")
                # 排队任务（two-m）位于列表末行可能被视口裁剪：End 滚动到底。
                # 恢复初期事件循环在状态转场批次内可能吞键（testing.md 假 FAIL
                # 家族，QA-SQ-13 同源根因）：先 settle 再注入，未命中则有界重注
                # 一次（End 幂等，重注不改变语义）。
                app.pump(0.5)
                app.send("end")
                if not app.wait_for("排队第", 6):
                    app.pump(0.5)
                    app.send("end")
                    assert app.wait_for("排队第", 8), "等待队列应恢复排队位次"
            finally:
                app.graceful_quit()

    def _case_07(self):
        """QA-RS-07 暂停后分别变更 ETag/LM/大小/头缺失→继续：失效从头（v1.28 三要素）。

        Gherkin 为 Scenario Outline：每个变体行独立成例 → 每变体用独立任务，
        避免同任务连续失效触发 3 次停等（场景 08 语义，属正确产品行为）。
        v1.28：一致性三要素 ETag/Last-Modified/大小，无 URL 腿（最终 URL 变更
        变体随 sidecar 去 URL 退役）。
        """
        @self.case("QA-RS-07")
        def go(env: Env):
            mut = _Mutator(root_dir=env.fixture_root)  # OS 动态端口
            mut.start()
            try:
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    variants = [
                        ("ETag 变更", "m1.bin",
                         lambda: setattr(mut, "etag", '"v2-changed"')),
                        ("LM 变更", "m2.bin",
                         lambda: setattr(mut, "lm", "Tue, 10 Feb 2027 09:00:00 GMT")),
                        ("大小变更", "m3.bin",
                         lambda: setattr(mut, "size", 2_500_000)),
                        ("全部头缺失", "m5.bin",
                         lambda: setattr(mut, "send_headers", False)),
                    ]
                    for label, path, mutate in variants:
                        add_task_via_dialog(app, env, mut.url(path))
                        self._pause_soon(app)
                        mutate()
                        app.send("space")
                        assert app.wait_for("服务器内容已更新", 8), \
                            f"{label} 后应 toast 服务器内容已更新"
                        assert app.wait_gone("已暂停", 8), \
                            f"{label} 失效应转出已暂停（等待中从头重下）"
                        assert app.wait_for("下载中", 20), \
                            f"{label} 失效后应重新排队并从头下载"
                finally:
                    app.graceful_quit()
            finally:
                mut.stop()

    def _case_08(self):
        """QA-RS-08 连续 3 次一致性失效：转已失败「服务器内容持续变化」不自动重试。"""
        @self.case("QA-RS-08")
        def go(env: Env):
            mut = _Mutator(root_dir=env.fixture_root)  # OS 动态端口
            mut.start()
            try:
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    add_task_via_dialog(app, env, mut.url("m.bin"))
                    assert app.wait_for("下载中", 10)
                    for i in range(3):
                        self._pause_soon(app)
                        mut.etag = f'"flip-{i}"'
                        app.send("space")
                        if i < 2:
                            assert app.wait_for("服务器内容已更新", 8), \
                                f"第 {i+1} 次失效应 toast 已更新"
                            assert app.wait_for("下载中", 20), \
                                f"第 {i+1} 次失效后应从头重下"
                    assert app.wait_for("服务器内容持续变化", 10), \
                        "第 3 次失效应转「服务器内容持续变化」停等"
                    assert app.wait_for("不自动重试", 5), "停等应标注不自动重试"
                    text = app.text()
                    assert_in("下载槽位 0/5", text, "停等应释放槽位（唯一任务）")
                finally:
                    app.graceful_quit()
            finally:
                mut.stop()

    def _case_09(self):
        """QA-RS-09 停等后恢复一致按 R：计数清零重新探测续传；需再 3 次才停等。"""
        @self.case("QA-RS-09")
        def go(env: Env):
            mut = _Mutator(root_dir=env.fixture_root)  # OS 动态端口
            mut.start()
            try:
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    add_task_via_dialog(app, env, mut.url("m.bin"))
                    assert app.wait_for("下载中", 10)
                    # 制造停等：连续 3 次失效
                    for i in range(3):
                        self._pause_soon(app)
                        mut.etag = f'"s9-flip-{i}"'
                        app.send("space")
                        if i < 2:
                            assert app.wait_for("服务器内容已更新", 8), \
                                f"第 {i+1} 次失效应 toast 已更新"
                            assert app.wait_for("下载中", 20), \
                                f"第 {i+1} 次失效后应从头重下"
                    assert app.wait_for("服务器内容持续变化", 10)
                    # 恢复一致：把 ETag 改回 sidecar 现值不可能直读（文件级观察），
                    # 改用规程口径——「恢复一致」=服务器内容不再变化；按 R 后
                    # 重新探测：以当前头为基准重建基准并续传/重下，不立即停等
                    app.send("r")
                    assert app.wait_for("下载中", 25), "R 后应重新排队并探测下载"
                    assert app.wait_gone("服务器内容持续变化", 10), \
                        "R 应清停等状态"
                    # 再来 3 次失效才再次停等
                    for i in range(3):
                        self._pause_soon(app)
                        mut.etag = f'"s9-again-{i}"'
                        app.send("space")
                        if i < 2:
                            assert app.wait_for("服务器内容已更新", 8), \
                                f"重置后第 {i+1} 次失效应 toast 已更新"
                            assert app.wait_for("下载中", 20), \
                                f"重置后第 {i+1} 次失效后应从头重下"
                    assert app.wait_for("服务器内容持续变化", 10), \
                        "重置后仍需 3 次失效才再次停等"
                finally:
                    app.graceful_quit()
            finally:
                mut.stop()

    def _case_10(self):
        """QA-RS-10 下载中仅 .downloading；完成裸名存在、sidecar 删除（两种任务）。"""
        @self.case("QA-RS-10")
        def go(env: Env):
            import hashlib
            # 任务 1：无校验 three-m 慢速
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("three-m.bin?speed=250000"))
                assert app.wait_for("下载中", 8)
                dl = os.path.join(env.save_dir, "three-m.bin.downloading")
                assert file_bytes(dl) is not None, "下载中应为 .downloading 形态"
                assert file_bytes(os.path.join(env.save_dir, "three-m.bin")) is None, \
                    "下载中不应存在裸名文件"
                wait_file_size(dl, QA_FILE_SIZES["three-m.bin"], 60, app=app)
                assert app.wait_gone("下载中", 15)
                assert file_bytes(os.path.join(env.save_dir, "three-m.bin")) is not None
                assert file_bytes(dl) is None, "完成后 .downloading 应移除"
                assert file_bytes(
                    os.path.join(env.save_dir, "three-m.bin.ezr")) is None, \
                    "完成后 sidecar 应删除"
                # 任务 2：有伴随校验 .sha256
                data = expected_content(1_000_000)
                with open(os.path.join(env.fixture_root, "ck10.bin"), "wb") as f:
                    f.write(data)
                with open(os.path.join(env.save_dir, "ck10.bin.sha256"), "w") as f:
                    f.write(hashlib.sha256(data).hexdigest())
                add_task_via_dialog(app, env,
                                    env.fixture.url("ck10.bin?speed=250000"))
                assert app.wait_for("SHA-256 校验通过", 60), "应完成并校验通过"
                assert file_bytes(os.path.join(env.save_dir, "ck10.bin")) is not None
                assert file_bytes(os.path.join(env.save_dir, "ck10.bin.ezr")) is None
            finally:
                app.graceful_quit()

    def _case_11(self):
        """QA-RS-11 下载中 D→仅删除任务：记录消失；文件+sidecar 保留。"""
        @self.case("QA-RS-11")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("five-m.bin?speed=200000"))
                assert app.wait_for("下载中", 8)
                # 等 sidecar 周期落盘（2s tick）出现再删，才能验「保留 sidecar」
                self._wait_sidecar(env, "five-m.bin", timeout=8, app=app)
                app.send("D")
                assert app.wait_for("删除任务", 3), "删除对话框应打开"
                app.send("enter")  # 焦点默认首项=仅删除任务
                assert app.wait_for("已删除任务（保留文件）", 6), \
                    "应 toast 仅删除任务（保留文件）"
                assert app.wait_gone("five-m.bin", 8), "列表记录应消失"
                assert file_bytes(os.path.join(env.save_dir, "five-m.bin.downloading")) \
                    is not None, "仅删任务应保留 .downloading 文件"
                assert file_bytes(os.path.join(env.save_dir, "five-m.bin.ezr")) \
                    is not None, "仅删任务应保留 sidecar"
            finally:
                app.graceful_quit()

    def _case_12(self):
        """QA-RS-12 下载中/已完成任务 D→删除任务和文件：目标、sidecar、记录全删。"""
        @self.case("QA-RS-12")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                # 已完成任务：small.bin
                add_task_via_dialog(app, env, env.fixture.url("small.bin"))
                assert app.wait_for("已完成", 10)
                # 下载中任务：five-m 慢速
                add_task_via_dialog(
                    app, env, env.fixture.url("five-m.bin?speed=200000"))
                assert app.wait_for("下载中", 8)
                app.pump(0.8)
                app.send("D")
                assert app.wait_for("删除任务", 3)
                app.send("tab")  # 焦点移至「删除任务和文件」
                app.send("enter")
                assert app.wait_for("正在停止引擎并清理本地文件", 6)
                assert app.wait_gone("five-m.bin", 8)
                # 引擎停止确认后延迟删除（防竞态），给清理窗口
                deadline = time.time() + 10
                while time.time() < deadline:
                    app.pump(0.2)
                    if (file_bytes(os.path.join(env.save_dir, "five-m.bin.downloading"))
                            is None
                            and file_bytes(os.path.join(env.save_dir, "five-m.bin.ezr"))
                            is None):
                        break
                assert file_bytes(
                    os.path.join(env.save_dir, "five-m.bin.downloading")) is None, \
                    "删除任务和文件应清理 .downloading"
                assert file_bytes(os.path.join(env.save_dir, "five-m.bin.ezr")) is None, \
                    "删除任务和文件应清理 sidecar"
                # 已完成任务同语义
                app.send("home")
                app.pump(0.3)
                # 切到已完成页签选中 small.bin 删除（v1.30 页签键 ]）
                app.send("]")
                app.pump(0.4)
                app.send("home")
                app.pump(0.3)
                app.send("D")
                assert app.wait_for("删除任务", 3)
                app.send("tab")
                app.send("enter")
                assert app.wait_for("正在停止引擎并清理本地文件", 6)
                assert app.wait_gone("small.bin", 8), "已完成任务记录应消失"
                assert file_bytes(os.path.join(env.save_dir, "small.bin")) is None, \
                    "已完成任务文件应删除"
            finally:
                app.graceful_quit()

    def _case_13(self):
        """QA-RS-13 仅删任务后重加同 URL+目录：接续提示、不追加序号、断点合并续传。"""
        @self.case("QA-RS-13")
        def go(env: Env):
            name = "eight-m.bin"
            target = os.path.join(env.save_dir, name)
            # v1.66 同步：http_concurrency=1 保住 30% 暂停窗（默认 8 连接聚合
            # 提速会使任务在暂停前完成，sidecar 已随完成删除 → 无接续 toast）
            env.write_config(
                "[http]\nhttp_concurrency = 1\n")
            app = EzrApp(env.home, save_dir=env.save_dir)
            add_task_via_dialog(app, env, env.fixture.url(f"{name}?speed=800000"))
            self._pause_at_progress(app, min_pct=30.0)
            app.send("D")
            assert app.wait_for("删除任务", 3)
            app.send("enter")  # 仅删除任务
            assert app.wait_for("已删除任务（保留文件）", 6)
            # 重加同 URL 同目录
            open_add_dialog_via_cmd(app, env.fixture.url(f"{name}?speed=800000"))
            app.send("tab")
            clear_dir_prefill(app)
            app.type_text(env.save_dir)
            app.send("enter")
            app.pump(0.5)
            try:
                assert app.wait_for("发现有效断点，将自动接续", 8), \
                    "重加应 toast 发现有效断点接续"
                assert file_bytes(os.path.join(env.save_dir, f"{name}.1")) is None, \
                    "不应追加 .1 序号"
                wait_file_size(target, EIGHT_M, 120, app=app)
                resumed = [r for r in env.fixture.requests()
                           if r["range"] and name in r["path"]
                           and r["range"] != "bytes=0-"]
                assert resumed, "应从断点续传（存在非 0 起点 Range）"
                assert_file_content(target, EIGHT_M)
            finally:
                app.graceful_quit()

    def _case_14(self):
        """QA-RS-14 仅删任务后重加同推导名异 URL+目录：探测不符序号改道静默 + 孤儿保留。

        v1.46 改判同步（features/01-resume-sidecar v1.46 场景 14；规程 QA-RS-14
        同行已改）：原 v1.28 口径（沿用原名原地作废从头 + 「服务器内容已更新」
        toast）已退役——路径基孤儿匹配候选后，探测三要素（ETag/LM/大小）不符 →
        新任务按 FR-01-02 序号链改判 `<名>.1` 从头全新下载且静默（无额外提示，
        套用场景 15 处理）；孤儿 sidecar 与部分文件原样保留、系统不自动清理
        （操作者裁定由用户手工删除）。改道静默性以持久物断言（瞬时 toast 不锚，
        QA 终验轮实测改道臂无「服务器内容已更新」）：任务行落 `<名>.1`、孤儿
        原样、`.1` 独立 sidecar 随下载生成并随完成删除。
        异路径同推导名文件由用例自足写入 fixture 根（规程环境前置
        「异路径同推导名文件」能力；内容模式与 ezr-fixture gen 同一 i%251
        口径，仅大小不同）。
        """
        @self.case("QA-RS-14")
        def go(env: Env):
            old_rel, new_rel = "files/alias.bin", "other/alias.bin"
            old_size, new_size = 3_000_000, 2_000_000
            old_p = os.path.join(env.fixture_root, *old_rel.split("/"))
            new_p = os.path.join(env.fixture_root, *new_rel.split("/"))
            os.makedirs(os.path.dirname(old_p), exist_ok=True)
            os.makedirs(os.path.dirname(new_p), exist_ok=True)
            with open(old_p, "wb") as f:
                f.write(expected_content(old_size))
            with open(new_p, "wb") as f:
                f.write(expected_content(new_size))
            name = "alias.bin"
            target1 = os.path.join(env.save_dir, f"{name}.1")
            # v1.66 同步：http_concurrency=1 保住 30% 暂停窗（同 RS-13 口径）
            env.write_config(
                "[http]\nhttp_concurrency = 1\n")
            app = EzrApp(env.home, save_dir=env.save_dir)
            add_task_via_dialog(app, env, env.fixture.url(f"{old_rel}?speed=800000"))
            self._pause_at_progress(app, min_pct=30.0)
            app.send("D")
            assert app.wait_for("删除任务", 3)
            app.send("enter")  # 仅删除任务
            assert app.wait_for("已删除任务（保留文件）", 6)
            self._wait_sidecar(env, name, timeout=5)  # 超时即断言失败：孤儿 sidecar 应保留
            # 重加同推导名异 URL + 相同保存目录（v1.46：探测不符 → 序号改道静默）
            # 新任务限速 400KB/s：2MB ≈ 5s > sidecar 首刷 2s tick，使「独立
            # sidecar 生成」可稳定观察（快路径下首刷前即完成属已知不可观察形态）
            open_add_dialog_via_cmd(app, env.fixture.url(f"{new_rel}?speed=400000"))
            app.send("tab")
            clear_dir_prefill(app)
            app.type_text(env.save_dir)
            app.send("enter")
            app.pump(0.5)
            try:
                # 改道名锚定：任务行落 <名>.1（v1.46 改判臂）——原名不复活
                assert app.wait_for(f"{name}.1 [HTTP]", 8), \
                    "新任务应按 FR-01-02 序号链改判 <名>.1（v1.46 改判）"
                # 孤儿原样保留：sidecar + 部分文件（.downloading 生灭口径 RS-11）
                assert file_bytes(os.path.join(env.save_dir, f"{name}.ezr")) is not None, \
                    "孤儿 sidecar 应原样保留（v1.46：不自动清理，由用户手工删除）"
                assert file_bytes(os.path.join(env.save_dir, f"{name}.downloading")) \
                    is not None, "孤儿部分文件应原样保留（v1.46：不自动清理）"
                # .1 独立 sidecar 随下载生成（2s 周期落盘，用有界等待防首刷前假红）
                self._wait_sidecar(env, f"{name}.1", timeout=8, app=app)
                # .1 从头全新下载至完成（新文件大小）
                wait_file_size(target1, new_size, 120, app=app)
                assert_file_content(target1, new_size)
                # 完成后 .1 sidecar 随完成删除（sidecar 生命周期 RS-01 口径）
                assert file_bytes(os.path.join(env.save_dir, f"{name}.1.ezr")) is None, \
                    "完成后 <名>.1.ezr 应随完成删除"
            finally:
                app.graceful_quit()

    def _case_15(self):
        """QA-RS-15 存活任务占用守卫（v1.45/FR-01-26）：异 URL 同推导名序号改道静默。

        原任务存活（下载中 ≥30%，不删除）时重加同推导名异 URL 任务：占用守卫
        触发 = 接续臂不生效，新任务按 FR-01-02 序号链落 `<名>.1` 从头全新下载
        且静默（无接续提示）；既有任务文件/sidecar/断点不变且继续原下载。
        改道静默性锚定：添加 toast 到达后的观察窗内无「发现有效断点」+ `<名>.1`
        独立 sidecar 生成（.1 慢速 100000 令 2MB ≈10s ≫ sidecar 2s 首刷，
        避开 RS-14 已登记的「快路径首刷前即完成不可观察形态」）。
        瞬态 toast 锚定纪律（QA 终验轮实测）：添加 toast 与 `.1` 列表行同 tick
        渲染，但存活旧任务会在改道添加后数十秒内完成并以其完成 toast 覆盖
        添加 toast（单 toast 槽最新覆盖语义）——旧任务体量 8MB@800000 拉开
        完成距离（30% 暂停后余 5.6MB ≈7s ≫ 对话框舞步 ~2.5s + toast 窗 2.5s），
        且 toast 断言紧随 enter 首泵（先于列表行断言），消除覆盖竞速窗。
        CLI 同口径抽测（单实例锁约束下串行会话）：.1 保持未完成存活（慢速）时
        退出首会话，CLI 启动新会话（registry 恢复 .1 未完成 = 占用在列）加第三
        URL 同推导名 → `<名>.2` 全新下载；.1/old 完成内容断言在新会话内收口。
        异路径同推导名文件由用例自足写入 fixture 根（内容模式 i%251 同口径）。
        """
        @self.case("QA-RS-15")
        def go(env: Env):
            old_rel, new_rel = "files/guard.bin", "other/guard.bin"
            old_size, new_size = 8_000_000, 2_000_000
            old_p = os.path.join(env.fixture_root, *old_rel.split("/"))
            new_p = os.path.join(env.fixture_root, *new_rel.split("/"))
            os.makedirs(os.path.dirname(old_p), exist_ok=True)
            os.makedirs(os.path.dirname(new_p), exist_ok=True)
            with open(old_p, "wb") as f:
                f.write(expected_content(old_size))
            with open(new_p, "wb") as f:
                f.write(expected_content(new_size))
            name = "guard.bin"
            # v1.66 同步：http_concurrency=1 保住 30% 暂停窗（同 RS-13 口径）
            env.write_config(
                "[http]\nhttp_concurrency = 1\n")
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(app, env, env.fixture.url(f"{old_rel}?speed=800000"))
                self._pause_at_progress(app, min_pct=30.0)
                app.send("space")
                assert app.wait_for("下载中", 8), "原任务应恢复下载中（存活占用）"
                open_add_dialog_via_cmd(app, env.fixture.url(f"{new_rel}?speed=100000"))
                app.send("tab")
                clear_dir_prefill(app)
                app.type_text(env.save_dir)
                app.send("enter")
                # 瞬态 toast 先于长泵锚定（SKILL 纪律：不锚定被后续提示覆盖的瞬时
                # toast）——添加 toast 与列表行同 tick 出现，先锚 toast 再等行：
                # 存活旧任务的完成 toast 在数百 ms 后覆盖添加 toast（单 toast 槽）
                assert app.wait_for("已添加任务", 2.5), "改道添加应照常 toast 已添加"
                assert app.wait_for(f"{name}.1 [HTTP]", 8), \
                    "守卫触发：新任务应按序号链改道 <名>.1（v1.45/FR-01-26）"
                deadline = time.time() + 3.0
                while time.time() < deadline:
                    app.pump(0.1)
                    assert_not_in("发现有效断点", app.text(), "改道应静默（无接续提示）")
                self._wait_sidecar(env, f"{name}.1", timeout=10, app=app)
                wait_file_size(os.path.join(env.save_dir, name), old_size, 120, app=app)
            finally:
                app.graceful_quit()
            third_rel = "third/guard.bin"
            third_size = 1_000_000
            third_p = os.path.join(env.fixture_root, *third_rel.split("/"))
            os.makedirs(os.path.dirname(third_p), exist_ok=True)
            with open(third_p, "wb") as f:
                f.write(expected_content(third_size))
            app2 = EzrApp(env.home, save_dir=env.save_dir,
                          args=[env.fixture.url(f"{third_rel}?speed=400000"),
                                "-d", env.save_dir])
            try:
                assert app2.wait_for(f"{name}.2 [HTTP]", 8), \
                    "CLI 同口径：.1 未完成占用在列应改道 <名>.2"
                assert app2.wait_for("已添加任务", 4)
                deadline = time.time() + 3.0
                while time.time() < deadline:
                    app2.pump(0.1)
                    assert_not_in("发现有效断点", app2.text(), "CLI 改道应静默")
                wait_file_size(os.path.join(env.save_dir, f"{name}.2"),
                               third_size, 120, app=app2)
                wait_file_size(os.path.join(env.save_dir, f"{name}.1"),
                               new_size, 180, app=app2)
                assert_file_content(os.path.join(env.save_dir, name), old_size)
                assert_file_content(os.path.join(env.save_dir, f"{name}.1"), new_size)
                assert_file_content(os.path.join(env.save_dir, f"{name}.2"), third_size)
            finally:
                app2.graceful_quit()


if __name__ == "__main__":
    suite = ResumeSidecarSuite()
    results = suite.run()
    p, f, s = suite.summary()
    print(f"== {suite.name}: P={p} F={f} S={s} ==")
    for r in results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note}")
    raise SystemExit(1 if f else 0)
