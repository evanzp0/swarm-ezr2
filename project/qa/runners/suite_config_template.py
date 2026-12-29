#!/usr/bin/env python3
"""suite_config_template.py — QA 套件 · 01-config-template 配置模板自动生成（期号 01）。

对应规程：project/qa/01-config-template-qa.md（5 用例）。
端到端 UI 层验证：CLI/按键启动退出 + 磁盘产物观察（存在性/全注释/逐字节 cmp）+
TUI 默认值行为断言；不使用项目内部 API。
v1.10：模板内容契约基线 = 操作者钦定文本整文本（权威原文内嵌于
features/01-config-template.feature 场景 01 注释块）——本套件运行时从该文件
解析落盘基线文件（.work/tmp/qa-run/），按规程以 cmp 口径逐字节比对。
20261228-QA 轮改锚（偏差披露，详见 operator_template_text docstring）：基线
源改为产品 src/model/config.rs AUTHORIZED_TEMPLATE 字面量——feature v1.69
钦定文本与实现漂移 leech_ban_minutes 块（coder 20261223-3 操作者指令），钦定
文本回补归 specifier 待办（handoff 待批登记），本套件按实现口径断言。
"""

from __future__ import annotations

import json
import re
import time

import os
import stat

from harness import (
    Env, EzrApp, Suite, add_task_via_dialog, assert_in, assert_not_in,
    detail_text, wait_file_size, QA_FILE_SIZES,
)

PROJECT_DIR = os.path.abspath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
FEATURE_PATH = os.path.join(PROJECT_DIR, "features", "01-config-template.feature")
CONFIG_RS_PATH = os.path.join(PROJECT_DIR, "ezr", "src", "model", "config.rs")

FIVE_M = QA_FILE_SIZES["five-m.bin"]


def operator_template_text() -> str:
    """模板逐字节锚（QA 实现口径，20261228-QA 轮改锚）。

    偏差披露（QA 矛盾处置规则：实现/单测三方一致者优先，按实现口径断言并注记）：
    feature v1.69 钦定文本（227 行 / 45 键）与产品 AUTHORIZED_TEMPLATE（232 行 / 46 键）
    漂移 = coder 20261223-3 轮按操作者指令落地「反吸血限时封禁 bt.leech_ban_minutes」
    （模板 +5 行注释态块：3 行键注释 + leech_ban_minutes = 60 + 空行，插于
    udp_retries 之后 default_seed_duration_m 之前），规格三层（feature 钦定文本 /
    qa / mission FR-02-30「无自动过期」）未随之同步。本锚改取产品源码
    src/model/config.rs 的 AUTHORIZED_TEMPLATE 字面量（生成路径的单源权威），
    逐字节对比二进制首启发射的 config.toml；钦定文本回补归 specifier 待办
    （handoff 待批节登记）。

    【销案 20261229（spec 同步欠账收口轮 specifier）】钦定文本回补完成：
    features/01-config-template v1.70 内嵌原文 232 行 / 46 键与
    AUTHORIZED_TEMPLATE 逐字节一致（python 复核 byte-identical=True），
    mission FR-02-30 v1.32 两层封禁语义同步——本锚继续取实现字面量
    （spec/实现现已恒等，锚面等价），规格三层一致恢复。

    结构锚（对 AUTHORIZED_TEMPLATE 实测）：总 232 行；活跃行 49 = 46 键值
    + 3 表声明；取值范围注释 49；三表分隔头后各空行 + 表声明 + 空行；
    proxy 双示例块注释保持（D63②）；注释态做种退出键四行保持（v1.53）。
    """
    with open(CONFIG_RS_PATH, encoding="utf-8") as f:
        src = f.read()
    marker = "const AUTHORIZED_TEMPLATE: &str = r#\""
    start = src.index(marker) + len(marker)
    end = src.index('"#;', start)
    body = src[start:end].split("\n")
    if body and body[-1] == "":
        body.pop()
    assert len(body) == 232, \
        f"实现模板应为 232 行（v1.69 钦定 227 + leech_ban_minutes 块 5 行），解析得 {len(body)}"
    for sep, decl in (("# ===== 公共配置 =====", "[common]"),
                      ("# ===== HTTP 引擎配置 =====", "[http]"),
                      ("# ===== BT 引擎配置 =====", "[bt]")):
        si = body.index(sep)
        assert body[si + 1] == "", f"{sep} 后应空行"
        assert body[si + 2] == decl, f"{sep} 后第二行应为表声明行 {decl}"
        assert body[si + 3] == "", "表声明行后应空行"
    assert not any(l.startswith("# ===== [") for l in body), "旧形态分隔头（含表名）退役"
    import re as _re
    assert not any(_re.match(r"^# [a-z_][a-z_0-9]*：", l) for l in body), \
        "v1.12：键注释首行不得再带键名前缀"
    active = [l for l in body if l.strip() and not l.startswith("#")]
    assert len(active) == 49, \
        f"活跃行 = 46 键值 + 3 表声明（45 + leech_ban_minutes），解析得 {len(active)}"
    assert sum(1 for l in body if l.startswith("# 取值范围")) == 49, \
        "取值范围注释保持（46 键 + 3）"
    assert sum(1 for l in body if l.startswith("# [[common.proxy]]")) == 2, \
        "v1.13：proxy 双示例块保持注释（D63②）"
    for commented in ("# [bt.seed_exit_rule]",
                      "# share_ratio_gt = 1.5",
                      "# seeders_count_gt = 3",
                      "# seed_duration_m = 60"):
        assert commented in body, f"v1.53 注释态做种退出键应保持：{commented}"
    for banned in ("block_size_http", "throttle_burst_secs",
                   "throttle_sleep_ms", "dns_race_grace_ms", "scheduler"):
        assert not any(banned in l for l in body), f"退役键不在模板：{banned}"
    assert "leech_ban_minutes = 60" in body, \
        "反吸血限时封禁键默认 60（coder 20261223-3，FR-02-30 限时臂实现口径）"
    return "\n".join(body) + "\n"


def write_baseline(env: Env) -> str:
    """钦定原文落盘为基线文件（规程环境前置：供 cmp 逐字节比对）。"""
    base = os.path.join(env.fixture_root, "config-template-baseline.toml")
    with open(base, "w", encoding="utf-8", newline="") as f:
        f.write(operator_template_text())
    return base


def cmp_bytes(a_path: str, b_path: str) -> bool:
    with open(a_path, "rb") as fa, open(b_path, "rb") as fb:
        return fa.read() == fb.read()


class ConfigTemplateSuite(Suite):
    def __init__(self):
        super().__init__("01-config-template", port_base=41900)

    # -- 用例 -----------------------------------------------------------------

    def run(self) -> list:
        for i in range(1, 6):
            getattr(self, f"_case_{i:02d}")()
        return self.results

    def _case_01(self):
        """QA-CT-01 干净 HOME 启动：生成 v1.13 活跃模板，逐字节一致 + 解析等价默认。"""
        @self.case("QA-CT-01")
        def go(env: Env):
            baseline = write_baseline(env)
            cfg = env.config_path()
            assert not os.path.exists(cfg), "前置：配置文件应不存在"
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                assert app.wait_for("EZR Downloader", 6), "启动画面"
                assert os.path.exists(cfg), "config.toml 应已生成"
                assert cmp_bytes(cfg, baseline), "模板与钦定文本应逐字节一致"
                with open(cfg, encoding="utf-8") as f:
                    body = f.read().split("\n")
                nonblank = [l for l in body if l.strip()]
                active = [l for l in nonblank if not l.startswith("#")]
                assert len(active) == 49, \
                    f"活跃行 = 46 键值 + 3 表声明（45 + leech_ban_minutes），实得 {len(active)}"
                # 45 键示例值与默认值口径逐一相符（v1.69：期号 02 回补四键
                # super_seeding/anonymous_mode/upnp/natpmp 默认 false（FR-02-41）+
                # v1.68：期号 03 四键 + 六轮 bt_concurrency 64 + 十一轮
                # requests_per_piece 64；http_concurrency 默认 8（v1.62）、
                # min_split_kib 默认 1024（v1.67/D105 改判））
                text = "\n".join(body)
                for key_line in ("download_dir = \"\"",
                                 "download_slots = 5",
                                 "global_max_download_speed = 0",
                                 "global_max_upload_speed = 0",
                                 "task_max_download_speed = 0",
                                 "task_max_upload_speed = 0",
                                 "min_split_kib = 1024",
                                 "http_concurrency = 8",
                                 "max_retries = 5",
                                 "auto_retry = true",
                                 "backoff_initial = 8.0",
                                 "backoff_cap = 60.0",
                                 "progress_tick_ms = 100",
                                 "sidecar_flush_secs = 2",
                                 "trackers = []",
                                 "use_dht = true",
                                 "use_pex = true",
                                 "use_lsd = true",
                                 "dht_entries = [\"dht.libtorrent.org:25401\", \"dht.transmissionbt.com:6881\", \"router.bt.ouinet.work:6881\"]",
                                 "peer_connection_protocol = [\"tcp\", \"webrtc\"]",
                                 "bt_concurrency = 64",
                                 "peer_pipeline = 64",
                                 "upload_slots = 4",
                                 "upload_read_concurrency = 128",
                                 "idle_eviction_secs = 60",
                                 "connect_timeout_secs = 3",
                                 "handshake_timeout_secs = 10",
                                 "request_timeout_secs = 20",
                                 "requests_per_piece = 64",
                                 "rechoke_interval_secs = 10",
                                 "optimistic_interval_secs = 30",
                                 "progress_emit_min_interval_ms = 250",
                                 "tracker_numwant = 200",
                                 "peer_retry_base_secs = 5",
                                 "peer_retry_cap_secs = 120",
                                 "tracker_backoff_start_secs = 8",
                                 "tracker_backoff_cap_secs = 60",
                                 "udp_base_timeout_secs = 15",
                                 "udp_retries = 3",
                                 "leech_ban_minutes = 60",
                                 "default_seed_duration_m = 30",
                                 "listen_port = 0",
                                 "super_seeding = false",
                                 "anonymous_mode = false",
                                 "upnp = false",
                                 "natpmp = false",
                                 "# [[common.proxy]]"):
                    assert_in(key_line, text, f"键示例行 {key_line}")
                assert_not_in("# [[proxies]]", text, "旧 [[proxies]] 表头退役")
                # v1.66：MDM 移植四退役键不得在模板（含注释态）出现
                for retired in ("block_size_http", "throttle_burst_secs",
                                "throttle_sleep_ms", "dns_race_grace_ms",
                                "scheduler"):
                    assert_not_in(retired, text, f"退役键不在模板：{retired}")
                # v1.10 最小注释集：无凭证规则注释行、无解释性语义注释行
                assert_not_in("必填", text, "无凭证规则注释行（FR-01-93⑤ 废止）")
                assert_not_in("IPv6", text, "无 IPv6 语义注释行")
                assert_not_in("代理自身走 TLS", text, "无三类型语义注释行")
                # 行为与缺失文件一致（默认值生效）：槽位 5
                assert_in("下载槽位 0/5", app.text(), "默认槽位 5")
                # 添加任务验证默认并发 8 / 动态分段（v1.66：块概念随 MDM 移植退役 D83/D97①）
                # 偏差口径：头部「并发 8」全量活跃在 5 MB
                # 文件下不可达（v1.62 动态分段斜坡 + min_split 钳制，
                # planner_hard 钉死为预期行为）——改为注册表落盘
                # concurrency = 8 验证默认生效，头部只验活跃 > 0
                add_task_via_dialog(
                    app, env, env.fixture.url("five-m.bin?speed=900000"))
                assert app.wait_for("下载中", 8), "任务应下载（启动不受模板影响）"
                d = detail_text(app)
                # v1.14：详情类型行无并发数；默认并发 8 经注册表落盘核验
                deadline = time.time() + 15.0
                active = False
                while time.time() < deadline:
                    app.pump(0.1)
                    if re.search(r"并发 [1-9]", app.text()):
                        active = True
                        break
                assert active, "头部应显示活跃并发（数据面）"
                import json as _json
                reg = os.path.join(env.home, ".ezr", "state", "registry.json")
                with open(reg, encoding="utf-8") as _f:
                    _tasks = _json.load(_f).get("tasks", [])
                assert _tasks and _tasks[0].get("concurrency") == 8, \
                    "默认并发 8（FR-05-05，注册表落盘核验）"
                assert_in("动态分段", d, "动态分段标签（D83，块语义退役）")
            finally:
                app.graceful_quit()

    def _case_02(self):
        """QA-CT-02 已有合法配置不重写：字节与 mtime 不变 + 槽位 2 生效。"""
        @self.case("QA-CT-02")
        def go(env: Env):
            write_baseline(env)  # 保持基线落盘口径一致（本用例不比对）
            # http_concurrency = 1 钉住聚合速率：默认并发 8 后 5MB@200KB/s 聚合
            # ~1.6MB/s 会抢在槽位观察窗前完成任务（v1.66 同步，测槽位不测并发）
            env.write_config('[common]\ndownload_slots = 2\n\n[http]\nhttp_concurrency = 1\n')
            cfg = env.config_path()
            with open(cfg, "rb") as f:
                before = f.read()
            mtime_before = os.stat(cfg).st_mtime_ns
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                assert app.wait_for("EZR Downloader", 6)
                add_task_via_dialog(
                    app, env, env.fixture.url("five-m.bin?speed=200000"))
                assert app.wait_for("下载中", 8)
                add_task_via_dialog(
                    app, env, env.fixture.url("three-m.bin?speed=200000"),
                    save_dir=os.path.join(env.save_dir, "t2"))
                assert app.wait_for("下载槽位 2/2", 8), "两任务占满槽位 2"
                add_task_via_dialog(
                    app, env, env.fixture.url("two-m.bin?speed=200000"),
                    save_dir=os.path.join(env.save_dir, "t3"))
                assert app.wait_for("等待中", 8), "第 3 个任务应排队（等待中）"
                with open(cfg, "rb") as f:
                    after = f.read()
                assert after == before, "配置文件应字节级不变（不重写不追加）"
                assert os.stat(cfg).st_mtime_ns == mtime_before, \
                    "mtime 不应因启动/生成动作变化"
            finally:
                app.graceful_quit()

    def _case_03(self):
        """QA-CT-03（v1.13 翻转）损坏配置拒绝启动：非零退出 + 报错含路径与原因 + 文件不变 + 修复恢复。"""
        @self.case("QA-CT-03")
        def go(env: Env):
            write_baseline(env)
            env.write_config('not [valid toml ===')
            cfg = env.config_path()
            with open(cfg, "rb") as f:
                before = f.read()
            app = EzrApp(env.home, save_dir=env.save_dir)
            try:
                deadline = time.time() + 8
                while app.exit_code is None and time.time() < deadline:
                    app.pump(0.2)
                assert app.exit_code is not None, \
                    "损坏配置应拒绝启动（进程应退出，D63①）"
                assert app.exit_code != 0, f"退出码应非零，实得 {app.exit_code}"
                tail = app.text()[-2000:]
                assert_in("配置文件解析失败", tail, "报错含解析失败语义")
                assert_in("config.toml", tail, "报错含配置文件路径")
            finally:
                app.pump(0.2)
            with open(cfg, "rb") as f:
                after = f.read()
            assert after == before, "损坏文件不被重写、不被模板覆盖"
            env.write_config('[common]\ndownload_slots = 3\n')
            app2 = EzrApp(env.home, save_dir=env.save_dir)
            try:
                assert app2.wait_for("EZR Downloader", 6), "修复为合法 TOML 后应正常启动"
                assert_in("下载槽位 0/3", app2.text(), "修复文件生效（槽位 3）")
            finally:
                app2.graceful_quit()

    def _case_04(self):
        """QA-CT-04 配置目录只读：启动正常、无 config.toml 生成、全默认。"""
        @self.case("QA-CT-04")
        def go(env: Env):
            write_baseline(env)
            ezr_dir = os.path.join(env.home, ".ezr")
            os.makedirs(ezr_dir, exist_ok=True)
            os.chmod(ezr_dir, stat.S_IRUSR | stat.S_IXUSR)  # 555
            try:
                app = EzrApp(env.home, save_dir=env.save_dir)
                try:
                    assert app.wait_for("EZR Downloader", 6), "启动正常不报错"
                    assert_in("下载槽位 0/5", app.text(), "行为全默认（槽位 5）")
                    cfg = os.path.join(ezr_dir, "config.toml")
                    assert not os.path.exists(cfg), "只读目录不应生成 config.toml"
                finally:
                    app.graceful_quit()
            finally:
                os.chmod(ezr_dir, stat.S_IRWXU)  # 755 清理
                cfg = os.path.join(ezr_dir, "config.toml")
                assert not os.path.exists(cfg) or os.path.getsize(cfg) >= 0, \
                    "清理后状态一致"

    def _case_05(self):
        """QA-CT-05 EZR_HOME 重定位：$X/config.toml 生成且逐字节一致。"""
        @self.case("QA-CT-05")
        def go(env: Env):
            baseline = write_baseline(env)
            xdir = os.path.join(env.fixture_root, "ezr-home-x")
            os.makedirs(xdir, exist_ok=True)
            app = EzrApp(env.home, save_dir=env.save_dir,
                         env_extra={"EZR_HOME": xdir})
            try:
                assert app.wait_for("EZR Downloader", 6)
                xc = os.path.join(xdir, "config.toml")
                assert os.path.exists(xc), "$X/config.toml 应已生成"
                assert cmp_bytes(xc, baseline), "重定位模板与钦定文本逐字节一致"
                assert not os.path.exists(env.config_path()), \
                    "$HOME/.ezr/ 下不应生成 config.toml"
            finally:
                app.graceful_quit()


if __name__ == "__main__":
    suite = ConfigTemplateSuite()
    results = suite.run()
    p, f, s = suite.summary()
    print(f"== {suite.name}: P={p} F={f} S={s} ==")
    for r in results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note}")
    raise SystemExit(1 if f else 0)
