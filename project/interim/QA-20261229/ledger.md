# QA-20261229 全局总账（27 套件全量回归实测）

- 轮次：six-pack/QA（QA-20261229 会话），二进制 = 本轮 debug 构建（nightly-2026-12-20，1e69bab43）
- 执行形态：顺序前台、不并发；单套件超窗（570s）时按 QA_ONLY 完整用例号分块，块间 pkill 清孤儿；日志 = 本目录 suite_*.log
- 日期：20261229 开工（跨零点收账 20261230）

## 分项明细（27 套件）

| 套件 | P | F | S | S 归因 | 执行形态 |
|---|---|---|---|---|---|
| 01-add-task | 24 | 0 | 0 | — | 整跑 |
| 01-config-template | 5 | 0 | 0 | — | 整跑 |
| 01-download-engine | 16 | 0 | 0 | — | 整跑 |
| 01-integrity-check | 12 | 0 | 0 | — | 整跑 |
| 01-persistence-config | 15 | 0 | 0 | — | 整跑 |
| 01-retry-backoff | 9 | 0 | 0 | — | 整跑 |
| 01-resume-sidecar | 15 | 0 | 0 | — | 整跑 |
| 01-slots-queue | 15 | 0 | 0 | — | 整跑 |
| 01-throttle-proxy | 10 | 0 | 0 | — | 整跑超窗 → QA_ONLY 三块（TP-01..04 / 05,06 / 07,14,10,13） |
| 01-tui-display | 25 | 0 | 0 | — | 整跑 |
| 02-named-proxy | 18 | 0 | 0 | — | 整跑 |
| 03-modify-task | 10 | 0 | 0 | — | 整跑 |
| 04-ui-conns | 18 | 0 | 0 | — | 整跑 |
| 05-ui-pieces | 7 | 0 | 0 | — | 整跑 |
| 06-cmd-window | 8 | 0 | 0 | — | 整跑 |
| 07-add-bt | 11 | 0 | 1 | QA-AB-07 规程钦定退役（沿袭登记） | 整跑 |
| 08-modify-bt | 5 | 0 | 0 | — | 整跑 |
| 09-bt-engine | 25 | 0 | 0 | — | 整跑超窗 → QA_ONLY 三块（BE-01..16 / 21,22,23,17,18,19 / 20,25,24） |
| 10-bt-anti-leech | 7 | 0 | 1 | QA-AL-07 TEST-NET 192.0.2.x 沙箱不可达（沿袭登记） | QA_ONLY 三块（01,02 / 03,04 / 05,06,08） |
| 11-trackers-window | 6 | 0 | 0 | — | 整跑 |
| 12-reload-config | 14 | 0 | 0 | — | 整跑 |
| 13-http-turbo | 22 | 0 | 1 | QA-HT-10 稀疏兜底（文件系统不支持稀疏，沿袭登记） | 整跑 |
| 14-dht | 7 | 0 | 0 | — | 整跑 |
| 15-pex-lsd | 5 | 0 | 1 | QA-PL-02-LOCALNET 沙箱对端全 127.0.0.1（沿袭登记） | 整跑 |
| 16-bep10-fast | 6 | 0 | 0 | — | 整跑 |
| 17-magnet-task | 7 | 0 | 1 | QA-MG-07 demo 豁免（沿袭登记） | 整跑 |
| 18-trackers-discovery | 3 | 0 | 0 | — | 整跑 |

## 全局总账（Σ 分项复算）

- **P = 325，F = 0，S = 5**（S 全部为沿袭登记受限项，零新增）
- 复算自洽：Σ 分项 P（上表逐行）= 325；S 记录逐条可溯（5 条，全部带内嵌环境判据文案）
- 与沿袭分项账对账：dht 7P/0F/0S、pex_lsd 5P/0F/1S、trackers_discovery 3P/0F/0S、bep10_fast 6P/0F/0S、ui_conns 18P/0F/0S、bt_anti_leech 7 例 + AL-07 S、http_turbo 22P/1S（HT-10）——全部与既有账一致，**零回归、零新增 F**
- 观察项（非缺陷）：bep10_fast/magnet_task 日志内 fixture 线程 ConnectionResetError（元数据交换期产品侧拆连 RST）、download_engine 日志 https 桩 BrokenPipeError（客户端读完即断）——套件结果不受影响（对应用例全 P），属 notes 登记过的沙箱干扰/桩噪声类
