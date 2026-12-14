#!/usr/bin/env python3
"""suite_add_task.py — QA 套件 · 01-add-task 任务添加（期号 01）。

对应规程：project/qa/01-add-task-qa.md（22 用例 = QA-01-01…21 + QA-01-16a；v1.43 补齐 16a 可执行化）。
端到端 UI 层验证：只用用户可达入口（TUI 按键/鼠标、CLI 参数、磁盘产物观察），
不进入项目内部 API。fixture 校验伴随文件按用例预置/清空。

时序纪律：添加即建任务（等待中/下载中），详情断言经选中项详情面板；CLI 非法参数
用普通 subprocess 捕获退出码与 stderr（无需 PTY）。

v1.15 同步（QA v138 会话）：新增 QA-01-18（仅添加按钮，FR-01-103/D28/D29）——
按钮行 [ 立即下载 ] [ 仅添加 ] [ 取消 ]（v1.38 限速字段插入后焦点 7/8/9，Add nfocus=10）；仅添加只建
不下载（任务落「已暂停」、不占槽位），toast 钦定文案「已添加任务…已暂停，按空格
开始下载」（D29）；校验链与立即下载一致。
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import time

from harness import (
    clear_dir_prefill, clear_url_prefill,
    DUMMY_URL, EZR_BIN, Env, EzrApp, Suite, add_task_via_dialog,
    assert_file_content, open_add_dialog_via_cmd,
    assert_in, assert_not_in, detail_text, expected_content, file_bytes,
    registry_tasks, wait_file_size, QA_FILE_SIZES,
)

MD5_UPPER = "D869DB7FE62DE01E7F7E48A90C9E9D2E"  # 规程指定前缀 d869db7f


class AddTaskSuite(Suite):
    def __init__(self):
        super().__init__("01-add-task", port_base=41100)

    # -- 公共操作 -------------------------------------------------------------

    @staticmethod
    def _task_count(app: EzrApp) -> int:
        import re
        # v1.13/FR-01-94 页签行口径：正在下载 (n) 计全部非已完成任务
        # （含失败/暂停/等待，04-ui-conns-04 数据面注记），已完成 (m) 计终态
        mm = re.search(r"正在下载 \((\d+)\) │ 已完成 \((\d+)\)", app.text())
        return int(mm.group(1)) + int(mm.group(2)) if mm else -1

    @staticmethod
    def _cli(env: Env, *args: str, timeout: float = 15.0):
        return subprocess.run(
            [EZR_BIN, *args], input="", capture_output=True, text=True,
            env={"HOME": env.home, "TERM": "xterm-256color",
                 "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
                 "LANG": "C.UTF-8"},
            timeout=timeout)

    # -- 用例 -----------------------------------------------------------------

    def run(self) -> list[CaseResult]:
        # QA_AT_ONLY=20 → 只跑 _case_20。沙箱前台单命令 10min 上限对策
        # （v141 QA_TP_ONLY 同款）；缺省全量，结果仅含所跑用例。
        only = os.environ.get("QA_AT_ONLY", "").strip()
        if only == "16a":
            self._case_16a()
            return self.results
        idxs = ([int(x) for x in only.split(",") if x.strip().isdigit()]
                if only else range(1, 24))
        for i in idxs:
            getattr(self, f"_case_{i:02d}")()
        if not only:
            self._case_16a()
        return self.results

    def _case_01(self):
        """QA-01-01 A 对话框五字段输入确认：任务出现；详情 HTTP/4 并发/SHA-256；落盘。"""
        @self.case("QA-01-01")
        def go(env: Env):
            import hashlib
            data = expected_content(QA_FILE_SIZES["five-m.bin"])
            good_ck = hashlib.sha256(data).hexdigest()
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                # ?speed=100000：fixture 限速为每连接口径——harness 门控设计
                # 「?speed 使任务停在确定状态供稳定观察窗」。5MiB/4 chunk 下
                # 首代 4 worker 并发窗 = 首块传输时长：700000 ≈1.4s、200000
                # ≈1.7s，均窄于 add 对话框流（~6.5s）后的观测延迟，三连复跑
                # 暴露假红；100000 拉长至 ~10s。ten-m.bin 不可用（引擎对
                # 10 chunk 开 8 连接，头部恒不显「并发 4」，实测探针序列
                # 8→2→1→0）。
                add_task_via_dialog(
                    app, env, env.fixture.url("five-m.bin?speed=100000"),
                    ck_value=good_ck)
                # 规程判据 = 「任务出现在列表（等待中/下载中）」，规程无 toast
                # 判据：「已添加任务」toast 为 3s 瞬态，PTY 批量排水/插桩长
                # tick 下会漏采造成假红，不作断言（遗留清理轮 20261214-2 ①）。
                assert app.wait_for("five-m.bin", 8), "任务应出现在列表"
                # 头部「并发 4」= 活跃连接数（04-ui-conns-16），是本用例唯一
                # 时敏断言：紧随列表断言执行，静态详情断言后置。
                assert app.wait_for("并发 4", 15), "头部并发 4（配置默认生效）"
                text = app.text()
                assert_in("five-m.bin", text, "任务应出现在列表")
                d = detail_text(app)
                assert_in("HTTP", d, "类型徽标 HTTP")
                # v1.14/FR-01-100：详情类型行无并发数，并发信息由头部数据面
                # 字段承载（04-ui-conns-16）——门控下 4 worker 活跃即可观测
                assert_in("SHA-256", d, "校验算法 SHA-256")
                target = os.path.join(env.save_dir, "five-m.bin")
                wait_file_size(target, QA_FILE_SIZES["five-m.bin"], 90, app=app)
                assert_file_content(target, QA_FILE_SIZES["five-m.bin"])
            finally:
                app.graceful_quit()

    def _case_02(self):
        """QA-01-02 算法下拉（v1.32 重写）：默认 NONE 禁输入；8 项齐备；选 SHA-512 可输入。

        规程 v1.32 口径：默认选中 NONE（校验码字段清空、逐键/粘贴均不可输入）；
        下拉 8 项 = NONE + 7 算法；URL/校验码字段无占位提示、校验行无
        `Enter 选择算法` 尾注（v1.32/P3 提示信息删除）；↑↓ 移动选中即时改值，
        回 NONE 校验码实时清空；选中 SHA-512 后校验码可输入、Enter 确认收起。
        """
        @self.case("QA-01-02")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                open_add_dialog_via_cmd(app, env.fixture.url("small.bin"))
                app.send("tab", "tab", "tab", "tab")  # URL0→保存到1→并发2→下载限速3→校验4（v1.38 限速字段插入）
                # v1.32：默认 NONE + 占位提示删除（URL/校验码占位、尾注全 removed）
                assert_in("NONE", app.text(), "默认应选中 NONE（v1.32）")
                assert_not_in("位十六进制", app.text(), "占位提示应已删除（v1.32/P3）")
                assert_not_in("Enter 选择算法", app.text(), "校验行尾注应已删除（v1.32/P3）")
                app.send("enter")  # 展开下拉
                assert app.wait_for("MD5", 3), "下拉应展开"
                text = app.text()
                assert_in("NONE", text, "下拉首行应含 NONE（v1.32 八项）")
                for algo in ("MD5", "SHA-1", "SHA-224", "SHA-256",
                             "SHA-384", "SHA-512", "Adler-32"):
                    assert_in(algo, text, f"下拉应含 {algo}")
                # ↑↓ 即时改值：↓ 到 MD5 → Home 回 NONE（校验码实时清空）→
                # End 末项 Adler-32 → ↑ 到 SHA-512
                app.send("down")
                app.pump(0.2)
                app.send("home")
                app.pump(0.2)
                app.send("end")
                app.pump(0.2)
                app.send("up")
                app.pump(0.2)
                app.send("enter")  # 选中 SHA-512 并收起
                app.pump(0.3)
                # 对话框居中渲染，不在右栏详情区：用整屏断言
                assert_in("SHA-512", app.text(), "选中 SHA-512 应生效")
                # 选中 SHA-512 后校验码可输入（NONE 锁解除）
                app.send("tab")  # 校验 → 校验码
                app.type_text("ff00")
                assert_in("ff00", app.text(), "SHA-512 选中后校验码可输入")
            finally:
                app.graceful_quit()

    def _case_03(self):
        """QA-01-03（v1.32 同步）选 MD5 输入 zz/-：逐键过滤字段保持空；确认被拒必填。"""
        @self.case("QA-01-03")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                open_add_dialog_via_cmd(app, env.fixture.url("five-m.bin?speed=400000"))
                app.send("tab")
                clear_dir_prefill(app)
                app.type_text(env.save_dir)
                app.send("tab", "tab", "tab")    # 保存到1 → 并发2 → 下载限速3 → 校验4（v1.38）
                app.send("enter")               # 展开下拉
                app.send("home")                # NONE（基点）
                app.send("down")                # MD5（v1.32 表序：NONE 后第 1）
                app.send("enter")               # 选中 MD5 并收起（焦点留 3）
                app.send("tab")                 # 校验4 → 校验码5（v1.38）
                app.type_text("zz" + "-" * 30)
                app.pump(0.3)
                # 非法字符逐键拒绝：字段保持空；v1.32 占位提示已删除——
                # 以「无 hex 进入字段」为空判据（toast/字段渲染无残留值）
                assert_not_in("位十六进制（可留空）", app.text(),
                              "占位提示应已删除（v1.32/P3）")
                app.send("enter")
                # v1.32 必填：MD5 空校验码确认被拒——toast 逐字 + 对话框未关闭
                assert app.wait_for("MD5 校验码不可为空", 5), \
                    "空校验码确认应被拒（v1.32 必填）"
                assert_in("添加任务：HTTP(S)", app.text(), "对话框未关闭")
            finally:
                app.graceful_quit()

    def _case_04(self):
        """QA-01-04 位数不符（v1.32：算法显式选择，无「默认 SHA-256」）：均报错。"""
        @self.case("QA-01-04")
        def go(env: Env):
            # v1.32：NONE 为默认——SHA-256/MD5 都须在下拉显式选择
            # （Home 归 NONE 基点后 ↓×N：MD5=1、SHA-256=4）
            for downs, want, wrong in ((4, "64", "b" * 32), (1, "32", "c" * 64)):
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    open_add_dialog_via_cmd(app, env.fixture.url("small.bin"))
                    app.send("tab", "tab", "tab", "tab")  # 焦点至校验字段（校验4，v1.38）
                    app.send("enter")              # 展开下拉
                    app.send("home")               # NONE 基点
                    app.send(*(["down"] * downs))  # → SHA-256 / MD5
                    app.send("enter")              # 选中并收起
                    app.send("tab")                # 焦点至校验码
                    app.type_text(wrong)
                    app.send("enter")
                    assert app.wait_for("位十六进制", 5), \
                        f"位数不符应报错（期望 {want} 位）"
                    assert_in("添加任务：HTTP(S)", app.text(), "对话框应保持打开")
                finally:
                    app.graceful_quit()

    def _case_05(self):
        """QA-01-05（v1.32 三臂）①NONE 直接确认=无校验；②MD5 留空被拒；③大写 MD5 小写前缀。"""
        @self.case("QA-01-05")
        def go(env: Env):
            # ① 默认 NONE 直接确认（校验码禁输入）→ 任务创建、详情「无校验」
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("five-m.bin?speed=400000"))
                assert app.wait_for("（无校验）", 30), "NONE 应无校验完成"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise
            # ② 选 MD5 留空确认 → 提交被拒 toast（v1.32 必填）
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                open_add_dialog_via_cmd(app, env.fixture.url("small.bin"))
                app.send("tab", "tab", "tab", "tab", "enter")  # 展开下拉（校验4，v1.38）
                app.send("home")                        # NONE 基点
                app.send("down")                        # MD5
                app.send("enter")                       # 选中并收起（焦点留 3）
                app.send("tab")                         # 校验3 → 校验码4
                app.send("enter")                       # 校验码留空确认（被拒）
                assert app.wait_for("MD5 校验码不可为空", 5), \
                    "MD5 留空应被拒（v1.32 必填）"
                assert_in("添加任务：HTTP(S)", app.text(), "对话框应保持打开")
                app.send("esc")
                app.pump(0.3)
            finally:
                app.graceful_quit()
            # ③ 大写 MD5 → 小写前缀
            # 用限速 ten-m（25s 窗口）：1KB 文件秒完成会使「（待校验）」
            # 状态断言与完成竞速（实测偶发 F）；断言须落在稳定下载中段。
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                open_add_dialog_via_cmd(app, env.fixture.url("ten-m.bin?speed=400000"))
                app.send("tab", "tab", "tab", "tab", "enter")  # 展开校验下拉（校验4，v1.38）
                app.send("home")
                app.send("down")  # MD5（v1.32 表序）
                app.pump(0.2)
                app.send("enter")
                app.pump(0.3)
                app.send("tab")
                app.type_text(MD5_UPPER)
                app.send("enter")
                # 创建后详情校验行立即渲染小写前缀（toast 会被完成 toast 竞速覆盖）
                assert app.wait_for(MD5_UPPER.lower()[:10], 10), \
                    "校验行应显示小写前缀 d869db7f"
                assert_in("（待校验）", app.text(), "应处于待校验状态")
            finally:
                app.graceful_quit()

    def _case_06(self):
        """QA-01-06 并发字段 留空/0/abc：均建任务且默认并发 8 生效。

        v1.51/v1.62 同步（FR-05-05：默认 4→8、范围 1–64→1–128）。可达成
        主链断言口径（规程标题“回退默认 8” + 实现 conns_from_input +
        planner_hard 加固测试三方一致）：任务建成功 + 注册表落盘
        concurrency = 8 + 数据面活跃连接 > 0（下载中）。

        偏差登记（handoff 待批）：①规程行 06 “头部数据面显示「并发 8」”
        在 5 MB 文件下不可达——v1.62 动态分段斜坡（assign 對最大段对半
        + min_split 钳制）使小文件初始仅 3–5 活跃连接且下载完成前难达
        上限（planner_hard 已钉死该斜坡行为为预期）；②Gherkin 场景
        06 “详情显示并发数 8” 措辞沿 v1.14/FR-01-100（详情行无并发）
        已陈旧；③边界值 129 经对话框不可达（CAP_CONNS_DIGITS = 2，
        逐字输入重启录入后 = "9"）。
        """
        @self.case("QA-01-06")
        def go(env: Env):
            for idx, conns in enumerate(("", "0", "abc")):
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    add_task_via_dialog(
                        app, env,
                        env.fixture.url(
                            f"five-m.bin?swapsize={5000000 + idx}&speed=400000"),
                        conns=conns)
                    assert app.wait_for("下载中", 8), f"conns={conns!r} 应建任务"
                    # 数据面活跃连接 > 0（下载中，v1.13 数据面口径；轮询
                    # 正则因 wait_for 仅支持字面量，用有界轮询窗口）
                    deadline = time.time() + 15.0
                    active = False
                    while time.time() < deadline:
                        app.pump(0.1)
                        if re.search(r"并发 [1-9]", app.text()):
                            active = True
                            break
                    assert active, \
                        f"conns={conns!r} 头部应显示活跃并发（数据面）"
                    # 默认并发 8 生效 = 注册表落盘 concurrency（磁盘产物，
                    # harness 端到端口径允许）；数据面全量 8 活跃受斜坡
                    # 语义限制不在小文件窗口内断言（偏差已登记）
                    reg = os.path.join(env.home, ".ezr", "state", "registry.json")
                    assert file_bytes(reg) is not None, "注册表应落盘"
                    data = json.loads(open(reg, encoding="utf-8").read())
                    tasks = data.get("tasks", [])
                    assert tasks and tasks[0].get("concurrency") == 8, \
                        f"conns={conns!r} 默认并发应回退 8（FR-05-05），实得 " \
                        f"{tasks[0].get('concurrency') if tasks else '无任务'}"
                    app.graceful_quit()
                except Exception:
                    app.graceful_quit()
                    raise

    def _case_07(self):
        """QA-01-07 URL 无协议/ftp:///本地路径：toast 报错且列表不新增。

        D44 迁移同步：命令窗口对非 http(s)/非 .torrent 输入直接开错误窗口，
        对话框级 URL 校验的可达路径 = 对话框内改写 URL 字段后确认。
        """
        @self.case("QA-01-07")
        def go(env: Env):
            for bad in ("www.fixture.local/file.bin", "ftp://fixture.local/file",
                        "/etc/hosts"):
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    open_add_dialog_via_cmd(app, DUMMY_URL)
                    clear_url_prefill(app)
                    app.type_text(bad)
                    app.send("enter")
                    assert app.wait_for("仅支持 http", 5), \
                        f"{bad!r} 应报仅支持 http/https"
                    assert_not_in("已添加任务", app.text())
                    assert self._task_count(app) == 0, "列表不应新增任务"
                    app.graceful_quit()
                except Exception:
                    app.graceful_quit()
                    raise

    def _case_08(self):
        """QA-01-08 文件名推导三级：CD filename= / URL 末段 / CD+URL 末段空。"""
        @self.case("QA-01-08")
        def go(env: Env):
            with open(os.path.join(env.fixture_root, "cd1.bin"), "wb") as f:
                f.write(expected_content(400_000))
            # ① CD filename=report.pdf
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("cd1.bin?cd=report.pdf&speed=800000"))
                assert app.wait_for("report.pdf", 8), "CD filename 应生效"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise
            # ② 无 CD，URL 末段 dataset.tar.gz
            with open(os.path.join(env.fixture_root, "dataset.tar.gz"), "wb") as f:
                f.write(b"")

            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("dataset.tar.gz?speed=800000"))
                assert app.wait_for("dataset.tar.gz", 8), "URL 末段应生效"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise
            # ③ URL 末段为空 + CD archive.iso：fixture 无法对 "/" 路径出内容，
            # 用动态端口 QA 小服务器提供 CD 头（QA 工具入口）
            import threading
            from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

            class CdHandler(BaseHTTPRequestHandler):
                def do_GET(self):
                    self.send_response(200)
                    self.send_header("Content-Disposition",
                                     'attachment; filename="archive.iso"')
                    self.send_header("Content-Length", "200000")
                    self.end_headers()
                    try:
                        self.wfile.write(expected_content(200_000))
                    except OSError:
                        pass

                def log_message(self, *a):
                    pass

            srv = ThreadingHTTPServer(("127.0.0.1", 0), CdHandler)
            port = srv.server_address[1]
            threading.Thread(target=srv.serve_forever, daemon=True).start()
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, f"http://127.0.0.1:{port}/?speed=800000")
                assert app.wait_for("archive.iso", 10), \
                    "URL 末段为空时应取 CD 名"
            finally:
                app.graceful_quit()
                srv.shutdown()

    def _case_09(self):
        """QA-01-09 CD 缺失且两级 URL 末段均空：download-<数字时间戳>。"""
        @self.case("QA-01-09")
        def go(env: Env):
            import re
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("?speed=800000"))
                assert app.wait_for("download-", 8), "应回退 download- 前缀"
                m = re.search(r"download-(\d+)", app.text())
                assert m and len(m.group(1)) >= 10, \
                    f"应为 download-<数字时间戳>: {m.group(0) if m else '?'}"
            finally:
                app.graceful_quit()

    def _case_10(self):
        """QA-01-10 预置同名文件后添加同名任务：新目标 report.pdf.1，原文件未变。"""
        @self.case("QA-01-10")
        def go(env: Env):
            original = b"ORIGINAL-CONTENT-MUST-NOT-CHANGE"
            with open(os.path.join(env.fixture_root, "cd1.bin"), "wb") as f:
                f.write(expected_content(400_000))
            with open(os.path.join(env.save_dir, "report.pdf"), "wb") as f:
                f.write(original)
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("cd1.bin?cd=report.pdf&speed=800000"))
                assert app.wait_for("report.pdf.1", 10), "新目标应为 report.pdf.1"
                with open(os.path.join(env.save_dir, "report.pdf"), "rb") as f:
                    assert f.read() == original, "原文件字节不应改变"
            finally:
                app.graceful_quit()

    def _case_11(self):
        """QA-01-11（v1.35 重写；20261109 裁决：预填断言双锚口径）预填 + 解析顺序 + 归一。"""
        @self.case("QA-01-11")
        def go(env: Env):
            cfg_dir = os.path.join(env.home, "cfgdl")
            input_dir = os.path.join(env.home, "inputdl")
            tilde_dir = os.path.join(env.home, "qadl-docs")
            rel_dir = os.path.join(env.home, "qadl-rel", "sub")
            # 预填断言双锚口径（操作者 20261109 chat 裁决「应使用能保证产品准确性
            # 和正确性的做法」）：①全路径锚——短绝对路径在字段可视宽内整值渲染，
            # 屏幕文本逐字符断言预填值（准确性）；②截断渲染锚——深路径（env.home
            # 派生）屏幕呈「…头截断」窗口，锚可见尾部两段（显示行为不失真）+
            # 落盘证据锁确认链（正确性）。单锚不覆盖另一面，双锚并用。
            short_dir = "/tmp/ezr-qa11-cfgdl"

            def manual_add(url: str, dir_text: str, before_confirm=None) -> None:
                open_add_dialog_via_cmd(app, url)
                app.send("tab")
                if dir_text:
                    # v1.38/D62：字段打开即预填配置链值——显式输入前先清空
                    clear_dir_prefill(app)
                    app.type_text(dir_text)
                if before_confirm is not None:
                    before_confirm()
                app.send("enter")
                app.pump(0.5)

            # ③ 无输入无配置 → 预填 ~/Downloads，留空确认落同（目录留空语义）
            app = EzrApp(env.home, save_dir=None)
            try:
                manual_add(env.fixture.url("small.bin"), "",
                           before_confirm=lambda: assert_in(
                               os.path.join(os.path.basename(env.home), "Downloads"),
                               app.text(),
                               "保存目录字段应预填默认下载目录（尾部两段锚：深路径截断渲染下默认链可见）"))
                assert app.wait_for("（无校验）", 30), "应无校验完成"
                assert file_bytes(os.path.join(env.home, "Downloads", "small.bin")) \
                    is not None, "无输入无配置应落 ~/Downloads"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise
            # ② 无输入 + 配置 download_dir → 对话框预填 cfg_dir，留空确认落同
            env.write_config(f'[common]\ndownload_dir = "{cfg_dir}"\n')
            app = EzrApp(env.home, save_dir=None)
            try:
                open_add_dialog_via_cmd(app, env.fixture.url("small.bin?r=1"))
                app.send("tab")
                # 截断渲染行为锚（20261109 裁决后保留为有意深路径用例）：
                # 字段对超长路径做「…头截断」，尾部两段（<home basename>/cfgdl）
                # 恒在可见窗内且足以锁定配置链预填；确认链正确性由落盘证据锚定
                assert_in(os.path.join(os.path.basename(env.home), "cfgdl"),
                          app.text(),
                          "保存目录字段应预填配置 download_dir（v1.38/D62②）")
                app.send("enter")
                assert app.wait_for("（无校验）", 30)
                assert file_bytes(os.path.join(cfg_dir, "small.bin")) is not None, \
                    "配置 download_dir 应生效（自动创建）"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise
            # ②全 短绝对路径配置 → 预填完整值逐字符可见（20261109 裁决恢复的全路径断言）
            shutil.rmtree(short_dir, ignore_errors=True)
            env.write_config(f'[common]\ndownload_dir = "{short_dir}"\n')
            app = EzrApp(env.home, save_dir=None)
            try:
                manual_add(env.fixture.url("small.bin?r=5"), "",
                           before_confirm=lambda: assert_in(
                               short_dir, app.text(),
                               "保存目录字段应完整预填配置 download_dir 全路径（短路径整值可视）"))
                assert app.wait_for("（无校验）", 30)
                assert file_bytes(os.path.join(short_dir, "small.bin")) is not None, \
                    "短路径配置 download_dir 应生效（自动创建）"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise
            finally:
                shutil.rmtree(short_dir, ignore_errors=True)
            # ① 输入目录优先 + ④ 目录不存在自动创建
            app = EzrApp(env.home, save_dir=None)
            try:
                manual_add(env.fixture.url("small.bin?r=2"),
                           os.path.join(input_dir, "sub", "created"))
                assert app.wait_for("（无校验）", 30)
                assert file_bytes(
                    os.path.join(input_dir, "sub", "created", "small.bin")) \
                    is not None, "输入目录应优先且自动创建"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise
            # ④ ~ 前缀展开主目录（D62 归一；pty 子进程 HOME=env.home）
            app = EzrApp(env.home, save_dir=None)
            try:
                manual_add(env.fixture.url("small.bin?r=3"), "~/qadl-docs")
                assert app.wait_for("（无校验）", 30)
                assert file_bytes(os.path.join(tilde_dir, "small.bin")) is not None, \
                    "~/ 输入应展开为 <主目录>/qadl-docs（字面 ~ 目录不得出现）"
                assert file_bytes(os.path.join(env.home, "~", "qadl-docs",
                                               "small.bin")) is None, \
                    "不得在主目录下生成字面 ~/qadl-docs 目录"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise
            # ⑤ 相对路径按创建时工作目录转绝对（pty 子进程 cwd = 隔离 HOME）
            app = EzrApp(env.home, save_dir=None)
            try:
                manual_add(env.fixture.url("small.bin?r=4"), "qadl-rel/sub")
                assert app.wait_for("（无校验）", 30)
                assert file_bytes(os.path.join(rel_dir, "small.bin")) is not None, \
                    "相对输入应按启动 cwd（隔离 HOME）转绝对落盘"
                app.graceful_quit()
            except Exception:
                app.graceful_quit()
                raise

    def _case_12(self):
        """QA-01-12 CLI 创建任务：-x 算法=码 依次 SHA-256/MD5/Adler-32（大小写不敏感）。"""
        @self.case("QA-01-12")
        def go(env: Env):
            for i, (xarg, algo) in enumerate(
                (("sha256=" + "a" * 64, "SHA-256"),
                 ("MD5=" + "b" * 32, "MD5"),
                 ("ADLER32=" + "00112233", "Adler-32"))):
                app = EzrApp(env.home, save_dir=env.save_dir,
                             args=[env.fixture.url(f"small.bin?algo={i}"),
                                   "-d", env.save_dir, "-x", xarg])
                try:
                    # 小文件瞬时完成，「已添加」toast 会被校验结果覆盖：
                    # 以详情/列表常驻的算法名行为锚
                    assert app.wait_for(algo, 10), f"详情算法应 {algo}"
                    app.graceful_quit()
                except Exception:
                    app.graceful_quit()
                    raise

    def _case_13(self):
        """QA-01-13 CLI -x 非法（裸码/sha3=/md5=64位）：非零退出+报错，无任务。"""
        @self.case("QA-01-13")
        def go(env: Env):
            for xarg, why in (("deadbeef", "形式"),
                              ("sha3=" + "a" * 64, "无法识别"),
                              ("md5=" + "a" * 64, "位数")):
                r = self._cli(env, env.fixture.url("small.bin"),
                              "-d", env.save_dir, "-x", xarg)
                assert r.returncode != 0, f"-x {xarg!r} 应非零退出"
                assert "-x 参数非法" in r.stderr, \
                    f"-x {xarg!r} 应报参数非法（{why}）: {r.stderr!r}"
            # 无任务创建：注册表不存在或无任务
            reg = os.path.join(env.home, ".ezr", "state", "registry.json")
            if file_bytes(reg) is not None:
                text = open(reg, encoding="utf-8").read()
                assert '"tasks": []' in text.replace(" ", "") or \
                    "small.bin" not in text, "不应创建任务"

    def _case_14(self):
        """QA-01-14 CLI -c 0/129/abc：非零退出+并发数非法报错；无任务创建。

        v1.51/v1.62 同步：范围 1–128 后边界值 65 → 129（规程现行口径）。
        """
        @self.case("QA-01-14")
        def go(env: Env):
            for cval in ("0", "129", "abc"):
                r = self._cli(env, env.fixture.url("small.bin"),
                              "-d", env.save_dir, "-c", cval)
                assert r.returncode != 0, f"-c {cval} 应非零退出"
                assert "并发数非法" in r.stderr, \
                    f"-c {cval} 应报并发数非法: {r.stderr!r}"

    def _case_15(self):
        """QA-01-15 CLI 好 URL+非法 URL 同时给出：非零退出；合法 URL 亦未创建。"""
        @self.case("QA-01-15")
        def go(env: Env):
            r = self._cli(env, env.fixture.url("small.bin"),
                          "not-a-url", "-d", env.save_dir)
            assert r.returncode != 0, "含非法 URL 应非零退出"
            assert "仅支持" in r.stderr or "非法" in r.stderr or "http" in r.stderr, \
                f"应报 URL 非法: {r.stderr!r}"
            reg = os.path.join(env.home, ".ezr", "state", "registry.json")
            if file_bytes(reg) is not None:
                text = open(reg, encoding="utf-8").read()
                assert "small.bin" not in text, "合法 URL 亦不应创建（全部拒绝）"

    def _case_16(self):
        """QA-01-16 重复添加同 URL+同目录：toast「任务已存在」；列表数量不变。"""
        @self.case("QA-01-16")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("five-m.bin?speed=500000"))
                assert app.wait_for("已添加任务", 6)
                n1 = self._task_count(app)
                assert n1 == 1, f"首次添加后任务数 1: {n1}"
                # 再次添加相同 URL 与目录
                open_add_dialog_via_cmd(app, env.fixture.url("five-m.bin?speed=500000"))
                app.send("tab")
                clear_dir_prefill(app)
                app.type_text(env.save_dir)
                app.send("enter")
                app.pump(0.5)
                assert app.wait_for("任务已存在", 5), "应 toast 任务已存在"
                n2 = self._task_count(app)
                assert n2 == 1, f"列表数量应不变: {n1}→{n2}"
            finally:
                app.graceful_quit()

    def _case_16a(self):
        """QA-01-16a CLI 同 URL 二次添加（bug27 判重 CLI 臂）：toast ⚠ 已存在、不创建。

        v1.43/bug27：判重谓词 = 同 URL（与保存目录无关）；CLI 无对话框/错误窗口
        载体，toast 语义沿 FR-01-80 ⚠ 前缀（src/app/cli.rs add_cli_task 判重臂）。
        """
        @self.case("QA-01-16a")
        def go(env: Env):
            url = env.fixture.url("five-m.bin?speed=500000")
            app = EzrApp(env.home, save_dir=env.save_dir, args=[url, "-d", env.save_dir])
            try:
                assert app.wait_for("已添加任务", 6), "CLI 首次添加应成功"
                n1 = self._task_count(app)
                assert n1 == 1, f"首次添加后任务数应为 1: {n1}"
            finally:
                app.graceful_quit()
            app2 = EzrApp(env.home, save_dir=env.save_dir,
                          args=[url, "-d", env.save_dir])
            try:
                assert app2.wait_for("该链接的任务已存在", 6), "CLI 同 URL 应 toast 判重"
                assert_in("⚠ 该链接的任务已存在", app2.text(),
                          "CLI toast 沿 FR-01-80 ⚠ 前缀")
                n2 = self._task_count(app2)
                assert n2 == 1, f"同目录判重后列表数量应不变: {n2}"
                assert_not_in("已添加任务", app2.text(), "不应出现已添加 toast")
            finally:
                app2.graceful_quit()
            app3 = EzrApp(env.home, save_dir=env.save_dir,
                          args=[url, "-d", os.path.join(env.save_dir, "other")])
            try:
                assert app3.wait_for("该链接的任务已存在", 6), \
                    "异目录同 URL 同样判重命中（bug27 与目录无关）"
                n3 = self._task_count(app3)
                assert n3 == 1, f"异目录判重后列表数量应不变: {n3}"
            finally:
                app3.graceful_quit()

    def _case_17(self):
        """QA-01-17 bracketed paste 粘贴 200 字符 URL：完整显示；确认创建成功。"""
        @self.case("QA-01-17")
        def go(env: Env):
            # 平铺长文件名（子路径会因 fixture 根目录无该子目录而 404）
            long_name = "p" * 170 + ".bin"
            url = env.fixture.url(f"{long_name}?speed=800000")
            assert len(url) >= 200, f"URL 应 ≥200 字符: {len(url)}"
            with open(os.path.join(env.fixture_root, long_name), "wb") as f:
                f.write(b"0" * 1024)
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                open_add_dialog_via_cmd(app, DUMMY_URL)
                clear_url_prefill(app)
                os.write(app.fd, b"\x1b[200~")
                app.pump(0.02)
                os.write(app.fd, url.encode())
                app.pump(0.02)
                os.write(app.fd, b"\x1b[201~")
                app.pump(0.3)
                app.pump(0.6)
                assert_in(url[-40:], app.text(), "字段应完整显示粘贴内容（尾部可见）")
                app.send("tab")
                clear_dir_prefill(app)
                app.type_text(env.save_dir)
                app.send("enter")
                # 小文件瞬时完成：「已添加」toast 会被完成 toast 覆盖，
                # 以「已完成 (1)」页签计数断言创建成功（v1.13 页签行口径）
                assert app.wait_for("已完成 (1)", 15), "粘贴 URL 确认后应创建成功"
            finally:
                app.graceful_quit()

    def _case_18(self):
        """QA-01-18 仅添加按钮（FR-01-103/D28/D29）：按钮行、焦点序、落态、toast、校验链。

        ①按钮行 [ 立即下载 ] [ 仅添加 ] [ 取消 ]，对话框无底部操作提示行
        （v1.30/FR-01-107：验无 Enter 立即下载 等提示文字，交互说明收敛帮助窗口），
        Tab 环绕可达三钮（焦点 8/9/10，Add nfocus=11，D111 Cookies 盒顺延）；②合法 URL 激活「仅添加」：
        任务创建且状态「已暂停」、不占槽位不下载（下载槽位 0/5、目标文件与
        .downloading 未落盘）、toast 含「已添加任务」与「已暂停，按空格开始下载」
        （D29 钦定）；③空格后转「等待中/下载中」并开始传输；④非法 URL 激活
        「仅添加」：toast 报错 URL 非法、对话框保持、无任务创建。

        焦点序：从保存到字段（焦点 1）Tab×8 至仅添加钮（焦点 9，D111）；落态为确定
        性判据（Tab 数错则任务会立即下载，断言必红）。
        """
        @self.case("QA-01-18")
        def go(env: Env):
            # ① 按钮行与提示行
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                open_add_dialog_via_cmd(app, DUMMY_URL)
                text = app.text()
                for btn in ("[ 立即下载 ]", "[ 仅添加 ]", "[ 取消 ]"):
                    assert_in(btn, text, f"按钮行应含 {btn}（FR-01-103）")
                # v1.30/FR-01-107：对话框无底部操作提示行（交互说明收敛帮助窗口）
                assert_not_in("Enter 立即下载", text, "提示行应已删除（v1.30/P3）")
                # Tab 环绕：焦点从 URL 起经全部字段与三钮后回到首字段
                app.send(*(["tab"] * 11))
                app.pump(0.2)
                assert_in("添加任务：HTTP(S)", app.text(), "Tab×11 后应环绕回 URL 字段（对话框仍开，nfocus=11，D111）")
                app.send("esc")
                app.pump(0.3)
                # ② 合法 URL + 仅添加
                target = os.path.join(env.save_dir, "one-m.bin")
                open_add_dialog_via_cmd(app, env.fixture.url("one-m.bin?speed=200000"))
                app.send("tab")
                clear_dir_prefill(app)
                app.type_text(env.save_dir)
                app.send(*(["tab"] * 8))  # 焦点 1（保存到）→ 9（仅添加，D111 八站顺延）
                app.send("enter")
                assert app.wait_for("已添加任务", 6), "应 toast 已添加任务（D29）"
                text = app.text()
                assert_in("已暂停，按空格开始下载", text, "toast 应含 D29 钦定文案")
                assert_in("one-m.bin", text, "任务应出现在列表")
                assert_in("已暂停", text, "仅添加任务应落「已暂停」（D28）")
                assert_in("下载槽位 0/5", text, "仅添加不占下载槽位")
                assert file_bytes(target) is None, "目标文件不应落盘（未发起传输）"
                assert file_bytes(target + ".downloading") is None, \
                    ".downloading 不应落盘（未发起传输）"
                # ③ 空格开始下载。恢复 toast 双臂在首个请求即时完成探测的场景
                #    会被紧随的探测结果 toast 同帧覆盖（engineering.md 探针秒败
                #    纪律：瞬时 toast 不可稳定观察）——锚定持久状态迁移证据：
                #    任务离开已暂停（重新排队）→ 开始传输 → 落盘完整。
                app.send("space")
                assert app.wait_gone("[已暂停]", 6), \
                    "空格后任务应离开已暂停（重新排队，v1.21）"
                assert app.wait_for("下载中", 10), "空格后应开始传输"
                wait_file_size(target, QA_FILE_SIZES["one-m.bin"], 60, app=app)
                # 等完成终态（（无校验）+ 槽位释放）再退出：中途 Q 会按 sidecar
                # 周期落盘口径恢复为重新下载（FR-01-22 合同行为），污染 ④ 的
                # 「不应有任务获槽」断言基线。
                assert app.wait_for("下载槽位 0/5", 15), "完成后应释放槽位"
            finally:
                app.graceful_quit()
            # ④ 非法 URL + 仅添加：校验链与立即下载一致
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                open_add_dialog_via_cmd(app, DUMMY_URL)
                app.send(*(["bs"] * len(DUMMY_URL)))  # 清空预填再注入 ftp URL（对话框级校验）
                app.type_text("ftp://example.invalid/file.bin")
                app.send(*(["tab"] * 8))  # URL0 → 立即下载(8)（D111 顺延）
                app.send("enter")
                app.pump(0.5)
                text = app.text()
                assert_in("添加任务：HTTP(S)", text, "对话框应保持打开（校验拒绝不关闭）")
                assert_in("仅支持 http", text, "应报仅支持 http/https（校验链与立即下载一致）")
                assert_not_in("已添加任务", text, "不应创建任务")
                assert_in("下载槽位 0/5", text, "不应有任务获槽")
            finally:
                app.graceful_quit()

    def _case_19(self):
        """QA-01-19（v1.30/FR-01-01 注记）URL 输入自动回填默认并发与 Esc 取消。

        规程口径：开框并发留空 → 逐字输入合法 URL → 并发字段自动回填 8
        （HTTP 默认，v1.51/v1.62 FR-05-05：默认 4→8；BT 20 为 phase-02
        预留）→ 手动改 6 后继续改 URL 不再被回填（仅未手动改过时同步）
        → Esc 关闭对话框且无任务创建。
        """
        @self.case("QA-01-19")
        def go(env: Env):
            import re
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                open_add_dialog_via_cmd(app, DUMMY_URL)
                # 逐字输入合法 URL（type_text 即逐字注入）：并发自动回填 8
                app.type_text(env.fixture.url("small.bin"))
                app.pump(0.3)
                assert re.search(r"并发\s*>\s*8\b", app.text()), \
                    "URL 输入后并发应自动回填 8（v1.51/FR-05-05）"
                # 手动改 6：URL → 保存到 → 并发，退格清回填值再输入
                app.send("tab", "tab")  # URL0 → 保存到1 → 并发2
                app.send("bs")
                app.type_text("6")
                app.pump(0.2)
                assert re.search(r"并发\s*>\s*6\b", app.text()), "并发应改为 6"
                # 继续修改 URL：回 URL 字段（BackTab×2）删尾字重输 → 并发保持 6
                os.write(app.fd, b"\x1b[Z\x1b[Z")  # BackTab×2：并发 → 保存到 → URL
                app.pump(0.2)
                app.send("bs")
                app.type_text("n")
                app.pump(0.3)
                assert re.search(r"并发\s*>\s*6\b", app.text()), \
                    "手动改过并发后改 URL 不应再回填（仅未手动改过时同步）"
                # Esc 取消：对话框关闭、无任务创建
                app.send("esc")
                app.pump(0.4)
                assert_not_in("添加任务：HTTP(S)", app.text(), "对话框应关闭")
                assert_in("正在下载 (0) │ 已完成 (0)", app.text(), "无任务创建")
            finally:
                app.graceful_quit()


    def _case_20(self):
        """QA-01-20（v1.41 修订同步；v1.45 剪行同步）任务级限速键预填 fmt 规范化 + 键入规范化。

        规程 v1.40/v1.41 口径：config task_max_download_speed 现行 Examples 行——
        "2 MiB/s" → 预填 `2 MiB/s`；2000000（裸整数）→ `2000000 B/s`；无上传限速
        字段行（v1.40 退役）；限速字段无占位提示；键入即规范化（500k → `500 KiB/s`）。
        主行（2 MiB/s）确认创建（改输 500k → 任务限速 512000）；其余行
        预填断言后 Esc（有效性由 TP-10 实跑承载，此处不重复计时断言）。
        v1.45 剪行同步（FR-02-35/D70）：原「"2 MB/s" 旧写法 → 回退 0 → 预填 0」行
        随回退臂退役剪除——旧写法 config 值现在启动失败并报错（TP-04 v1.12 实跑
        承载），对话框预填臂不可达（feature 行剪除留痕，场景序号不重排）。
        """
        @self.case("QA-01-20")
        def go(env: Env):
            import re
            import subprocess
            rows = (
                ("2 MiB/s", "2 MiB/s"),
                ("2000000", "2000000 B/s"),
            )
            for seq, (cfgval, prefill) in enumerate(rows):
                env.write_config(
                    f'[common]\ntask_max_download_speed = "{cfgval}"\n')
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    open_add_dialog_via_cmd(
                        app, env.fixture.url(f"five-m.bin?speed=900000&cd=a20_{seq}"))
                    text = app.text()
                    assert re.search(rf"下载限速\s*>\s*{re.escape(prefill)}\b", text), \
                        f"config {cfgval!r} 预填应 fmt 为 {prefill!r}"
                    assert_not_in("上传限速", text, "上传限速字段应已退役（v1.40）")
                    if seq == 0:
                        # 键入即规范化：URL0 →(Tab×3) 下载限速3，清预填 → 500k →
                        # `500 KiB/s`（打开焦点 URL0；上传限速退役后下载限速 = Tab×3）
                        app.send(*(["tab"] * 3))
                        for _ in range(16):
                            app.send("bs")
                        app.type_text("500k")
                        app.pump(0.3)
                        assert re.search(r"下载限速\s*>\s*500 KiB/s", app.text()), \
                            "键入 500k 应即规范化显示 500 KiB/s"
                        # 确认创建（下载限速3 → 立即下载7 = Tab×4）
                        app.send(*(["tab"] * 4))
                        app.send("enter")
                        assert app.wait_for("已添加任务", 6), "主行应创建成功"
                    else:
                        app.send("esc")
                        app.pump(0.3)
                finally:
                    app.graceful_quit()

    def _case_21(self):
        """QA-01-21（v1.40 新增）并发字段满容量重启录入口径。

        规程：输入 64（满 2 位）→ 末尾键入 8 = 清空重输（显示 8）；中位
        键入被忽略（不插不动）；末尾满容量粘贴数字串 = 清空后录入粘贴值
        2 位封顶（789 → 78）。产品单测锚：dialog_keys 满容量重启条目
        （bug21 轮），本用例为端到端 UI 层同口径验证。
        """
        @self.case("QA-01-21")
        def go(env: Env):
            import re
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                open_add_dialog_via_cmd(app, env.fixture.url("three-m.bin?speed=400000"))
                app.send("tab", "tab")  # URL0 → 保存到1 → 并发2
                app.send("bs", "bs")
                app.type_text("64")
                app.pump(0.2)
                assert re.search(r"并发\s*>\s*64\b", app.text()), "应输入 64"
                # 末尾满 2 位键入 = 清空重输
                app.type_text("8")
                app.pump(0.2)
                assert re.search(r"并发\s*>\s*8\b", app.text()), \
                    "末尾满容量键入应清空重输（显示 8）"
                assert_not_in("并发 > 64", app.text(), "清空重输后不应残留 64")
                # 中位键入被忽略的 Gherkin 前提 = 字段已满 2 位（feature
                # 01-add-task-21 When「且字段已满 2 位」；产品单测锚
                # 「满容量非行尾不重启不插入」）——先补一位回到满容量再验
                app.type_text("6")
                app.pump(0.2)
                app.send("left")
                app.type_text("5")
                app.pump(0.2)
                assert re.search(r"并发\s*>\s*86\b", app.text()), \
                    "中位键入应被忽略（满容量中位不动不插）"
                # 光标归行尾后粘贴 789：清空重输 + 2 位封顶 = 78。
                # 对话框文本字段无 End 键处理（产品 KeyCode::End 仅 trackers
                # 列表，QA 终验轮实测归位无效 → 粘贴 cur_end 判定恒假被忽略），
                # 用 Right 逐格归位（文本字段支持的光标键）
                for _ in range(2):
                    app.send("right")
                os.write(app.fd, b"\x1b[200~")
                app.pump(0.02)
                os.write(app.fd, b"789")
                app.pump(0.02)
                os.write(app.fd, b"\x1b[201~")
                app.pump(0.3)
                app.pump(0.4)
                text = app.text()
                assert re.search(r"并发\s*>\s*78\b", text), \
                    f"粘贴应清空重输且 2 位封顶（78）: {text[:120]!r}"
                assert_not_in("并发 > 789", text, "粘贴第三位应被钳制")
                app.send("esc")
                app.pump(0.3)
                assert_in("正在下载 (0) │ 已完成 (0)", app.text(), "Esc 后无任务创建")
            finally:
                app.graceful_quit()

    # -- Cookies 盒与 D118 滚动条量化（QA-01-22/23，v1.52/v1.53 runner 可执行化）--

    @staticmethod
    def _cells(app: EzrApp, y: int) -> list[str]:
        """整行 buffer 单元格序列（CJK 宽字符使 display 串列位漂移——
        几何读数一律走 buffer 列空间，notes/testing.md 既定纪律）。"""
        return [app.screen.buffer[y][x].data or "" for x in range(app.screen.columns)]

    @classmethod
    def _cookies_box(cls, app: EzrApp) -> "tuple[int, int] | None":
        """定位 Cookies 盒：返回（标题行行号，右边框 ╮ 列号）0 基（buffer 列空间）。

        标题行 = 盒顶边框行（含 ` Cookies `）；盒高 6 行（v1.61/D118：外框
        6 行可视 4 行，track_len=2 全交互面）。未打开对话框返回 None。
        """
        for i in range(app.screen.lines):
            if " Cookies " in "".join(cls._cells(app, i)):
                cells = cls._cells(app, i)
                if "╮" in cells:
                    return i, len(cells) - 1 - cells[::-1].index("╮")
        return None

    @staticmethod
    def _paste(app: EzrApp, text: str) -> None:
        """bracketed paste 注入（对焦点字段；QA-01-17 同款三段式）。"""
        os.write(app.fd, b"\x1b[200~")
        app.pump(0.02)
        os.write(app.fd, text.encode())
        app.pump(0.02)
        os.write(app.fd, b"\x1b[201~")
        app.pump(0.3)

    @staticmethod
    def _alt_enter(app: EzrApp) -> None:
        """ALT+ENTER 单次写入（ESC+\\r 同帧到达示 Alt 修饰；拆写会被解析为 Esc+Enter）。"""
        os.write(app.fd, b"\x1b\r")
        app.pump(0.15)

    def _case_22(self):
        """QA-01-22 Cookies 盒形态与编辑 + D118 小盒滚动条量化口径。

        74×19 居中 + Cookies 盒外框 6 行（可视 4 行）+ 按钮序 8/9/10；
        ALT+ENTER 换行、↑↓/Home/End、Tab/BackTab 环绕；粘贴 4 行无滚动条、
        第 5 行起垂直滚动条出现且可交互（track_len=2：箭头/轨道/拖拽全命中；
        thumb 钳 1 行 = 小盒固有量化非缺陷）；wrap 自动换行、无水平滚动条；
        第 65 行换行被拒 toast。
        """
        @self.case("QA-01-22")
        def go(env: Env):
            # ① 盒形态与初始空态
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                open_add_dialog_via_cmd(app, DUMMY_URL)
                title_i = next(i for i in range(app.screen.lines)
                               if "添加任务：HTTP(S)"
                               in "".join(self._cells(app, i)))
                cells = self._cells(app, title_i)
                lo = cells.index("╭")
                ro = len(cells) - 1 - cells[::-1].index("╮")
                assert ro - lo + 1 == 74, f"对话框应 74 宽（实测 {ro - lo + 1}）"
                assert title_i == 7, \
                    f"74×19 于 120×34 应垂直居中 y=7（实测 {title_i}）"
                box = self._cookies_box(app)
                assert box is not None, "Cookies 盒应渲染（代理之后末位）"
                r0, c0 = box
                box_lo = self._cells(app, r0).index("╭")
                assert self._cells(app, r0 + 5)[box_lo] == "╰" \
                    and self._cells(app, r0 + 5)[c0] == "╯", \
                    f"Cookies 盒外框应 6 行（顶 {r0}，底 {r0 + 5}，D118）"
                assert c0 - box_lo + 1 == 68, \
                    f"Cookies 盒外框应 68 宽（实测 {c0 - box_lo + 1}）"
                inner = ["".join(self._cells(app, r0 + k)[box_lo + 1:c0]).rstrip()
                         for k in range(1, 5)]
                assert all(seg == "" for seg in inner), \
                    f"初始 Cookies 盒应空且无占位: {inner}"
                text = app.text()
                for btn in ("[ 立即下载 ]", "[ 仅添加 ]", "[ 取消 ]"):
                    assert_in(btn, text, f"按钮行应含 {btn}（序 8/9/10，D111）")
                # ② Tab 环绕：校验码5 → 代理6 → Cookies7（D111 顺延），键入落盒
                app.send(*(["tab"] * 5))
                app.send("tab")
                app.send("tab")
                app.pump(0.2)
                self._paste(app, "l1")
                app.pump(0.3)
                assert_in("l1", app.text(), "焦点 Cookies7 时键入应落入 Cookies 盒")
                # ③ 粘贴 4 行 = 可视容量，无滚动条
                app.send("esc")
                app.pump(0.3)
                open_add_dialog_via_cmd(app, DUMMY_URL)
                app.send(*(["tab"] * 7))
                self._paste(app, "l1\nl2\nl3\nl4")
                app.pump(0.5)
                box = self._cookies_box(app)
                assert box is not None
                r0, c0 = box
                seg_col = c0
                glyphs = {self._cells(app, r)[seg_col] for r in range(r0 + 1, r0 + 5)}
                assert "↑" not in glyphs and "↓" not in glyphs, \
                    f"4 行 = 可视容量无滚动条: {glyphs}"
                # ④ 第 5 行起垂直滚动条出现且可交互（track_len=2）
                # 滚动条画在盒右框列（Bar::paint fixed = 盒 x+宽−1 = ╮ 列）；
                # 键入第 5 行后 follow 使视口=view 1（首行 l2）。
                self._alt_enter(app)
                app.type_text("l5")
                app.pump(0.5)
                head_r = next((r for r in range(r0 + 1, r0 + 5)
                               if self._cells(app, r)[seg_col] == "↑"), None)
                tail_r = next((r for r in range(r0 + 1, r0 + 5)
                               if self._cells(app, r)[seg_col] == "↓"), None)
                assert head_r is not None and tail_r is not None, \
                    "第 5 行起垂直滚动条应出现（↑/↓ 箭头）"
                assert tail_r - head_r == 3, \
                    f"track_len=2 全交互面（head {head_r} / tail {tail_r}，D118）"
                # 上箭头点击 → view=0（hit() 不再静默，D118）
                app.send(f"mclick:{seg_col + 1}:{head_r + 1}")
                app.pump(0.3)
                app.send(f"mup:{seg_col + 1}:{head_r + 1}")
                app.pump(0.3)
                assert_in("l1", "".join(self._cells(app, r0 + 1)),
                          "上箭头点击应回视口顶（view=0）")
                # 下箭头点击 → view=1
                app.send(f"mclick:{seg_col + 1}:{tail_r + 1}")
                app.pump(0.3)
                app.send(f"mup:{seg_col + 1}:{tail_r + 1}")
                app.pump(0.3)
                assert_in("l2", "".join(self._cells(app, r0 + 1)),
                          "下箭头点击应滚动 1 行（view=1）")
                # 轨道点击：view=0 时 thumb 在轨道首行（head+1），点其下方轨行 → view=1
                app.send(f"mclick:{seg_col + 1}:{head_r + 1}")
                app.pump(0.3)
                app.send(f"mup:{seg_col + 1}:{head_r + 1}")
                app.pump(0.3)
                assert_in("l1", "".join(self._cells(app, r0 + 1)),
                          "复位 view=0（轨道点击前置）")
                app.send(f"mclick:{seg_col + 1}:{head_r + 3}")
                app.pump(0.3)
                app.send(f"mup:{seg_col + 1}:{head_r + 3}")
                app.pump(0.3)
                assert_in("l2", "".join(self._cells(app, r0 + 1)),
                          "thumb 下方轨行点击应滚动（view=1）")
                # 拖拽：thumb 行（view=0 = head+1）按住下移 1 行释放 → view=1
                app.send(f"mclick:{seg_col + 1}:{head_r + 1}")
                app.pump(0.3)
                app.send(f"mup:{seg_col + 1}:{head_r + 1}")
                app.pump(0.3)
                assert_in("l1", "".join(self._cells(app, r0 + 1)),
                          "复位 view=0（拖拽前置）")
                app.send(f"mclick:{seg_col + 1}:{head_r + 2}")
                app.pump(0.2)
                app.send(f"mdrag:{seg_col + 1}:{head_r + 3}")
                app.pump(0.2)
                app.send(f"mup:{seg_col + 1}:{head_r + 3}")
                app.pump(0.3)
                assert_in("l2", "".join(self._cells(app, r0 + 1)),
                          "thumb 拖拽 1 行应滚动（view=1，D118 全交互面）")
                app.send("esc")
                app.pump(0.3)
                # ⑤ wrap 自动换行、无水平滚动条
                open_add_dialog_via_cmd(app, DUMMY_URL)
                app.send(*(["tab"] * 7))
                self._paste(app, "w" * 90)
                app.pump(0.5)
                box = self._cookies_box(app)
                assert box is not None
                r0, c0 = box
                seg1 = "".join(self._cells(app, r0 + 1)[c0 - 66:c0]).rstrip()
                seg2 = "".join(self._cells(app, r0 + 2)[c0 - 66:c0]).rstrip()
                assert seg1.startswith("w") and seg2.startswith("w"), \
                    f"90 字符行应自动换行到第二可视行: {seg1[:12]!r}/{seg2[:12]!r}"
                hglyphs = [self._cells(app, r)[c]
                           for r in range(r0 + 1, r0 + 5)
                           for c in range(c0 - 66, c0)
                           if self._cells(app, r)[c] in "←→"]
                assert not hglyphs, "wrap 模式不应出现水平滚动条"
                app.send("esc")
                app.pump(0.3)
                # ⑥ 第 65 行换行被拒（D113 64 行上限）
                open_add_dialog_via_cmd(app, DUMMY_URL)
                app.send(*(["tab"] * 7))
                lines64 = "\n".join(f"r{i}" for i in range(1, 65))
                self._paste(app, lines64)
                app.pump(0.5)
                self._alt_enter(app)
                app.pump(0.5)
                assert_in("⚠ Cookies 最多 64 行", app.text(),
                          "第 65 行换行应被拒（D113）")
                app.send("esc")
                app.pump(0.3)
            finally:
                app.graceful_quit()

    def _case_23(self):
        """QA-01-23 Cookies 有值落库与留空臂（D114 归一 / D115 持久化）。"""
        @self.case("QA-01-23")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                open_add_dialog_via_cmd(app, env.fixture.url("one-m.bin?speed=400000"))
                app.send("tab")  # URL0 → 保存到1
                clear_dir_prefill(app)
                app.type_text(env.save_dir)
                app.send(*(["tab"] * 6))  # 保存到1 → 并发2→限速3→校验4→校验码5→代理6→Cookies7
                self._paste(app, "  k1=v1  ")
                self._alt_enter(app)
                self._paste(app, " k2=v2 ")
                app.pump(0.3)
                app.send("tab")  # Cookies7 → 立即下载8（D111）
                app.send("enter")
                assert app.wait_for("下载中", 12), "任务应创建并开始下载"
                hit = [t for t in registry_tasks(env.home)
                       if "one-m.bin" in str(t.get("url", ""))]
                assert hit, "注册表应含新任务"
                assert hit[0].get("cookies") == "k1=v1; k2=v2", \
                    f"cookies 应逐行 trim 去空行以 ; 连接（D114）: {hit[0].get('cookies')!r}"
                # 保持任务可修改态（Space 暂停；已完成任务 m 受既定裁决禁入，
                # D115 回读面须在非终态任务上核验）
                app.send("space")
                assert app.wait_for("已暂停", 8), "Space 应暂停（保留 D115 回读载体）"
                # 重启回读：修改框 Cookies 盒回显同值（D115 持久化）
                app.graceful_quit()
                app2 = EzrApp(env.home, save_dir=env.save_dir)
                self._cur_app = app2
                try:
                    assert app2.wait_for("已暂停", 6), "重启后暂停任务应在列表"
                    app2.send("m")
                    assert app2.wait_for("修改任务", 3), "修改对话框未打开"
                    assert_in("k1=v1; k2=v2", app2.text(),
                              "修改框 Cookies 盒应回显落库值（D115）")
                    app2.send("esc")
                    app2.pump(0.3)
                finally:
                    app2.graceful_quit()
                # 空 Cookies 任务：cookies 为空串
                app3 = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    add_task_via_dialog(app3, env,
                                        env.fixture.url("small.bin?speed=200000"))
                    assert app3.wait_for("下载中", 10) \
                        or app3.wait_for("已完成 (1)", 15)
                    empty = [t for t in registry_tasks(env.home)
                             if "small.bin" in str(t.get("url", ""))]
                    assert empty, "空 Cookies 任务应落库"
                    assert empty[0].get("cookies") == "", \
                        f"留空臂 cookies 应为空串: {empty[0].get('cookies')!r}"
                finally:
                    app3.graceful_quit()
            finally:
                self._cur_app = None

if __name__ == "__main__":
    suite = AddTaskSuite()
    results = suite.run()
    p, f, s = suite.summary()
    print(f"== {suite.name}: P={p} F={f} S={s} ==")
    for r in results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note}")
    raise SystemExit(1 if f else 0)
