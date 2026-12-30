# Thread / Turn 重构计划

**决定已接受，实施尚未开始。** 基线为 `a646e5f7`。执行顺序见[开发计划](development-plan.md)。

## 设计选择

一个 Task 可经不同 Run 指向多个 Thread，发送和归档却仍以 Task 为单位。调度器创建
Thread，消息路由才启动 Turn。去掉这两层可以让用户选中的上下文与实际执行目标保持一致。
平台登记 Thread 的授权和选包，Codex 拥有标题、实际模型设置、上下文与历史。
关闭、空闲或某轮失败均不能推断整段工作已结束。不预建跨对话工单或定时调度系统。

本次允许一次性替换开发库基线。新基线启用后恢复只追加和校验规则，保留凭据保护。
不自动清除 CODEX_HOME、Workspace 或凭据。切换前继续执行现有授权合同。

## 1. 最终结果

用户在 Workspace 中选择 Copilot、创建对话、连续提问、停止某轮执行、分叉和归档。
浏览器始终提交选中的平台 Thread 身份。一次新消息只启动一个原生 Turn，追问不会创建
新的平台执行容器。历史、刷新和实时展示应落到同一组原生 Item。

```mermaid
flowchart LR
  W[授权 Workspace] --> A[根 Thread A]
  W --> B[根 Thread B]
  A --> U[Turn 1 · 已完成]
  A --> V[Turn 2 · 执行中]
  V --> I[原生 Items]
  A -.原生协作.-> C[子 Thread]
  A -.分叉来源.-> B
```

**删除范围**包括数据库实体、路由、DTO、浏览器缓存和队列中的旧身份、调度 worker、
测试替身、示例、操作手册与 CI 假设。不得建立一张长期的 Session、Execution 或 Job 表
重新占据原位置。保留操作级去重、授权、原生历史、实时事件、审批、Git 清理与交付。

**范围外**包括 Project 归属重构、多用户、自动化调度、重写聊天 UI、业务算法、修改官方
Codex 协议。原生 task skills、命令中的 run、Rust 异步任务和 Workspace 清理作业不按词删除。

## 2. 调查所得与可复查边界

在临时 PostgreSQL 空集群按文件名顺序逐个事务执行 72 份 SQL，检查 public 表列及外键。
实际有 30 张业务表，其中 12 张直接含目标实体或引用列。该检查没有运行 SQLx 服务启动、
真实 Provider 或产品 E2E。路径均相对 apps/web，除非另行注明。

| 证据 | 当前冲突 | 新合同的验收点 |
|---|---|---|
| [创建与发送](../apps/web/src/services/webClient.ts#L490)、[消息路由](../apps/web/server/src/routes/tasks.rs#L384) | 创建分两步，只有启动 Run 有幂等键。发送丢弃选中的 Thread，按 Task 重选 | 创建与首条消息分别去重，指定目标不可漂移 |
| [执行器](../apps/web/crates/run-orchestrator/src/execution.rs#L40)、[消息交付](../apps/web/server/src/routes/tasks.rs#L478) | 队列只创建或分叉 Thread，Turn 走另一条路径。偏好保存晚于交付 | 接受结果与偏好保存分开，不能诱发重复执行 |
| [投影](../apps/web/server/src/event_projection.rs#L271)、[模拟器](../apps/web/crates/codex-adapter/src/fake.rs#L557) | HTTP 与事件都写活跃状态，模拟通知结束 Run | 终态先于 HTTP 响应仍保持终态，真实与模拟通知一致 |
| [分叉](../apps/web/crates/run-orchestrator/src/scheduler.rs#L167)、[归档](../apps/web/server/src/routes/threads.rs#L331) | 同 Task 分叉与整 Task 归档冲突 | 归档任一分支不隐藏另一分支 |
| [Workspace](../apps/web/crates/run-orchestrator/src/workspace.rs#L296)、[浏览器状态](../apps/web/src/services/webClient.ts#L262) | 空闲对话和占用执行资源都可表示成 running | 分开判断执行占用、未决操作、数据保留与删除权限 |
| [WebSocket](../apps/web/server/src/routes/events.rs#L54)、[导航](../apps/web/server/src/routes/projects.rs#L22) | 部分查询或推送只按组织过滤 | 列表、单读、写、重放、实时推送均检查当前授权 |

### 2.1 数据库逐表清单

| 现有表 | 切换动作与约束 |
|---|---|
| tasks、runs | 全删，含 active 索引、状态约束、租约、attempt、fork_source_run_id。新建 threads 授权登记，见 §3 |
| run_events | thread_events，按平台根 Thread 排序与回放，区分事件来源 Thread、Turn、Item，保留投影版本 |
| approvals | 关联根 Thread 和实际发起方，保留 Runtime 实例、决策者、状态和交付不确定性。重启后禁止向新实例提交旧请求 |
| runtime_agent_projections | 根 Thread 作用域内登记官方子 Thread、父子关系与可重建状态，拒绝跨根拼接 |
| runtime_agent_execution_projections | 逐项核对协作面板消费者。只保留可从原生事件重建的必要视图，删去推断的工作流状态 |
| provider_call_metrics | 按根 Thread 与来源事件去重，保留实际模型、用量和子线程来源 |
| artifact_task_grants | 换成 artifact_thread_grants，独立检查 Artifact 访问、保留与撤销。分叉不自动复制授权 |
| artifact_provenance | 删除 producer_task_id、producer_run_id，保留不可变的平台根身份、实际生产 Thread/Turn/Item。无旧表外键，必须单独查列和复合主键，不级联删除来源 |
| inline_map_cards | 唯一键改成根 Thread 与 card_ref，实际来源及地图源校验不变，拒绝跨分支卡片 |
| resource_ref_projections | 按授权根、实际 Tool Item、server、URI 精确定位。显式复用重新授权，不复制资源内容 |
| terminal_sessions | 当前应用只发现 Workspace 删除检查。确认真实写入者和占用语义；有使用则按 Workspace 与进程归属登记，无使用则连表和死检查一起删，保留真实进程保护 |

另查 runner_jobs、audit_log、Workspace 偏好、JSON payload、日志、索引、触发器、种子及
SQLx 查询。runner_jobs 只服务 Workspace 清理，不因名称相似误删。检查外键删除策略，
尤其避免 Workspace 删除意外清除审计、成果或仍需保留的授权证据。

### 2.2 HTTP、事件与调用方

[路由注册](../apps/web/server/src/routes/mod.rs)有 29 个以 /tasks 或 /runs 开头的不同路径。
以下按路径计数，方法与请求体在第一阶段冻结。目标路径是设计草案，`T` 代表
`/api/threads/{id}`，id 为平台根 Thread ID。

| 旧路径组 | 数量 | 新去向 |
|---|---:|---|
| tasks、tasks/{id}、tasks/{id}/runs、runs、runs/{id} | 5 | Workspace 下创建与列出 Thread，T 读取详情，T/fork 独立分叉。删除 Run 列表和查询 |
| tasks/{id}/model-selection、messages | 2 | 创建选择、原生支持的模型设置及 POST T/turns；Profile 默认偏好独立保存 |
| tasks/{id}/events、resource-refs、artifacts | 3 | T 下同名授权查询，事件游标绑定根 Thread |
| runs/{id}/thread 及 turns、token-usage、archive、name | 5 | 合并到 T、T/turns、T/token-usage、T/archive、T/name |
| runs/{id}/cancel、interrupt、steer、compact、review | 5 | 删除笼统 cancel。待发送可取消，已执行按 T/turns/{turnId} 中断或追加，压缩和审核保留原生语义 |
| approval-requests、user-input-requests、mcp-form-requests | 3 | T 下查询，按具体请求身份决策。全局待办与恢复同改 |
| agents、agent-activities、agent-executions、agents/{thread_id}/turns | 4 | T 下协作摘要与授权子 Thread 历史，按实际需要加载 |
| provider-metrics、inline-maps/{card_ref}/sources/{source_id} | 2 | T 下的指标和地图源，重新核对来源、权限和响应缓存 |

还要处理不含这两个前缀的入口：

- 移除 projects/{id}/thread-contexts 三表导航，改用 Workspace 范围分页摘要。复核现有
  threads/{thread_id}/inline-visualizations/{file} 的 ID 语义和已渲染链接。
- routes/profile.rs 的 runId、可选上下文、Apps、MCP 及事件查询，审批决策、独立成果
  下载、资源选择、地图附件、Provider 统计、错误映射、审计和 WebSocket 信封全部换约。
- 同步 crates/platform-contracts、browser/types.ts、browser/client.ts、src/types.ts、
  src/services/webClient.ts、WebApp.tsx、侧栏、审批与输入队列、协作和成果面板。
  删除 pending-thread 占位身份、按 Workspace 猜 Run、全局扫描映射及旧返回形状解析。
  草稿可有本地 UI 键，不能用它请求历史或权限。
- 同步 server/src/security_integration.rs、browser_assets.rs 的旧 SPA 示例、
  apps/web/scripts/real-platform-e2e.mjs、real-deepseek/harness.mjs、turn 合同测试、
  fixtures、Cargo 清单与锁文件、根 scripts、.github/workflows/web-ci.yml。

## 3. 先冻结的合同

### 身份和权限

- Platform 的 threads 保存 id、organization_id、owner_user_id、profile_id、workspace_id、
  可空的 copilot_package_id、codex_thread_id 与时间。对 Profile 内的原生 ID 建唯一约束，
  Workspace 与 Profile 归属一致。根记录只在有确定的原生身份后对外可用。
  子 Agent 的身份另由受根约束的原生协作投影提供，禁止把子 Thread 当独立导航入口。
- 所有请求先从当前认证主体解析组织、用户、Profile 和资源，再检查 Workspace grant、
  所需读写级别、资源状态和精确目标。start、resume、fork、更新时核验原生 cwd，
  复查可信包及能力边界。Browser 不能提交路径或覆盖原生映射。分叉固定同一授权
  Workspace，默认沿用已验证的包且不得扩大权限。输入数据复用仍经文件或精确 Resource。
- 平台 DTO 建议使用 ThreadSummary、ThreadDetail、TurnReceipt、ThreadEvent 和有界的
  操作结果。根平台 ID、来源 Thread、原生 Turn/Item 的类型分开。不得暴露内部
  JSON-RPC、Runtime 请求 ID、绝对路径或凭据。缺少官方能力时显式返回不可用。
- 原生 Thread 状态与 Turn 状态分开展示。未加载、空闲、正在执行、等待输入、失联和
  归档分别取有依据的事实。未确认的执行不显示为已完成或空闲。用户偏好只决定初始选择。

### 幂等与中断

| 时刻 | 行为与持久化 |
|---|---|
| 创建、Fork、发送前 | 由客户端为每次明确意图生成并保留幂等键，作用域包含主体、Profile、操作种类和目标。服务端原子登记请求摘要。同键同输入返回已知结果或待核对状态，异输入拒绝。重放仍检查当前权限 |
| 首次提问 | 将创建与首条消息关联，使用不同操作身份。若 UI 一次提交两者，平台在接受前持久化必要的受保护输入和交付进度，明确清理期限；不得仅存在 React ref 中。无首条消息时不强读尚未物化的历史 |
| 下发中 | 对同一 Thread 串行处理冲突指令。只在原生合同允许时追加；忙时明确拒绝或保留用户可见草稿。两个并发标签不能各自猜测目标。不同 Thread 可并行 |
| Codex 确认 | 保存精确 Thread 或 Turn 回执。偏好、自动标题、指标失败独立报告，不能翻转已接受结果。HTTP 回执只说明交付，不更新已终结的执行状态 |
| 响应丢失、写库失败或重启 | 使用可证明的原生身份和历史有限核对。不能凭文本、时间或最新记录猜测。无证据时明确交付未知，停止自动重发，允许用户查看历史并明确发起新意图 |
| 取消、拒绝、超时 | 未下发可取消；已下发有目标时按原生语义中断，晚到创建结果处理未物化 Thread 的释放。中断失败或超时保留原因，不假报成功。归档单独处理并核对原生结果 |

操作记录仅覆盖需要去重和恢复的命令，明确最短保留窗口、过期键处理、并发唯一约束与
敏感数据清理。不得将操作 ID 用作导航、授权、事件或成果的父键。若官方协议无法证明
某次调用是否已执行，平台只能承诺不自动重复下发，不能承诺跨系统恰好一次。

### 事件和恢复

1. 在 Profile Host 与 Adapter 验证当前类型化通知和真实顺序。处理原生事件早于创建
   回执的情况。在已授权映射建立前禁止推送，按实例和精确身份有界暂存或回查；
   审批等不可由历史重建的请求须可靠登记或明确拒绝。找不到归属时不得挂到最近会话。
2. Platform 按根 Thread 串行分配可提交的回放顺序，原子保存事件和关联投影、审批后
   再发布。验证并发事务提交反序不会导致低序号遗漏。按稳定事件身份去重，不按相同文本去重。
3. WebSocket 首帧认证，推送前核验资源范围。订阅与分页补拉交界去重，断线或慢消费者
   从已应用游标补齐。撤权后停止推送，旧游标不能越权读取。旧事件信封不再解析。
4. Codex 历史决定已物化的 Turn 与 Item。迟到的 started、HTTP 响应或上一轮 completed
   不得覆盖后续 Turn。重启时分清浏览器、Platform 和 Profile Host 的不同存活情况，
   未决审批核对实例，无法恢复时给出可见结果。

## 4. 实施顺序和交付单元

在独立重构分支上按下面的依赖顺序工作。阶段是审查边界，不能部署混合版本。
先落可独立验证的改动，涉及旧合同删除、Schema、全部调用方和 E2E 的变更在同一切换版本
合并。若某个提交必须靠临时兼容层才能通过验证，将相依改动合并提交。

| 阶段 | 主要负责人和动作 | 退出条件 |
|---|---|---|
| P0 定合同与基线 | Platform contracts、Adapter 和测试。冻结 §2、§3 的 DTO、路由、能力、授权及错误表。采集真实 app-server 的创建、首次发送、连续两轮、打断、恢复、分叉和归档通知 | 真实记录去敏，确认空 Thread、晚到事件和断线的处理。为 §5 竞态写可复现测试，记录原版请求量和延迟 |
| P1 分离 Workspace | 从 run-orchestrator/src/workspace.rs、execution.rs、lib.rs 拆出 Workspace 授权、创建、移除和清理 worker；保留 git-runtime 的 Git 边界 | 托管目录、登记目录、子工作区、活跃进程、清理重试和重启测试独立通过。旧 Run 占用查询在 P2 同步替换 |
| P2 身份与建库 | platform-store、platform-contracts、server。按 §2.1 建新基线和约束，定义统一授权查询、操作去重和资源占用。将显式初始化与正常启动分离 | 临时空库初始化、二次启动、旧库拒绝、同组织不同用户与 Profile 拒绝。旧库和空库正常启动不得自动写 DDL |
| P3 原生写路径 | Platform Thread 服务、routes/threads.rs、codex-adapter、profile-host。实现创建、分叉、首条消息、追问、追加、中断、压缩、审核、归档和恢复。消除 HTTP 与事件竞争写状态 | 同键重放、异键冲突、取消与成功交错、首轮前刷新、错误注入、原生 cwd 拒绝通过。无旧调度器启动 Thread |
| P4 事件与关联资源 | event_projection.rs、approval-service、routes/events.rs、runtime_agents.rs、artifacts.rs、inline_map_cards.rs、resource_ref_projections.rs、profile.rs 等按 §2 和 §3 切换 | 根与子事件归属正确，刷新、回放、权限撤销和重启收敛。审批、地图、资源、成果、指标端到端可用 |
| P5 浏览器与所有调用方 | browser、src、真实验收脚本。直接消费 Thread DTO，移除 Run 轮询和跨 Workspace 寻址。发送、队列和错误绑定原目标。协作详情按需加载，成果独立获取 | 双标签、快速切换、空会话、分叉、刷新、失败保留草稿与历史一致性通过。普通对话无协作详情的固定请求 |
| P6 删除与切换 | 删除 routes/tasks.rs、routes/runs.rs、旧 crate 和 worker 接线、旧 DTO、模拟通知、测试与旧迁移集。重建清单、锁文件和 fixtures。更新产品要求、架构、安全、验收、运行手册、教程、根及 Web AGENTS 和 CI | §5 全部强制门通过。列明未执行的外部验证，真实产品验收未通过前不宣布完成 |

P1 可以先独立交付不改变外部行为的提取。P2–P6 是一次不可拆开部署的切换。
P3 与 P4 共同定义事件早到、授权和回执事务边界。P5 的 UI 测试可从 P0 的新 DTO 开始。
每阶段按所有者复查 diff，不能通过跳过测试或保留双轨实现获得绿灯。

## 5. 验收矩阵

- [ ] **身份** 同一 Workspace 两个根、同一根多个子、两个 Profile 的同名原生 ID。
  发送、历史、控制、MCP 查询、审批、文件与成果均不得串线。覆盖撤权、只读、错误 cwd、
  未安装包、伪造目标、旧实例和另一组织。
- [ ] **交付** 同键并发、同键改输入、创建与首发之间刷新、接受后断网、数据库写失败、
  偏好保存失败、确认前取消、超时后晚到。统计实际 start 调用次数；未知结果不得自动重发。
- [ ] **执行** 快速完成早于 HTTP、相同文字连续发送、旧轮完成晚到、切换 Thread 后收到旧响应、
  两个标签并发、执行中追加和停止、失败或中断后正常继续。模拟器仅使用正式协议通知。
- [ ] **恢复** 分别重启 Web、Platform、Profile Host。验证空 Thread、部分输出、待审批、
  待输入、MCP 表单、子 Agent、事件缺页和乱序。比较实时、补拉和重新读取的 Item 身份、顺序与终态。
- [ ] **分叉与交付** 任一分支归档不影响另一支；分叉不能继承未授权成果。验证报告下载、
  实际地图 Artifact 引用、地图源、内联 HTML、精确 MCP 引用、凭据脱敏及生产者删除后独立保留。
- [ ] **资源** 空闲 Thread 不冒充正在执行。待核对交付、活跃根或子进程、未决审批、终端、
  子 Workspace、并发删除与新建均有明确保护。删除前锁定或转入 removing，禁止新执行穿透。
- [ ] **无兼容** 旧路径无法访问或触发操作，旧请求字段不会被静默忽略，旧数据库明确拒绝。
  检查 public schema、约束、索引、DTO、日志、浏览器存储、脚本和种子无旧实体。
  本计划与拒绝测试中引用旧名允许保留。对原生协议术语单独审查。
- [ ] **性能** 同机同数据集对比创建至首条可见 Item、冷打开、列表、每轮 HTTP 次数和
  SQL 次数，记录样本量、p50/p95。要求 Run 轮询和跨 Workspace 定位扫描均为零，普通单 Agent
  不加载协作明细；调查退化并记录原因。
- [ ] **产品链路** 从空 Profile 开始，普通对话和显式选包各跑一次。验证仓网基线、
  新增仓与最少仓三题，包含真实报告、地图和恢复。原生子 Agent 另用独立样例验证，
  不恢复已删除的多 Agent 仓网包。

### 验证入口

从仓库根执行。数据库测试只连接一次性测试库。以下命令供实施阶段使用，当前没有宣称通过。

```bash
./scripts/check-migration-integrity.sh
(cd apps/web && cargo fmt --all -- --check)
./scripts/test-web-rust.sh
TEST_DATABASE_URL="${DISPOSABLE_TEST_DATABASE_URL:?}" ./scripts/test-web-rust.sh -p open-web-codex-server -- --ignored --test-threads=1
(cd apps/web && npm run check:no-desktop && npm run lint && npm run typecheck && npm run test && npm run build)
(cd apps/web && npm run test:codex-harness && npm run smoke:codex-app-server)
(cd apps/web && npm run test:e2e:real-platform)
(cd apps/web && npm run test:e2e:real-deepseek-single-agent)
```

上例只展示服务端数据库门。另对拆分后的 Workspace、Thread 和 secret-store 分别使用独立空库运行 PostgreSQL 测试，替换 CI 旧 crate 名。Provider、Adapter 和 Host 的真实探针另备 CODEX_BIN、Python 与 FastMCP，按测试前置条件单独执行。显式重建脚本用隔离环境测试。
真实 Provider 按运行手册配置且不输出凭据。若发现官方协议缺口，先按 AGENTS 评估替代方案，
未另行裁决前不改 codex/。变更协议时另走完整生成、schema、Codex 和真实 smoke 门。

### 断代与失败处置

1. 固定旧版代码、前端资源、数据库与 Profile 的一致恢复点。使用独立新库验证新版本。
   旧库不做在线 ALTER、回填或双写。停掉旧写入和后台 worker 后才切换，不并行启动同一 Profile。
2. 新基线替换整套历史 SQL 和 SHA256SUMS，校验脚本继续生效。普通启动只检查基线。
   更新 rebuild-development-database.sh、启动器、部署脚本和 CI，显式初始化必须单独可用。
   导出与恢复 Provider、模型、Maps 加密配置前后校验身份、密钥关联和工具版本，失败即停。
3. 不导入旧工作映射、事件、审批、资源引用或成果授权。旧 Profile 中即便仍有原生历史，
   也不得凭发现结果授予访问。开发库销毁、目录清除和凭据删除均不属于这份计划的执行授权。
4. 切换前失败则弃用新环境。切换后若需回退，停止新写入、封存新状态，
   恢复相互匹配的旧版与旧环境。新产生的工作不会自动回流，先明确损失范围再执行回退。
