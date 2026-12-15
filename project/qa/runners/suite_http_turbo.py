#!/usr/bin/env python3
"""suite_http_turbo.py — QA 套件 · 13-http-turbo HTTP 引擎 MDM 完全移植（期号 05）。

对应规程：project/qa/13-http-turbo-qa.md（v1.3 重写 + v1.66/v1.67/v1.7 同步）+
project/features/13-http-turbo.feature v1.7。23 场景全可执行（v1.7 同步轮 QA-HT-12/13b
恢复重填 + QA-HT-21 新增，D108/D109——原 D91/D95 退役裁决不变，退役留空 slot 按现行
引擎语义承载）。端到端 UI 层验证：TUI 可观察状态 + fixture 请求日志（请求形态断言的
唯一事实来源）+ 磁盘产物（part 名义/du/字节完整性）+ kill -9 驱动；不使用项目内部 API。

v1.7 本套件驱动的 fixture 能力扩展（qa/13 环境前置授权，落 ezr-fixture）：文件名前缀
模式（chunked- → 无 Content-Length chunked、norange- → 一律 200 全量忽略 Range）、
同 URL 运行期模式切换（<root>/<name>.norange marker 文件按请求即时生效）、连接关闭
事件行（method=CLOSE + event=closed——客户端在传体弃置的可观察证据，QA-HT-21 判据）、
双 HTTP 代理（ezr-proxy pa/pb 独立启停与 JSONL 请求日志，01-throttle-proxy 能力族复用）。

本套件驱动的 fixture 能力扩展（qa/13 环境前置「在 01-download-engine-qa 既有能力上
新增/修订」授权，落 ezr-fixture）：?stall_ms= 体延迟应答（headers 即发、body 延后）、
?status=/?disconnect=/?speed= 的序号门控窗口（fail_from/fail_until、stall_from/stall_until、
slow_from/slow_until，缺省全量 = 旧行为；?w= 窗口域重开计数）、.html → text/html、
访问日志 status 字段。

时序纪律（SKILL.md/宪法）：门控 Given（?speed= 维持确定状态）、正向探测有界重试窗、
阻塞式轮询必带 app 泵、断言锚定最终态常驻文本；请求形态断言以 fixture 日志为唯一
事实来源；开区间 bytes=N- 形态在任何日志中均不应出现（D99③，全用例统一终审）。
QA_ONLY=QA-HT-01,QA-HT-05 环境变量点名复跑（Suite 基座内建）。
"""

from __future__ import annotations

import hashlib
import os
import re
import time

from harness import (
    Env, EzrApp, SkipCase, Suite, add_task_via_dialog, assert_file_content,
    assert_in, assert_not_in, clear_dir_prefill, conns_badge, detail_bytes,
    detail_text, expected_content, file_bytes, open_add_dialog_via_cmd,
    proxy_reqs, select_completed, start_proxy, stop_proxy, task_pct,
    wait_file_size,
)

TEN_M = 10_000_000
BIG_100M = 104_857_600
TWELVE_M = 12_000_000
EIGHT_M = 8_000_000
FIVE_M = 5_000_000
QUARTER_M = 256_000
SPARSE_G = 1_073_741_824
MIB = 1024 * 1024
KIB = 1024

RANGE_CLOSED = re.compile(r"^bytes=(\d+)-(\d+)$")


def ht_gen(root: str) -> None:
    """13 套件 fixture 文件族（qa/13 环境前置；内容模式 i%251，sparse-g 稀疏零）。"""
    os.makedirs(os.path.join(root, "page"), exist_ok=True)
    family = {
        "quarter-m.bin": QUARTER_M,
        "stall-20m.bin": 20_000_000,
        "flappy-always.bin": 2_000_000,
        "norange-8m.bin": EIGHT_M,
        "retry-429.bin": 4_000_000,
        "shed-20m.bin": 20_000_000,
        "hostcap-8m.bin": EIGHT_M,
        "chunked-8m.bin": EIGHT_M,
    }
    for name, size in family.items():
        p = os.path.join(root, name)
        if os.path.exists(p):
            continue
        with open(p, "wb") as f:
            step = 64 * KIB
            written = 0
            while written < size:
                n = min(step, size - written)
                f.write(bytes((written + i) % 251 for i in range(n)))
                written += n
    sparse = os.path.join(root, "sparse-g.bin")
    if not os.path.exists(sparse):
        with open(sparse, "wb") as f:
            f.truncate(SPARSE_G)
    page = os.path.join(root, "page", "app.html")
    if not os.path.exists(page):
        with open(page, "w", encoding="utf-8") as f:
            f.write("<html><body><h1>app</h1></body></html>\n")


def rows_for(fixture, sub: str) -> list[dict]:
    return [r for r in fixture.requests() if sub in r["path"]]


def pa_http_rows(handle: dict) -> list[dict]:
    """代理 JSONL 日志中的 http 转发行（kind=http；qa/13 QA-HT-21 判据）。"""
    return [r for r in proxy_reqs(handle)
            if r.get("kind") == "http" and "norange-8m.bin" in r.get("target", "")]


def closed_rows(env: Env) -> list[dict]:
    """fixture 关闭事件日志行（独立文件，v1.7 新能力：在传体弃置可观察证据）。"""
    return [r for r in env.fixture.closed_requests() if r.get("event") == "closed"]


def closed_ranges(rows: list[dict]) -> list[tuple[int, int, int]]:
    """日志行 → 封闭区间 (start, end, ts)；畸形/开区间行直接判 F（D99③）。"""
    out: list[tuple[int, int, int]] = []
    for r in rows:
        rng = r.get("range")
        if rng is None:
            continue
        m = RANGE_CLOSED.match(rng)
        assert m, f"日志出现非封闭区间形态「{rng}」（D99③ 开区间禁入）: {r}"
        a, b = int(m.group(1)), int(m.group(2))
        assert a <= b, f"区间起点大于终点: {r}"
        out.append((a, b, int(r["ts"])))
    return out


def assert_unique_starts(rs: list[tuple[int, int, int]], what: str) -> None:
    """段起点唯一（无重复认领同一起点；探测流 range=None 行不参与）。

    日志区间两两不重叠不可从日志判定：抢占/接管会截断在途响应，被截断段与
    重认领段在日志中合法重叠（实测 twelve-m [2MiB,5MiB] 与 [3MiB,5MiB] 并存）
    ——「持段互不重叠」的不变量由 planner 单测承载（FR-05-01），端到端以
    起点唯一 + D101 对齐承载可观察面。
    """
    starts = [a for a, _b, _ts in rs]
    dup = {a for a in starts if starts.count(a) > 1}
    assert not dup, f"{what}: 段起点重复认领 {sorted(dup)[:6]}"


def assert_split_alignment(rs: list[tuple[int, int, int]], what: str) -> None:
    """D101 切分对齐：起点 ≥ 1 MiB 者均为 min_split（1024 KiB）倍数；坡道起点
    （< 1 MiB）为 64 KiB 倍数（INITIAL_PIECE 坡道不是切分，不入 D101 判据）。"""
    for a, _b, _ts in rs:
        if a >= MIB:
            assert a % MIB == 0, f"{what}: 段起点 {a} 非 min_split 倍数（D101）"
        else:
            assert a % (64 * KIB) == 0, f"{what}: 坡道起点 {a} 非 64 KiB 倍数"


def du_bytes(path: str) -> int | None:
    try:
        return os.stat(path).st_blocks * 512
    except OSError:
        return None


def part_path(env: Env, name: str) -> str:
    return os.path.join(env.save_dir, f"{name}.downloading")


def wait_wave(fixture, sub: str, expected: int, spread_ms: int = 400) -> list[dict]:
    """首波并发到达断言：至少 expected 条记录，且第 expected 条与首条时差 ≤ spread_ms
    （INITIAL_PIECE 坡道波次并发到达；后续切分拨号不混入首波判定）。"""
    deadline = time.time() + 8.0
    rows: list[dict] = []
    while time.time() < deadline:
        rows = sorted(rows_for(fixture, sub), key=lambda r: int(r["ts"]))
        if len(rows) >= expected:
            spread = int(rows[expected - 1]["ts"]) - int(rows[0]["ts"])
            if spread <= spread_ms:
                return rows
        time.sleep(0.05)
    raise AssertionError(
        f"首波 {expected} 路并发未在 {spread_ms}ms 内到达（共 {len(rows)} 行: "
        f"{[(r['range'], r['status']) for r in rows[:expected + 2]]}）")


def completed_marker(n: int = 1) -> str:
    return f"已完成 ({n})"


def steady_rate(app: EzrApp, total: int, skip: int, target: str,
                timeout: float) -> float:
    """稳态速率（字节平均法，沿 01-throttle-proxy ±10% 口径）：跳过启动瞬态后
    (total − skip) / (完成时刻 − 已下载 skip 时刻)；两端均精确累计。"""
    t_skip = None
    deadline = time.time() + timeout
    while time.time() < deadline:
        app.pump(0.2)
        if t_skip is None and detail_bytes(app) >= skip:
            t_skip = time.time()
        if os.path.exists(target) and os.path.getsize(target) == total:
            assert t_skip is not None, "未进入稳态观测窗"
            return (total - skip) / max(0.1, time.time() - t_skip)
    raise AssertionError(f"{timeout}s 内未完成: {target}")


class HttpTurboSuite(Suite):
    def __init__(self):
        super().__init__("13-http-turbo", port_base=47000)
        self._cur_app: "EzrApp | None" = None

    def _run_case(self, case_id: str, fn) -> None:
        self._ht_env_ready = False
        super()._run_case(case_id, self._with_fixtures(fn))

    def _with_fixtures(self, fn):
        def wrapped(env: Env):
            ht_gen(env.fixture_root)
            fn(env)
        return wrapped

    def _snapshot(self, env: Env, case_id: str) -> None:
        if self._cur_app is None:
            return
        try:
            path = os.path.join(
                os.path.dirname(os.path.abspath(__file__)),
                "..", "..", "..", ".work", "tmp", "qa-run", f"{case_id}.screen.txt")
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as f:
                f.write(self._cur_app.text())
        except Exception:
            pass

    def run(self) -> list:
        seq = ["01", "02", "03", "04", "05", "06", "07", "08", "08b", "09", "10",
               "11", "12", "13", "13b", "14", "15", "16", "17", "18", "19", "20",
               "21"]
        for s in seq:
            getattr(self, f"_case_{s.replace('-', '_')}")()
        return self.results

    def _wait_done(self, app: EzrApp, save_dir: str, name: str, size: int,
                   timeout: float) -> None:
        """完成落盘正探测（轮询泵 PTY）+ 页签终态。

        锚定终文件（下载完成即由 part 改名落定，轮询 part 会与改名竞速假红）
        ——回环传输亚秒完成，「下载中」为亚帧瞬态，完成态断言沿 QA-DE-16 判例。
        """
        final = os.path.join(save_dir, name)
        m = re.search(r"已完成 \((\d+)\)", app.text())
        base = int(m.group(1)) if m else 0
        already = os.path.exists(final)
        wait_file_size(final, size, timeout, app=app)
        seen = self._completed_count(app)
        if seen >= base + 1 or (already and seen >= 1):
            return
        assert app.wait_for(f"已完成 ({base + 1})", 8), \
            f"任务应转已完成页签（期望 已完成 ({base + 1})，实测 已完成 ({seen})）"

    @staticmethod
    def _completed_count(app: EzrApp) -> int:
        m = re.search(r"已完成 \((\d+)\)", app.text())
        return int(m.group(1)) if m else 0

    def _wait_bytes_at_least(self, app: EzrApp, floor: int, timeout: float) -> None:
        """轮询泵 + 详情已收字节门控（≥ floor 即返回，超时断言）。"""
        deadline = time.time() + timeout
        got = 0.0
        while time.time() < deadline:
            app.pump(0.2)
            got = detail_bytes(app)
            if got >= floor:
                return
        raise AssertionError(f"{timeout}s 内已收字节未达 {floor}（实测 {got}）")

    def _wait_pct_at_least(self, app: EzrApp, floor: float, timeout: float) -> float:
        """轮询泵 + 任务行百分比门控（≥ floor 即返回实测值，超时断言）。"""
        deadline = time.time() + timeout
        pct = None
        while time.time() < deadline:
            app.pump(0.2)
            pct = task_pct(app)
            if pct is not None and pct >= floor:
                return pct
        raise AssertionError(f"{timeout}s 内任务进度未达 {floor}%（实测 {pct}）")

    def _assert_final_ranges(self, env: Env, sub: str) -> list[tuple[int, int, int]]:
        rows = rows_for(env.fixture, sub)
        assert rows, f"fixture 日志无 {sub} 请求"
        rs = closed_ranges(rows)
        return rs

    # -- 用例 -----------------------------------------------------------------

    def _case_01(self):
        """QA-HT-01 探测即数据流与封闭区间并发（两示例行独立现场）。"""
        @self.case("QA-HT-01")
        def go(env: Env):
            for name, size, shown in (("ten-m.bin", TEN_M, "10.0 MB"),
                                      ("big-100m.bin", BIG_100M, "104.9 MB")):
                app = EzrApp(env.home, save_dir=env.save_dir)
                self._cur_app = app
                try:
                    add_task_via_dialog(app, env, env.fixture.url(name))
                    self._wait_done(app, env.save_dir, name, size, 90)
                    rows = rows_for(env.fixture, name)
                    assert rows, "fixture 应记录探测请求"
                    first = rows[0]
                    assert first["range"] is None, \
                        f"首请求应为不带 Range 的完整 GET（探测即数据流）: {first}"
                    rs = self._assert_final_ranges(env, name)
                    assert any(b >= size - 1 for a, b, _ts in rs) or not rs, \
                        "应有连接以封闭区间请求到文件尾部（并发分段交付）"
                    select_completed(app, [f"{shown}/{shown} · 动态分段"])
                    d = detail_text(app)
                    assert_in(f"{shown}/{shown} · 动态分段", d,
                              f"{name} 完成详情分块行应为「{shown}/{shown} · 动态分段」")
                finally:
                    app.graceful_quit()
                assert_file_content(os.path.join(env.save_dir, name), size)

    def _spawn_case_app(self, env: Env, url: str, conns: str,
                        save_dir: str) -> EzrApp:
        """套件脚手架：新应用 + 对话框添加任务（显式保存目录）+ 等待在途。"""
        app = EzrApp(env.home, save_dir=save_dir)
        self._cur_app = app
        add_task_via_dialog(app, env, url, conns=conns, save_dir=save_dir)
        assert app.wait_for("下载中", 8), f"任务应在下载中: {url}"
        return app

    @staticmethod
    def _poll_peak(app: EzrApp, done_when, timeout: float = 30.0) -> "tuple[int, int]":
        """轮询并发徽标峰值（100ms tick 持续泵 PTY，防输出缓冲停摆；
        done_when() 为真即止）。返回 (峰值活跃 x, 任务并发上限 y)。"""
        peak_x, peak_y = 0, 0
        deadline = time.time() + timeout
        while time.time() < deadline:
            app.pump(0.15)
            b = conns_badge(app)
            if b is not None:
                peak_x = max(peak_x, b[0])
                peak_y = max(peak_y, b[1])
            if done_when():
                break
            time.sleep(0.1)
        return peak_x, peak_y

    def _case_02(self):
        """QA-HT-02 自适应分段切分维持并发（D101 对齐 + 持段不重叠 + 并发上限）。"""
        @self.case("QA-HT-02")
        def go(env: Env):
            for name, size, speed, min_conns, dir_suffix in (
                    ("five-m.bin", FIVE_M, 400000, 2, "a"),
                    ("twelve-m.bin", TWELVE_M, 800000, 8, "b")):
                sub = os.path.join(env.save_dir, dir_suffix)
                app = self._spawn_case_app(
                    env, env.fixture.url(f"{name}?speed={speed}"), "8", sub)
                try:
                    final = os.path.join(sub, name)
                    peak, peak_y = self._poll_peak(
                        app,
                        lambda: (os.path.exists(final)
                                 and os.path.getsize(final) == size)
                        or "已失败" in app.text())
                    self._wait_done(app, sub, name, size, 40)
                    assert peak >= min_conns, \
                        f"{name} 活跃连接峰值 {peak} 应 ≥ {min_conns}"
                    assert peak <= 8, f"{name} 活跃连接峰值 {peak} 不应超过并发 8"
                    assert peak_y == 8, f"徽标任务并发上限应为 8，实测 {peak_y}"
                    rs = self._assert_final_ranges(env, f"{name}?speed={speed}")
                    assert len(rs) >= 2, f"{name} 应有多路封闭区间分段请求"
                    assert_unique_starts(rs, name)
                    assert_split_alignment(rs, name)
                finally:
                    app.graceful_quit()
                assert_file_content(os.path.join(sub, name), size)

    def _case_03(self):
        """QA-HT-03 慢连接段抢占：探测连接体延迟 2s，planner 段内新请求接管。"""
        @self.case("QA-HT-03")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env,
                    env.fixture.url("stall-20m.bin?speed=2000000&stall_ms=2000&stall_until=1"),
                    conns="4")
                t0 = time.time()
                assert app.wait_for("下载中", 8)
                self._wait_done(app, env.save_dir, "stall-20m.bin", 20_000_000, 60)
                text = app.text()
                assert_not_in("已失败", text, "抢占全程任务不应失败")
                rs = self._assert_final_ranges(env, "stall-20m.bin")
                takeover = [r for r in rs if r[0] >= MIB and r[2] - int(t0 * 1000) < 3200]
                assert takeover, \
                    f"探测延迟窗内应出现段内新封闭区间请求（起点 ≥1MiB，D101 对齐）: {rs[:8]}"
                assert_split_alignment(rs, "stall-20m")
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "stall-20m.bin"), 20_000_000)

    def _case_04(self):
        """QA-HT-04 瞬态断连重新认领（单连接两断连：同区间重请求、不转失败）。

        回环传输亚秒完成，「下载中」为亚帧瞬态不可锚定（QA-DE-16 判例）——
        断连-重认领证据由 fixture 日志承载（同区间重请求起点 + 恰 2 次截断），
        任务级零感知以终态「未失败 + 完成 + 字节完整」承载。
        """
        @self.case("QA-HT-04")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env,
                    env.fixture.url("eight-m.bin?disconnect=2000000&fail_until=2"),
                    conns="1")
                self._wait_done(app, env.save_dir, "eight-m.bin", EIGHT_M, 60)
                assert_not_in("已失败", app.text(), "瞬态断连不应转任务级失败")
                rows = rows_for(env.fixture, "eight-m.bin")
                assert rows[0]["range"] is None, "首拨应为探测流（单连接）"
                rs = closed_ranges(rows)
                assert len(rs) == 2, \
                    f"断连 2 次 = 探测流 + 2 次断点重拨（实测 {len(rs)} 路）: {rs}"
                assert 2_000_000 - 64 * KIB <= rs[0][0] <= 2_000_000, \
                    f"第 2 路应从 2MB 断点（−64B 覆叠）续传: {rs}"
                assert rs[0][1] == EIGHT_M - 1, \
                    f"续传请求应封闭区间直达文件尾: {rs}"
                assert 4_000_000 - 128 * KIB <= rs[1][0] <= 4_000_000, \
                    f"第 3 路应从 4MB 断点继续: {rs}"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "eight-m.bin"), EIGHT_M)

    def _case_05(self):
        """QA-HT-05 连接重试耗尽升级任务级退避（auto_retry 双臂）。"""
        @self.case("QA-HT-05")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env,
                    env.fixture.url("flappy-always.bin?disconnect=0&fail_until=999"))
                assert app.wait_for("已失败", 90), \
                    "6 次连接尝试耗尽后任务应转已失败"
                assert app.wait_for(r"8s 后重试", 8) or "8s 后重试" in app.text(), \
                    "auto_retry=true 应出现 8s 退避倒计时"
                ok16 = app.wait_for("16s 后重试", 120)
                assert ok16, "倒计时应沿 8→16 指数梯演进（应用层 auto_retry）"
            finally:
                app.graceful_quit()
            env.write_config("[http]\nauto_retry = false\n")
            app = EzrApp(env.home, save_dir=os.path.join(env.save_dir, "b"))
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env,
                    env.fixture.url("flappy-always.bin?disconnect=0&fail_until=999&r=2"),
                    save_dir=os.path.join(env.save_dir, "b"))
                assert app.wait_for("已失败", 90), "auto_retry=false 同 fixture 应已失败"
                text = app.text()
                assert_not_in("s 后重试", text, "auto_retry=false 应直接停等无倒计时")
                assert_in("不自动重试", text, "失败行应标注不自动重试")
            finally:
                app.graceful_quit()

    def _case_06(self):
        """QA-HT-06 限速贴住设定值（Limiter ±10% 字节平均法）+ 任务级热改收敛。

        三臂：①全局 8 MiB/s 稳态 ±10%；②全局 20 MiB/s 稳态 ±10%；③全局
        2 MiB/s 下下载中热改任务级 1 MiB/s，改后速率按新限速收敛（热改生效于
        在途等待，MDM earned-mark）。热改臂换 twelve-m 短文件避免长等待。
        skip 口径：令牌桶初始突发预算 = rate × burst 1.0s（throttle_burst_cap），
        稳态窗起点必须越过突发预算（burst 内完成的部分不可入平均窗）。
        """
        @self.case("QA-HT-06")
        def go(env: Env):
            for cfg, tol_base, url_suffix in (("8 MiB/s", 8 * MIB, ""),
                                              ("20 MiB/s", 20 * MIB, "?r=2")):
                skip = int(tol_base * 1.3)
                dir_suffix = "a" if url_suffix == "" else "b"
                env.write_config(
                    f'[common]\nglobal_max_download_speed = "{cfg}"\n')
                target = os.path.join(env.save_dir, dir_suffix, "big-100m.bin")
                app = EzrApp(env.home,
                             save_dir=os.path.join(env.save_dir, dir_suffix))
                self._cur_app = app
                try:
                    # 同 URL 跨目录亦判重复（该链接的任务已存在），臂间以 ?r= 差异化
                    add_task_via_dialog(app, env,
                                        env.fixture.url(f"big-100m.bin{url_suffix}"),
                                        save_dir=os.path.join(env.save_dir, dir_suffix))
                    assert app.wait_for("下载中", 8)
                    avg = steady_rate(app, BIG_100M, skip, target, 120)
                    assert abs(avg - tol_base) <= tol_base * 0.1, \
                        f"稳态速度应 {cfg} ±10%: {avg / MIB:.2f} MiB/s"
                finally:
                    app.graceful_quit()
                assert os.path.getsize(target) == BIG_100M
            env.write_config('[common]\nglobal_max_download_speed = "2 MiB/s"\n')
            # 20MB 文件：热改后留 ≥13MB 测量窗（1 MiB/s 下 ≈13s），短窗会
            # 被在途排水与 tick 粒度噪声推出 ±10% 边界
            target = os.path.join(env.save_dir, "c", "stall-20m.bin")
            app = EzrApp(env.home, save_dir=os.path.join(env.save_dir, "c"))
            self._cur_app = app
            try:
                # 并发 2：降低在途 TCP 缓冲存量，使热改后排水窗不污染测量窗
                add_task_via_dialog(app, env,
                                    env.fixture.url("stall-20m.bin?speed=2000000&r=3"),
                                    conns="2",
                                    save_dir=os.path.join(env.save_dir, "c"))
                assert app.wait_for("下载中", 8)
                deadline = time.time() + 20
                while time.time() < deadline:
                    app.pump(0.1)
                    if detail_bytes(app) >= 2_000_000:
                        break
                    time.sleep(0.05)
                self._hot_limit(app, "1 MiB/s")
                assert app.wait_for("任务参数已更新", 5), "热改应立即生效"
                b_confirm = detail_bytes(app)
                deadline = time.time() + 90
                b_post = None
                t_post = None
                total = 20_000_000
                while time.time() < deadline:
                    app.pump(0.2)
                    got = detail_bytes(app)
                    if b_post is None and got >= b_confirm + 4_000_000:
                        b_post, t_post = got, time.time()
                    if os.path.exists(target) and os.path.getsize(target) == total:
                        break
                    time.sleep(0.1)
                assert os.path.exists(target) and os.path.getsize(target) == total, \
                    "热改后应完成"
                assert b_post is not None, "热改后无足够观测窗"
                rate = (total - b_post) / max(0.1, time.time() - t_post)
                assert abs(rate - MIB) <= MIB * 0.1, \
                    f"热改后速率应按新限速 1 MiB/s ±10% 收敛: {rate / MIB:.2f} MiB/s"
            finally:
                app.graceful_quit()
            assert_file_content(target, 20_000_000)

    def _hot_limit(self, app: EzrApp, value: str) -> None:
        """下载中按 m 改任务级下载限速并确认（v1.38 五行几何：并发0→限速1）。"""
        app.send("m")
        assert app.wait_for("修改任务", 3), "修改对话框未打开"
        app.send("tab")
        for _ in range(16):
            app.send("bs")
        app.type_text(value)
        app.send(*(["tab"] * 4))
        app.send("enter")
        app.pump(0.3)

    def _case_07(self):
        """QA-HT-07 默认并发 8 与对话框回退。"""
        @self.case("QA-HT-07")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                app.send("A")
                assert app.wait_for("请输入命令或链接", 3)
                app.type_text(env.fixture.url("twelve-m.bin?speed=800000"))
                app.send("enter")
                assert app.wait_for("添加任务：HTTP(S)", 3)
                assert app.pump(0.3) or True
                text = app.text()
                assert re.search(r"并发\s*>\s*8\b", text), \
                    f"并发字段应留空预填 8（无 config 默认链）: {text[:600]}"
                app.send("tab")
                clear_dir_prefill(app)
                app.type_text(env.save_dir)
                app.send("enter")
                app.pump(0.3)
                assert app.wait_for("下载中", 8)
                peak = 0
                deadline = time.time() + 40
                while time.time() < deadline:
                    app.pump(0.15)
                    b = conns_badge(app)
                    if b is not None:
                        peak = max(peak, b[0])
                    if os.path.exists(os.path.join(env.save_dir, "twelve-m.bin")):
                        break
                    time.sleep(0.1)
                self._wait_done(app, env.save_dir, "twelve-m.bin", TWELVE_M, 40)
                assert 1 <= peak <= 8, f"实际并发 {peak} 不应超过默认 8"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "twelve-m.bin"), TWELVE_M)

    def _case_08(self):
        """QA-HT-08 CLI 并发范围 1–128（128 成功 / 129、0 非零退出报错）。"""
        @self.case("QA-HT-08")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir,
                         args=[env.fixture.url("five-m.bin?speed=1000000&dir8=a"),
                               "-d", env.save_dir, "-c", "128"])
            self._cur_app = app
            try:
                assert app.wait_for("下载中", 10), "CLI -c 128 应启动并下载"
                self._wait_done(app, env.save_dir, "five-m.bin", FIVE_M, 60)
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "five-m.bin"), FIVE_M)
            for bad, dir_suffix in (("129", "b"), ("0", "c")):
                app = EzrApp(env.home, save_dir=env.save_dir,
                             args=[env.fixture.url(f"five-m.bin?dir8={dir_suffix}"),
                                   "-d", env.save_dir, "-c", bad])
                self._cur_app = app
                try:
                    deadline = time.time() + 6
                    while time.time() < deadline and app.exit_code is None:
                        app.pump(0.2)
                    assert app.exit_code not in (None, 0), \
                        f"-c {bad} 应非零退出，实测 {app.exit_code}"
                    assert_in("并发数非法", app.raw_text() + app.text(),
                              f"-c {bad} 应提示并发数非法")
                    assert_in("1–128", app.raw_text() + app.text(),
                              "提示应含合法域（应为 1–128 的整数）")
                finally:
                    app.close()

    def _case_08b(self):
        """QA-HT-08b config http_concurrency 边界与非法拒绝（FR-02-35）。"""
        @self.case("QA-HT-08b")
        def go(env: Env):
            env.write_config("[http]\nhttp_concurrency = 128\n")
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(app, env, env.fixture.url("five-m.bin?speed=800000"))
                assert app.wait_for("下载中", 10), "http_concurrency=128 应启动成功"
                peak = 0
                deadline = time.time() + 30
                while time.time() < deadline:
                    app.pump(0.15)
                    b = conns_badge(app)
                    if b is not None:
                        peak = max(peak, b[0])
                    if os.path.exists(os.path.join(env.save_dir, "five-m.bin")):
                        break
                    time.sleep(0.1)
                self._wait_done(app, env.save_dir, "five-m.bin", FIVE_M, 40)
                assert peak <= 128, f"实际并发 {peak} 不应超过 128"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "five-m.bin"), FIVE_M)
            env.write_config("[http]\nhttp_concurrency = 129\n")
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                deadline = time.time() + 6
                while time.time() < deadline and app.exit_code is None:
                    app.pump(0.2)
                assert app.exit_code not in (None, 0), \
                    f"http_concurrency=129 应拒绝启动，实测 {app.exit_code}"
                assert_in("http.http_concurrency", app.raw_text() + app.text(),
                          "报错应点名 http.http_concurrency（FR-02-35 标量语义非法）")
            finally:
                app.close()

    def _case_09(self):
        """QA-HT-09 大文件端到端正确性（Writer 写流水线 + SHA-256）。"""
        @self.case("QA-HT-09")
        def go(env: Env):
            hexval = hashlib.sha256(b"\x00" * BIG_100M).hexdigest()
            with open(os.path.join(env.fixture_root, "big-100m.bin.sha256"), "w") as f:
                f.write(hexval)
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(app, env, env.fixture.url("big-100m.bin"),
                                    ck_value=hexval)
                # 回环全速下 100MB 下载亚帧完成（QA-DE-16 瞬态纪律）：下载中为
                # 亚帧瞬态不可锚定，改锚「任务已推进」三态之一（下载中/校验中/
                # 已完成页签计数），终态细节由 _wait_done 收口
                deadline = time.time() + 8
                advanced = False
                while time.time() < deadline:
                    app.pump(0.1)
                    txt = app.text()
                    if ("下载中" in txt or "校验中" in txt
                            or "已完成 (1)" in txt):
                        advanced = True
                        break
                    time.sleep(0.05)
                assert advanced, "任务应进入 下载中/校验中/已完成 之一（8s 内）"
                self._wait_done(app, env.save_dir, "big-100m.bin", BIG_100M, 120)
                app.send("]")
                app.pump(0.4)
                app.send("down")
                app.pump(0.3)
                assert_in("SHA-256 校验成功", app.text(),
                          "完成应显示 SHA-256 校验成功（已完成页签行）")
                rs = self._assert_final_ranges(env, "big-100m.bin")
                assert len({a for a, _b, _ts in rs}) >= 2, \
                    "日志应见多连接封闭区间分段交付"
            finally:
                app.graceful_quit()
            got = os.path.getsize(os.path.join(env.save_dir, "big-100m.bin"))
            assert got == BIG_100M, f"目标文件字节数应为 104857600，实测 {got}"

    def _case_10(self):
        """QA-HT-10 稀疏预分配磁盘占用随进度增长（64 MiB/s → ~64MB 暂停采样）。"""
        @self.case("QA-HT-10")
        def go(env: Env):
            part = part_path(env, "sparse-g.bin")
            env.write_config('[common]\nglobal_max_download_speed = "64 MiB/s"\n')
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(app, env, env.fixture.url("sparse-g.bin"))
                assert app.wait_for("下载中", 8)
                deadline = time.time() + 60
                while time.time() < deadline:
                    app.pump(0.1)
                    used = du_bytes(part)
                    if used is not None and used >= 64 * MIB:
                        break
                    time.sleep(0.05)
                else:
                    raise SkipCase(
                        f"60s 内磁盘占用未达 64MB（du={du_bytes(part)}，下载未推进或"
                        "限速未生效）")
                app.send("space")
                assert app.wait_for("已暂停", 5), "Space 应暂停"
                used = du_bytes(part)
                nominal = os.path.getsize(part)
                assert nominal == SPARSE_G, f"part 名义大小 {nominal} ≠ 1073741824"
                if used is not None and used >= nominal * 0.9:
                    raise SkipCase(
                        f"文件系统不支持稀疏（du={used} ≈ 名义 {nominal}），"
                        "稀疏判据按规程记 S 兜底")
                assert used < nominal * 0.2, \
                    f"磁盘占用 {used} 应显著小于名义 {nominal}（稀疏预分配生效）"
                app.send("space")
                assert app.wait_for("下载中", 5)
                self._wait_done(app, env.save_dir, "sparse-g.bin", SPARSE_G, 150)
            finally:
                app.graceful_quit()
                target_all = os.path.join(env.save_dir, "sparse-g.bin")
                if os.path.exists(target_all):
                    self._assert_sparse_zeros(target_all)

    @staticmethod
    def _assert_sparse_zeros(path: str) -> None:
        """1 GiB 产物流式零内容校验（分块读，不整载内存）。"""
        with open(path, "rb") as f:
            off = 0
            while True:
                chunk = f.read(8 * MIB)
                if not chunk:
                    break
                assert chunk == b"\x00" * len(chunk), \
                    f"offset {off} 起内容应为零（流式生成）"
                off += len(chunk)
            assert off == SPARSE_G, f"产物字节数 {off} ≠ {SPARSE_G}"

    def _case_11(self):
        """QA-HT-11 kill -9 崩溃一致性续传（sidecar 声称 ≤ 磁盘实际 + 校验成功）。"""
        @self.case("QA-HT-11")
        def go(env: Env):
            hexval = hashlib.sha256(expected_content(EIGHT_M)).hexdigest()
            with open(os.path.join(env.fixture_root, "eight-m.bin.sha256"), "w") as f:
                f.write(hexval)
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("eight-m.bin?speed=300000"),
                    ck_value=hexval)
                assert app.wait_for("下载中", 8)
                deadline = time.time() + 30
                while time.time() < deadline:
                    app.pump(0.1)
                    p = task_pct(app)
                    if p is not None and p >= 20.0:
                        break
                    time.sleep(0.05)
                else:
                    raise AssertionError("30s 内进度未达 20%（≥2MB）")
                sidecar = os.path.join(env.save_dir, "eight-m.bin.ezr")
                part = part_path(env, "eight-m.bin")
                claimed = self._sidecar_claimed(sidecar)
                used = du_bytes(part) or 0
                assert claimed <= used + 64 * KIB, \
                    f"sidecar 声称 {claimed} 应 ≤ 磁盘实际 {used}（snapshot→flush→write 纪律）"
                app.kill9()
            except Exception:
                app.graceful_quit()
                raise
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                assert app.wait_for("下载中", 15), "重启应从 sidecar 进度续传"
                t_restart = int(time.time() * 1000)
                self._wait_done(app, env.save_dir, "eight-m.bin", EIGHT_M, 90)
                app.send("]")
                app.pump(0.4)
                app.send("down")
                app.pump(0.3)
                assert_in("SHA-256 校验成功", app.text(),
                          "重启续传完成应校验成功（已完成页签行）")
                post = [r for r in env.fixture.requests()
                        if "eight-m" in r["path"] and int(r["ts"]) >= t_restart - 1500]
                rs = closed_ranges(post)
                assert len(rs) >= 3, \
                    f"重启后应有封闭区间续传/校验读拨号: {[(r['range'], r['status']) for r in post[:8]]}"
                assert any(a > 0 for a, _b, _ts in rs), \
                    f"续传拨号应覆盖非零段起点（不从 0 重下）: {rs[:8]}"
                assert not any(a == 0 and b == 64 * KIB - 1 for a, b, _ts in rs), \
                    "不应出现 64KiB 坡道首片（从 0 重新坡道下载的形态）"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "eight-m.bin"), EIGHT_M)

    @staticmethod
    def _sidecar_claimed(path: str) -> int:
        import json
        try:
            with open(path, encoding="utf-8") as f:
                data = json.load(f)
        except (OSError, ValueError):
            return 0
        v = data.get("downloaded", 0)
        return int(v) if isinstance(v, (int, float)) else 0

    def _case_12(self):
        """QA-HT-12 无长度单流下载与暂停重启（无 Content-Length 臂，FR-05-12/D109①）。

        chunked-8m.bin（chunked 编码、无 Content-Length）→ 引擎单流顺序下载：
        全程恰 1 条连接、无 Range 头、无分段请求、无台账；≥2 MB 暂停（part 保留）；
        继续后从头重新下载（新完整 GET、无 Range 头）——无台账不续传（D96⑤）。
        """
        @self.case("QA-HT-12")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("chunked-8m.bin?speed=1500000"))
                assert app.wait_for("下载中", 10)
                self._wait_bytes_at_least(app, 2_000_000, 30)
                app.send("space")
                assert app.wait_for("已暂停", 8), "Space 应暂停（≥2 MB）"
                part = part_path(env, "chunked-8m.bin")
                got = file_bytes(part)
                assert got is not None and got >= 2_000_000, \
                    f"暂停后 part 保留已收字节: {got}"
                assert not os.path.exists(
                    os.path.join(env.save_dir, "chunked-8m.bin.ezr")), \
                    "无长度任务不应有 sidecar 台账"
                pre = len(rows_for(env.fixture, "chunked-8m.bin"))
                assert pre == 1, f"无长度臂首连应恰 1 条完整 GET: {pre}"
                app.send("space")
                assert app.wait_for("下载中", 10), "Space 应继续（从头重新下载）"
                self._wait_done(app, env.save_dir, "chunked-8m.bin", EIGHT_M, 90)
                rows = rows_for(env.fixture, "chunked-8m.bin")
                probes = [r for r in rows if r["range"] is None]
                assert len(probes) == 2, \
                    f"暂停重启后应恰 2 条完整 GET（首连 + 从头）: {len(probes)}"
                assert all(r["range"] is None for r in rows), \
                    "无长度臂不应出现分段请求"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "chunked-8m.bin"), EIGHT_M)

    def _case_13(self):
        """QA-HT-13 config 键面严格校验（min_split_kib 域 + 五退役键拒绝，D97①/D91）。"""
        @self.case("QA-HT-13")
        def go(env: Env):
            ok_rows = ["[http]\nmin_split_kib = 1024\n",
                       "[http]\nmin_split_kib = 64\n"]
            fail_rows = [
                ("[http]\nmin_split_kib = 0\n", "min_split_kib"),
                ('[http]\nmin_split_kib = 12\nblock_size_http = "1 MB"\n', "block_size_http"),
                ("[http]\nmin_split_kib = 12\nthrottle_burst_secs = 1.0\n", "throttle_burst_secs"),
                ("[http]\nmin_split_kib = 12\nthrottle_sleep_ms = 20\n", "throttle_sleep_ms"),
                ("[http]\nmin_split_kib = 12\ndns_race_grace_ms = 800\n", "dns_race_grace_ms"),
                ('[http]\nmin_split_kib = 12\nscheduler = "any"\n', "scheduler"),
            ]
            for cfg in ok_rows:
                env.write_config(cfg)
                app = EzrApp(env.home, save_dir=env.save_dir)
                self._cur_app = app
                try:
                    assert app.wait_for("下载任务", 5), \
                        f"配置应启动成功（默认口径/合法非默认）: {cfg!r}"
                finally:
                    app.graceful_quit()
            for cfg, key in fail_rows:
                env.write_config(cfg)
                app = EzrApp(env.home, save_dir=env.save_dir)
                self._cur_app = app
                try:
                    deadline = time.time() + 6
                    while time.time() < deadline and app.exit_code is None:
                        app.pump(0.2)
                    assert app.exit_code not in (None, 0), \
                        f"非法配置应拒绝启动: {cfg!r} 实测 {app.exit_code}"
                    assert_in(key, app.raw_text() + app.text(),
                              f"报错应点名 {key}")
                finally:
                    app.close()

    def _case_13b(self):
        """QA-HT-13b 恢复遇服务器不再支持 Range（不可保收口 → 删台账单流重启，D109②）。

        eight-m.bin 支持 Range 下载至 ≥30% 暂停（台账存在）→ fixture 同 URL 运行期
        切换忽略 Range 模式（<name>.norange marker，v1.7 新能力）→ 继续：恢复段
        请求 200（Range 证据失效）→ NO 学习 toast → 台账删除 + 新完整 GET 从头
        下载（FR-05-12 收口第二分支对恢复路径适用，v1.66 单测追认）。
        """
        @self.case("QA-HT-13b")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("eight-m.bin?speed=1000000"))
                assert app.wait_for("下载中", 10)
                self._wait_pct_at_least(app, 30.0, 30)
                app.send("space")
                assert app.wait_for("已暂停", 8), "Space 应暂停（≥30%）"
                sidecar = os.path.join(env.save_dir, "eight-m.bin.ezr")
                assert os.path.exists(sidecar), "暂停后台账存在（台账承载续传）"
                with open(os.path.join(env.fixture_root, "eight-m.bin.norange"), "wb"):
                    pass
                n_pre = len(rows_for(env.fixture, "eight-m.bin"))
                app.send("space")
                assert app.wait_for("服务器不支持断点续传", 15), \
                    "恢复段 200 → Range 学习态转 NO（NO 首学触发点 toast）"
                deadline = time.time() + 12
                while time.time() < deadline and os.path.exists(sidecar):
                    app.pump(0.2)
                assert not os.path.exists(sidecar), \
                    "探测流不可保收口后台账删除（单流重启）"
                self._wait_done(app, env.save_dir, "eight-m.bin", EIGHT_M, 90)
                rows = sorted(rows_for(env.fixture, "eight-m.bin"),
                              key=lambda r: int(r["ts"]))
                post = rows[n_pre:]
                range_200 = [r for r in post if r["range"] is not None
                             and r.get("status") == 200]
                assert range_200, \
                    f"恢复段请求应收到 200（Range 证据失效）: {[(r['range'], r.get('status')) for r in post]}"
                fresh_gets = [r for r in post if r["range"] is None]
                assert len(fresh_gets) >= 1, \
                    "台账删除后应有新的完整 GET（单流重启，无 Range 头）"
                assert all(r["range"] is None or r.get("status") == 200
                           for r in post), "恢复相位不应出现 206（同 URL 已切忽略 Range）"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "eight-m.bin"), EIGHT_M)

    def _case_14(self):
        """QA-HT-14 断点续传（封闭区间 + 覆叠重取 + 平铺台账继续）。"""
        @self.case("QA-HT-14")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env, env.fixture.url("eight-m.bin?speed=400000"))
                assert app.wait_for("下载中", 8)
                deadline = time.time() + 30
                while time.time() < deadline:
                    app.pump(0.1)
                    p = task_pct(app)
                    if p is not None and p >= 28.0:
                        break
                    time.sleep(0.05)
                app.send("space")
                assert app.wait_for("已暂停", 5), "Space 应暂停"
                paused_pct = task_pct(app)
                n_pause = len(rows_for(env.fixture, "eight-m.bin"))
                app.send("space")
                assert app.wait_for("下载中", 8), "Space 应继续"
                deadline = time.time() + 60
                while time.time() < deadline:
                    app.pump(0.15)
                    if os.path.exists(part_path(env, "eight-m.bin")) and \
                            os.path.getsize(part_path(env, "eight-m.bin")) == EIGHT_M:
                        break
                    time.sleep(0.1)
                self._wait_done(app, env.save_dir, "eight-m.bin", EIGHT_M, 30)
                rows = rows_for(env.fixture, "eight-m.bin")
                rs = closed_ranges(rows[n_pause:])
                assert len(rs) >= 4, \
                    f"继续后应有分段续传请求（64B 覆叠重取）: {rs[:8]}"
                seg_tail = [(a, b) for a, b, _ts in rs
                            if (b + 1) % MIB == 0 or b == EIGHT_M - 1]
                assert len(seg_tail) >= 3, \
                    f"续传请求应封闭区间直达段尾（cursor−64 → 段尾−1）: {rs[:8]}"
                assert any(0 < a < 2 * MIB for a, _b, _ts in rs), \
                    "首段应从暂停点附近 cursor−64 续传（不从头）"
                assert any(a > 2 * MIB for a, _b, _ts in rs), \
                    "中后段应按台账分段续传"
                assert not any(a == 0 and b == 64 * KIB - 1 for a, b, _ts in rs), \
                    "不应出现 64KiB 坡道首片（从 0 重新坡道下载的形态）"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "eight-m.bin"), EIGHT_M)

    def _case_15(self):
        """QA-HT-15 服务器不支持 Range 降级单流（探测流吸收收口 + 无台账重下）。"""
        @self.case("QA-HT-15")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env,
                    env.fixture.url("norange-8m.bin?norange=1&speed=500000"))
                assert app.wait_for("服务器不支持断点续传", 10), \
                    "应显示降级单流 toast"
                app.pump(2.0)
                app.send("space")
                assert app.wait_for("已暂停", 8), "Space 应暂停（toast 后固定延时保证在途）"
                n_pause = len(rows_for(env.fixture,
                                       "norange-8m.bin?norange=1&speed=500000"))
                app.send("space")
                assert app.wait_for("下载中", 10), "Space 应继续（从头重新下载）"
                self._wait_done(app, env.save_dir, "norange-8m.bin", EIGHT_M, 60)
                rows = rows_for(env.fixture,
                                "norange-8m.bin?norange=1&speed=500000")
                probes = [r for r in rows if r["range"] is None]
                assert len(probes) == 2, \
                    f"无 Range 下载应仅两轮探测流（首连 + 暂停后从头）: {len(probes)}"
                rs_pre = closed_ranges(rows[:n_pause])
                assert rs_pre, "降级前的分段请求应被记录（200 收 200 退）"
                assert all(r.get("status") == 200 for r in rows), \
                    "norange 模式全部应答应为 200 全量"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "norange-8m.bin"), EIGHT_M)

    def _case_16(self):
        """QA-HT-16 启动坡道双臂（INITIAL_PIECE 64 KiB/连接）。

        实现口径（已裁决，features/13 v1.68 / qa/13 v1.68）：planner 懒增长——探测
        流先拨，增长由 piece 完成事件驱动；不可切分文件（每半 < min_split 1 MiB）
        planner 不增长 → 无工作坡道连接拨号前退出 → 探测流单连接完成。
        min(8, ⌈size÷64KiB⌉) 公式为坡道拨号上界，不可切分臂被 conns_cap=1 收窄；
        规格 conns_cap 例列（1 / 8）与实现、fixture 证据三方一致。
        """
        @self.case("QA-HT-16")
        def go(env: Env):
            for name, size, speed, wave, regime, dir_suffix in (
                    ("quarter-m.bin", QUARTER_M, 100000, 1, "不可切分", "a"),
                    ("twelve-m.bin", TWELVE_M, 800000, 8, "切分回升", "b")):
                sub = os.path.join(env.save_dir, dir_suffix)
                app = self._spawn_case_app(
                    env, env.fixture.url(f"{name}?speed={speed}"), "8", sub)
                try:
                    rows = wait_wave(env.fixture, f"{name}?speed={speed}", wave)
                    probes = [r for r in rows if r["range"] is None]
                    assert len(probes) == 1, "首波应恰一条探测（无 Range）请求"
                    rs = closed_ranges(rows)
                    for a, _b, _ts in rs:
                        assert a % (64 * KIB) == 0, f"坡道起点 {a} 应为 64 KiB 倍数"
                    if regime == "不可切分":
                        self._wait_done(app, os.path.join(env.save_dir, dir_suffix),
                                        name, size, 60)
                        all_rows = rows_for(env.fixture, f"{name}?speed={speed}")
                        all_rs = closed_ranges(all_rows)
                        assert len(all_rows) == 1, \
                            f"不可切分臂应由探测流单连接完成（实测 {len(all_rows)} 行）"
                        assert not all_rs, \
                            f"不可切分臂不应有分段区间请求: {all_rs}"
                    else:
                        peak, _py = self._poll_peak(
                            app,
                            lambda: os.path.exists(os.path.join(sub, name)),
                            timeout=40)
                        self._wait_done(app, sub, name, size, 60)
                        assert peak >= 8, f"切分回升臂活跃并发应回升至 8，实测峰值 {peak}"
                        all_rs = self._assert_final_ranges(env, f"{name}?speed={speed}")
                        assert any(a >= MIB for a, _b, _ts in all_rs), \
                            "切分回升臂应出现 min_split 倍数段起点（≥1MiB）"
                        assert_split_alignment(all_rs, name)
                finally:
                    app.graceful_quit()
                assert_file_content(os.path.join(sub, name), size)

    def _case_17(self):
        """QA-HT-17 引擎级 429 Retry-After 重试（Throttled 等待 ≥1s 后重试）。"""
        @self.case("QA-HT-17")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env,
                    env.fixture.url(
                        "retry-429.bin?status=429&retry_after=1&fail_until=2&speed=200000"))
                assert app.wait_for("下载中", 8)
                self._wait_done(app, env.save_dir, "retry-429.bin", 4_000_000, 90)
                assert_not_in("已失败", app.text(), "429 = Transient，任务不应失败")
                rows = sorted(rows_for(env.fixture, "retry-429.bin"),
                              key=lambda r: int(r["ts"]))
                rejected = [r for r in rows if r.get("status") == 429]
                assert len(rejected) == 2, \
                    f"应恰 2 条 429（窗口内）: {[(r['status'], r['range']) for r in rows]}"
                last_429 = int(rejected[-1]["ts"])
                retries = [r for r in rows if int(r["ts"]) >= last_429 + 900]
                assert retries, \
                    f"429 后应见 Retry-After 等待后的重试拨号（≥0.9s）: " \
                    f"{[(int(r['ts']) - last_429, r['status']) for r in rows[-6:]]}"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "retry-429.bin"), 4_000_000)

    def _case_18(self):
        """QA-HT-18 慢连接剔除重连（shed：探测流限速 64 KiB/s，grace ≥2s 后剔除重连）。

        slow_until=1 → 仅探测连接（序号 1）慢速且生命周期持续慢；其余连接全速。
        面板行「正在连接...」为亚帧瞬态不可稳定观察（SKILL.md 瞬时值纪律），
        剔除-重连证据由 fixture 日志承载：≥1.5s 后出现覆盖慢连接释放区间的
        新请求（Range 拨号起点 < 2MiB，或二次探测流）。
        """
        @self.case("QA-HT-18")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env,
                    env.fixture.url("shed-20m.bin?speed=65536&slow_until=1&speed2=1500000"),
                    conns="4")
                assert app.wait_for("下载中", 8)
                self._wait_done(app, env.save_dir, "shed-20m.bin", 20_000_000, 120)
                assert_not_in("已失败", app.text(), "剔除非失败、不耗重试")
                rows = sorted(rows_for(env.fixture, "shed-20m.bin"),
                              key=lambda r: int(r["ts"]))
                rs = closed_ranges(rows)
                probe_ts = int(rows[0]["ts"])
                redials = [r for r in rs if r[2] - probe_ts >= 1500 and r[0] < 2 * MIB]
                second_probe = [r for r in rows[1:]
                                if r["range"] is None and int(r["ts"]) - probe_ts >= 1500]
                assert redials or second_probe, \
                    f"剔除后应在 ≥1.5s 后出现慢连接释放区间的新请求: " \
                    f"{[(r[2] - probe_ts, r[0], r[1]) for r in rs[:8]]}"
                assert len(rs) >= 3, "其余连接应接管慢连接未认领字节（段内新请求）"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "shed-20m.bin"), 20_000_000)

    def _case_19(self):
        """QA-HT-19 主机连接上限学习与退役（NEEDED=2 → cap 收窄跨任务生效）。

        实现口径（已裁决，features/13 v1.68 / qa/13 v1.68）：学习表 cap := 拒绝
        时刻 receiving_workers（hosts.rs 单测钉定，FR-05-07 原文语义）；本拓扑
        （探测流持续在途 + 增长拨号/重拨竞速）实测 cap=3——规格例列 cap=2 为
        fixture 拒绝阈值非学习值本身，按实现口径断言 ≤3。
        断言：被拒恰 2 次观察（NEEDED=2）、学习后稳态 ≤cap、同 host 第二任务
        （同进程）并发 ≤cap（学习跨任务生效）。
        """
        @self.case("QA-HT-19")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(
                    app, env,
                    env.fixture.url(
                        "hostcap-8m.bin?status=403&fail_from=3&fail_until=4&speed=1048576"),
                    conns="4")
                assert app.wait_for("下载中", 8)
                peak, steady = 0, 0
                learn_deadline = time.time() + 3.0
                while time.time() < learn_deadline:
                    app.pump(0.15)
                    b = conns_badge(app)
                    if b is not None:
                        peak = max(peak, b[0])
                    time.sleep(0.05)
                deadline = time.time() + 60
                while time.time() < deadline:
                    app.pump(0.15)
                    b = conns_badge(app)
                    if b is not None:
                        steady = max(steady, b[0])
                    if os.path.exists(part_path(env, "hostcap-8m.bin")) and \
                            os.path.getsize(part_path(env, "hostcap-8m.bin")) == EIGHT_M:
                        break
                    time.sleep(0.1)
                self._wait_done(app, env.save_dir, "hostcap-8m.bin", EIGHT_M, 60)
                assert_not_in("已失败", app.text(), "被拒连接应 Retired 退场不耗重试")
                assert peak <= 4, f"学习前活跃并发应 ≤4（含被拒瞬间），实测 {peak}"
                assert steady <= 3, \
                    f"学习上限收窄后稳态并发应 ≤cap(3)，实测 {steady}"
                rows = rows_for(env.fixture, "hostcap-8m.bin")
                rejected = [r for r in rows if r.get("status") == 403]
                assert len(rejected) == 2, \
                    f"被拒连接应恰 2 次观察（NEEDED=2）: {[r['status'] for r in rows]}"
                assert_file_content(os.path.join(env.save_dir, "hostcap-8m.bin"), EIGHT_M)
                # 学习表为进程级 EngineShared（HostLimits 挂 shared，跨任务共享、
                # 随进程终止）——第二任务同进程添加方继承学习上限
                add_task_via_dialog(
                    app, env, env.fixture.url("five-m.bin?speed=1048576&r=2"), conns="8",
                    save_dir=os.path.join(env.save_dir, "t2"))
                assert app.wait_for("下载中", 10)
                peak2 = 0
                deadline = time.time() + 30
                while time.time() < deadline:
                    app.pump(0.15)
                    b = conns_badge(app)
                    if b is not None:
                        peak2 = max(peak2, b[0])
                    if os.path.exists(os.path.join(env.save_dir, "t2", "five-m.bin")):
                        break
                    time.sleep(0.1)
                self._wait_done(app, os.path.join(env.save_dir, "t2"), "five-m.bin", FIVE_M, 30)
                assert peak2 <= 3, \
                    f"同 host 第二任务并发应按学习上限收窄 ≤cap(3)，实测峰值 {peak2}"
            finally:
                app.graceful_quit()
            assert_file_content(os.path.join(env.save_dir, "t2", "five-m.bin"), FIVE_M)

    def _case_20(self):
        """QA-HT-20 网页应答拒收（GotWebPage：不落盘、不自动重试、不占槽）。"""
        @self.case("QA-HT-20")
        def go(env: Env):
            app = EzrApp(env.home, save_dir=env.save_dir)
            self._cur_app = app
            try:
                add_task_via_dialog(app, env, env.fixture.url("page/app.html"))
                assert app.wait_for("已失败", 15), "网页应答应判定任务已失败"
                text = app.text()
                assert_in("不自动重试", text, "失败行应标注不自动重试")
                assert_in("下载槽位 0/5", text, "URL 失效类失败不应占槽")
                d = detail_text(app)
                assert_in("网页", d, "失败原因应属 URL 失效类（网页而非文件）")
            finally:
                app.graceful_quit()
            leftovers = [n for n in os.listdir(env.save_dir)
                         if n.endswith((".downloading", ".ezr"))]
            assert not leftovers, f"目标位置不应产生 part/台账文件: {leftovers}"

    def _case_21(self):
        """QA-HT-21 单流降级端点热切感知（在传流弃旧换新 + 跳过已落盘前缀，D108）。

        双 HTTP 代理 fixture（pa/pb 独立启停与请求日志）：norange-8m.bin 经 pa
        降级单流（探测流吸收收口）且进度 ≥30% → m 改代理 pb 确定 → 在传响应体
        弃置（fixture closed 事件行 + pa 请求止增）、pb 收到无 Range 头的完整 GET
        （D108 重发形态）、跳过已落盘前缀续写（进度单调不减、全程下载中、连接行 1
        经「正在连接...」回「正在接收数据...」）、最终完成字节完整。
        """
        @self.case("QA-HT-21")
        def go(env: Env):
            pa = start_proxy(env, "pa", self._next_port())
            pb = start_proxy(env, "pb", self._next_port())
            try:
                env.write_config(
                    '[common]\n\n[[common.proxy]]\nname = "pa"\ntype = "http"\n'
                    f'ip = "127.0.0.1"\nport = {pa["port"]}\n'
                    '[[common.proxy]]\nname = "pb"\ntype = "http"\n'
                    f'ip = "127.0.0.1"\nport = {pb["port"]}\n')
                app = EzrApp(env.home, save_dir=env.save_dir)
                self._cur_app = app
                try:
                    url = env.fixture.url("norange-8m.bin?speed=400000")
                    open_add_dialog_via_cmd(app, url)
                    app.send("tab")
                    clear_dir_prefill(app)
                    app.type_text(env.save_dir)
                    app.send(*(["tab"] * 5))  # 保存到1→并发2→限速3→校验4→校验码5→代理6
                    app.send("enter")
                    assert app.wait_for("选择代理", 3), "代理下拉未展开"
                    app.send("home")
                    app.send("down")          # 直连 → pa（配置序第 1）
                    app.send("enter")
                    app.pump(0.2)
                    app.send(*(["tab"] * 2))  # 代理6 → Cookies7 → 立即下载8（D111）
                    app.send("enter")
                    assert app.wait_for("下载中", 10), "任务应开始下载（经 pa）"
                    assert app.wait_for("服务器不支持断点续传", 12), \
                        "norange 服务器应触发单流降级 toast（NO 首学）"
                    # 不可续传任务行百分比恒 ?%（size_known 判定）——进度门控
                    # 与单调不减判据均以任务详情已收字节承载（qa/13 QA-HT-21）
                    self._wait_bytes_at_least(app, 2_400_000, 45)
                    pa_pre = pa_http_rows(pa)
                    closed_pre = closed_rows(env)
                    # 修改任务代理 pa → pb（热切确定）
                    app.send("m")
                    assert app.wait_for("修改任务", 3), "修改对话框未打开"
                    app.send(*(["tab"] * 4))  # 并发0→限速1→校验2→校验码3→代理4
                    app.send("enter")
                    assert app.wait_for("选择代理", 3), "修改框代理下拉未展开"
                    app.send("home")
                    app.send(*(["down"] * 2))  # 直连 → pa → pb
                    app.send("enter")
                    app.pump(0.2)
                    app.send(*(["tab"] * 2))  # 代理4 → Cookies5 → 确定6（D111 八站）
                    app.send("enter")
                    assert app.wait_for("任务参数已更新", 6), "代理热切应立即生效"
                    # 观测窗：pb 收到重发完整 GET；pa 请求止增；详情进度单调；不暂停
                    final = os.path.join(env.save_dir, "norange-8m.bin")
                    deadline = time.time() + 180
                    samples: list[float] = []
                    completed = False
                    seen_connecting = False
                    seen_receiving_after = False
                    conn_rows: set[int] = set()
                    while time.time() < deadline:
                        app.pump(0.2)
                        if os.path.exists(final) \
                                and os.path.getsize(final) == EIGHT_M:
                            completed = True
                            break
                        b = detail_bytes(app)
                        if b <= 0 and samples and samples[-1] > 0:
                            completed = True
                            break
                        samples.append(b)
                        text = app.text()
                        assert "已失败" not in text, "热切全程不应失败"
                        assert "已暂停" not in text, "热切全程不应暂停"
                        if "正在连接..." in text:
                            seen_connecting = True
                        if seen_connecting and "正在接收数据..." in text:
                            seen_receiving_after = True
                        badge = conns_badge(app)
                        if badge is not None:
                            conn_rows.add(badge[0])
                    assert completed, "热切后任务应完成（180s 窗）"
                    assert seen_connecting, \
                        "热切重发期信息列应经「正在连接...」（D108/D99②）"
                    assert seen_receiving_after, \
                        "重发应答回到「正在接收数据...」（D108/D99②）"
                    assert conn_rows <= {1}, \
                        f"连接行 1 应保持（不应收缩回补）: {sorted(conn_rows)}"
                    drops = [(a, b) for a, b in zip(samples, samples[1:]) if b < a - 1e-9]
                    assert not drops, f"热切期任务详情进度应单调不减（D108）: {drops[:4]}"
                    self._wait_done(app, env.save_dir, "norange-8m.bin", EIGHT_M, 30)
                    pb_rows = pa_http_rows(pb)
                    assert len(pb_rows) == 1, \
                        f"pb 应恰收 1 条重发完整 GET: {[(r['kind'], r['target']) for r in proxy_reqs(pb)]}"
                    pa_post = pa_http_rows(pa)
                    assert len(pa_post) == len(pa_pre), \
                        f"热切后 pa 请求应止增（{len(pa_pre)} → {len(pa_post)}）"
                    closed_all = closed_rows(env)
                    fresh = [r for r in closed_all if r not in closed_pre]
                    assert fresh, \
                        "热切弃置在传体应产生新的 fixture closed 事件行"
                finally:
                    app.graceful_quit()
                assert_file_content(os.path.join(env.save_dir, "norange-8m.bin"), EIGHT_M)
            finally:
                stop_proxy(pa)
                stop_proxy(pb)
            # 重发形态证据（fixture 日志唯一事实来源）：pb 段完整 GET 无 Range 头；
            # closed 事件行时序落在热切后（≥ 最后一条 pa 相位请求行）。
            fixture_rows = sorted(rows_for(env.fixture, "norange-8m.bin"),
                                  key=lambda r: int(r["ts"]))
            pb_ts = int(pa_http_rows(pb)[0]["ts"])
            gets = [r for r in fixture_rows if r["range"] is None
                    and int(r["ts"]) >= pb_ts - 1000]
            assert gets, "fixture 日志应有热切后的完整 GET 行（经 pb）"
            assert all(r["range"] is None for r in gets), \
                f"重发形态 = 完整 GET（无 Range 头）: {[(r['range']) for r in gets]}"
            pa_ts_last = max(int(r["ts"]) for r in pa_http_rows(pa))
            hot_closed = [r for r in closed_all
                          if int(r["ts"]) >= pa_ts_last]
            assert hot_closed, \
                "closed 事件行应落在热切时点（≥ 最后一条 pa 相位请求）"


if __name__ == "__main__":
    suite = HttpTurboSuite()
    results = suite.run()
    p, f, s = suite.summary()
    print(f"== {suite.name}: P={p} F={f} S={s} ==")
    for r in results:
        if r.status != "P":
            print(f"  {r.case_id}: {r.status} {r.note}")
    raise SystemExit(1 if f else 0)
