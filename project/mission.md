# project/mission.md — EZR Downloader（ezr download）需求大纲 (v2.0)

> **需求存放模式：分期模式**（宪法第一章「需求存放两模式」）。
> 本文件只存放需求大纲：项目目标、范围、约束、验收期望与分期索引；
> 各期详细需求存放在 `mission/` 目录（每期一个文件）。
> **v2.0 移植基线重写（操作者 20261218 授权移植专项）**：旧 v1.x 大纲连同
> phase-02…05 全部 BT 分期需求文档、features 07–18（BT 专属规格）、qa 对应套件
> 随旧自研 BT 引擎退役一并精简退役（ezr 不做旧版本兼容，操作者钦定）；
> BT 能力面改由 **libtorrent v2.1.3 + qBittorrent v5.3.1 移植基线**（`mission/phase-port.md`）
> 承载。HTTP/HTTPS 下载内核与 TUI 交互面（phase-01）不受本轮影响，原样有效。

## 项目目标

ezr：终端高性能多协议下载器（HTTP/HTTPS 真实下载内核 + BT 下载/做种引擎 + TUI）。
TUI 界面与交互保持既有定稿基线不变；BT 引擎层以忠实移植上游为准，不再自研协议栈。

## 范围

| 期号 | 需求文件 | 主题 | 状态 |
|---|---|---|---|
| 01 | `mission/phase-01.md` | HTTP/HTTPS 真实下载内核与 TUI 正式版（v1.x 定稿基线，FR-01-xx 族） | 有效（沿袭） |
| port | `mission/phase-port.md` | BT 引擎移植：libtorrent v2.1.3 核心子系统 Rust 重写 + qBittorrent v5.3.1 应用层移植（FR-PORT-xx 族） | v1.0 本轮交付 |

## 约束

- ezr 不需要兼容旧版本：旧 BT 引擎的持久化格式、spec、实现定义值（D44–D150）、
  事件契约全部退役，无迁移义务（操作者钦定）。
- BT 引擎行为口径以移植源为准：libtorrent v2.1.3（tag v2.1.3）、qBittorrent v5.3.1
  （tag release-5.3.1）；ezr 仅保留 UI 界面与交互，不改协议语义。
- 移植面之外的协议扩展面（uTP、MSE/PE 加密、WebRTC 传输、i2p/socks tracker、
  super-seeding、share-mode 等）为**未移植登记项**，详见 `mission/phase-port.md` §遗留。

## 验收期望

- HTTP/HTTPS 面：phase-01 既有验收基线原样有效。
- BT 移植面：`features/19-libtorrent-port.feature` + `qa/19-libtorrent-port-qa.md`
  （引擎回环端到端 + TUI 交互保持 + 协议编解码单测三层）。
