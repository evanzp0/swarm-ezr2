# APS 验收流水线与 Babashka 专项注意事项

> 用途分类：APS（Acceptance-Pipeline-Specification）工具与 Babashka 运行时的专项
> 问题与解法（会话复盘沉淀，操作者维护）。调用约定、安装位置与受限项规则等通用条款
> 见 `packs/_common/engineering.md`「验收流水线（APS）」「工具启动」。

- **dry-checker 对中文 feature 文本的大批 findings 是分词假阳性**：gherkin-ir-dry-checker
  按字母数字 token 计算 Jaccard 相似度，中文步骤文本退化为空 token 集（score=1），
  near-duplicate / possible-synonym 因此大面积误报。按其 spec「findings 为 advisory、
  synonym 须人工复核后处置」的规则逐条人工复核后判定为假阳性、不修改规格文本即可；
  不要据此改写中文规格或绕开 dry-check。
- **修订轮的 dry-check 有效性核对用基线差分，不用绝对计数**：原始 findings 数恒非零
  （FP 面本底），绝对数无判别力——对 git HEAD 基线版本跑同管线（parser → dry-checker），
  diff findings 数与类型分布（delta=0 即证明本轮修订零新增、本底全为既有 FP 类）；
  比逐条人工复核更省且更严。
- **IR 场景行数与 feature 场景名计数口径不同**：gherkin-parser 的 IR 把 Scenario
  Outline 按 Examples 行展开，IR 场景行数 > feature 内场景名个数——对账 pass/skip
  增量时先统一口径（执行行数 vs 场景数），差异属展开口径而非丢场景。
- **分块跑块的 IR 子集目录是会话级产物**：`.work/tmp/aps-*` 跑块目录随会话清除，
  每次新会话需从 `parse.sh` 全量 IR 重建（按 feature 序号取子集拼块）；块目录名与
  分块脚本内引用名要一致，断点续跑只补未完成块。
- **沙箱后台进程不跨工具调用存活，验收块必须前台逐块跑**：setsid/nohup/disown 均
  逃不过会话回收（实测探针分钟级即死）；块跑一半无声消失时优先怀疑此因。网关
  「context canceled」只代表调用回报丢失，runner 常已完赛——以日志 summary 与进程
  表核实现场再决定续跑，勿盲目整块重跑。注意网关故障有两种后果需区分：仅回报
  丢失（日志完整含 `== summary ==`，勿重跑）与前台 shell 被回收连带杀死 runner
  （日志截断无 summary，需补跑该轮；若死在场景中逃还会留下孤儿 daemon——
  `pgrep -af 'ezr __daemon'` 是被杀中逃的铁证，续跑前先清场删 socket）。
- **清场 pgrep/pkill 模式必须匹配真实命令行**：daemon 实例命令行是
  `<bin>/ezr __daemon-worker`（不含 `ezr-daemon` 字样），按 `ezr-daemon` 模式清场
  必漏；判定实例用 `pgrep -af ezr` + 固定 socket（`$HOME/.ezr/ezr.sock`）探测。
  `ezr run` 的实例守卫与 spawn 存在竞态：可能打印「已在运行」却仍拉起 worker——
  协议冒烟类「daemon 应已在运行」的脚本，socket 在位就直接跑，不要依据 ezr run
  的返回信息判断。
- **OS 级 IPC 验收的环境判据（第二用户不可得口径）**：判据三连——`id -u` 非 0、
  `sudo -n true` 失败（需密码）、无 newuidmap（unshare 仅单行映射自身 euid，kuid
  恒等于 socket 属主）⇒ 无法构造另一内核用户的真实 connect。`@requires-second-user`
  场景按 QA 通过准则走 `setup:` 受限门记 S，Skip 文案内嵌环境判据（可审计、可迁移：
  有 root/newuidmap 的环境可转实跑）。
- **UDS 全监听扫描双层口径（f03-04 先例）**：ss 主路径（`-tlnp`/`-ulnp` 按 pid 列
  提取）+ `/proc/net/{tcp,tcp6,udp,udp6}` 与 `/proc/<pid>/fd` 的 `socket:[inode]`
  交集兜底（确定性、不依赖外部工具）；BT/DHT 同端口口径下断言「daemon 名下端口
  集合 ⊆ {bt_listen_port}」+ UDS 连通正对照，构成「无客户端通信 IP 监听」的
  可证伪断言。
- **f16-01#row0 fixture 竞态先例（digest_form HTTP 分支）**：wait_for_status 首见
  downloading 可早于 progress_map.unit 物化（首个分片登记前）→ 形态断言采到空
  unit 假 FAIL。修法与 f17-10 同口径：断言前加有界轮询等稳定态（≤10s @250ms），
  离开目标态/超时交由原断言按真实形态报错——产品零改动，均为 fixture 侧。
- **「中性 tracker slot 未武装返回 127.0.0.1:0 无失败路径」是反模式（f17-10 E-r1 实锤）**：
  ezr 引擎 run_download 是单轮 peer 获取——死 peer（含 port-0 拨号即拒、无重试）使
  worker 即刻退出，join 收尾 `incomplete swarm: 0/N` → 任务毫秒级自败；fixture 的
  stop 与该自败竞速（引擎调度 tick 先插入则自败先发）→ 「停止落 paused」类场景偶发
  假 FAIL，且 error 字段是「daemon 内部错误」极具误导性。修法：中性窗改 sinkhole
  peer（只绑不答的 listener）——拨入成功、握手 reply 无超时挂起，worker 必活至
  kill9，stop 确定性胜出；Given 收尾再重武装真 seeder。凡「构造无 peer 停止态」
  的 fixture 均适用，不要依赖空 peer/死 peer 让任务「稳定停留 downloading」。

## 等价过滤器扩展与差分复用（20261122 hardender 轮实录追加）

- **对已 patch 工具的差分复用修复必须重生成 patch 交付件**：等价过滤器扩展以 patch 形态
  随工作区流转、新沙箱重建工具链时先 clone 后 apply——发现并修复 patch 内的缺陷后，
  patch 文件必须同步从修复后的工作树重新生成（`git diff bb/`），否则下一会话按旧 patch
  重建会把缺陷原样带回；修复记录（缺陷形态 + 判据）写入 handoff 供操作者核阅。
- **复用判据与 stamp 口径必须逐项实测对齐后再采信全量复用**：manifest 复用判据含
  feature_name/feature_path（整路径逐字）/background_hash/scenario_hash/mutation_count
  （= 当 level 的可执行数，即滤选后）/equivalence_filter_hash（nil 或同 hash）多项，任一
  失配即整场景重执行；对全复用的预期结论先用单 feature 探针验证（SkippedScenarios=全部、
  executed=0）再放量——探针的 runner-worker 在零执行预期下才可用占位命令，预期外执行
  会以 infrastructure_error 全灭并在 feature 文件上写入降级 manifest（先 git 恢复再排查）。
- **soft 级复用不校验 implementation_hash（仅 hard 校验）**：产品代码演进（词表迁移等）
  后的 soft 差分运行合法复用历轮 killed 账目，这是工具设计语义（hard 级才要求实现同源）；
  交接写明复用口径与守恒数字，需要重执行证据时用 `--level full`。
