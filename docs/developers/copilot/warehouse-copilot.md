# 开发仓网 Copilot

> **适合谁**：准备维护仓网参考实现的开发者
> **预计时间**：45 分钟阅读与静态检查；真实三轮 Web 验收另计
> **前置条件**：先完成[第一个 Copilot](first-copilot.md)，并能启动本地 Web
> **完成结果**：能复用根级 Planner/Maps，维护单 Agent 仓网包，并完成 12h → Balikpapan → 90% 三轮地图验收

仓网参考实现不是新人模板的“大号复制品”。它已经把算法放在两个根级共享 Tool 包中：

```text
tools/warehouse-network-planner/   # 数据准备、路线、时效、成本、场景和选址
tools/warehouse-network-maps/      # 地图卡片创建与修订
```

仓网 Copilot 只装配这些能力，不复制算法：

```text
copilots/warehouse-network-single-agent/  # 一个 Root 独立完成
```

仓网只维护单 Agent 包。
想看带 child Role 的包结构，可以读业务中性的 `copilots/meeting-action-review/`。

## 1. 先检查共享 Tool，再看 Copilot

根级 Tool 使用严格 `tool.toml` 和 `runtime.toml`。仓库包装器已经把共享注册表固定为 `tools/`，
不要再传 `--tool-registry-root`，也不要把 Planner 或 Maps 复制进 `copilots/`。

先验证现有包：

```bash
./scripts/copilot.sh validate ./copilots/warehouse-network-single-agent
```

期望摘要：

```text
Copilot package 'warehouse-network-single-agent' is valid.
  skills: 4
  agents: 1
  tools: 2
```

成功信号：包通过，并只声明 `supply_chain` 与 `map_utils` 两个共享 Tool。失败时先看
[共享 Tool 找不到](testing-and-troubleshooting.md#共享-tool-找不到)。

## 2. 单 Agent 包的组成

一个 Copilot 只有一个 Root。仓网包是
`warehouse-network-single-agent`。它的 `copilot.toml` 必须具备下面的精确关系：

```toml
schema_version = 1
id = "warehouse-network-single-agent"
display_name = "Warehouse Network · Single Agent"

[root]
skill = "warehouse-single-agent"
agent = "warehouse_single_agent"
task_skills = "all"

[[skills]]
id = "warehouse-single-agent"
path = "skills/warehouse-single-agent"

[[skills]]
id = "warehouse-data-preparation"
path = "skills/warehouse-data-preparation"

[[skills]]
id = "warehouse-single-network-planning"
path = "skills/warehouse-single-network-planning"

[[skills]]
id = "warehouse-single-map-delivery"
path = "skills/warehouse-single-map-delivery"

[[agents]]
id = "warehouse_single_agent"
role = "agents/warehouse_single_agent.toml"

[[tools]]
id = "supply_chain"
package = "warehouse-network-planner"

[[tools]]
id = "map_utils"
package = "warehouse-network-maps"
```

完整当前文件以
[`copilots/warehouse-network-single-agent/copilot.toml`](../../../copilots/warehouse-network-single-agent/copilot.toml)
为准。`package` 由根级共享注册表解析；不要改成 `root = "../..."`，也不要手写 Tool 启动命令。

单 Agent Role
[`warehouse_single_agent.toml`](../../../copilots/warehouse-network-single-agent/agents/warehouse_single_agent.toml)
同时启用四项 Skill、`supply_chain_data`、`supply_chain` 和 `map_utils`，并显式
`multi_agent = false`。它可以独立完成一条仓网任务，但不创建 child Agent。Root Skill
`warehouse-single-agent` 按问题类型指明对应的分析 Tool（现状用 `evaluate_baseline`，仓库增减用
`evaluate_scenario`，达标选址用 `find_sites_for_service_target`），每类问题一次调用即返回基线、方案
和对比，常见问题只靠它完成；其余三项
Skill 只在首次准备数据、少见的路线/成本补齐分支或报告与改图时读取。

成功信号：业务计算仍只在共享 Tool；单 Agent 包只拥有方法、权限和装配。若只是为了省事把
Tool 代码复制进包，当前步骤没有通过。

## 3. 精确声明浏览器交付

中间 Resource 仍由 MCP provider 拥有；只有明确的最终报告或地图进入 delivery。仓网 manifest
声明四类当前交付：

| delivery ID | producer | kind | 用途 |
| --- | --- | --- | --- |
| `network-planning-report` | `supply_chain.publish_network_planning_report` | `workspace_artifact` | 最终 Markdown 报告 |
| `network-map-card` | `map_utils.create_network_map_card` | `inline_geojson_map_card` | 标准仓网地图 |
| `network-map-card-custom` | `map_utils.create_map_card` | `inline_geojson_map_card` | 用户明确要求的自定义地图 |
| `network-map-card-revision` | `map_utils.revise_map_card` | `inline_geojson_map_card` | 已有地图的样式修订 |

标准地图声明必须精确写 producer 和媒体类型：

```toml
[[deliveries]]
id = "network-map-card"
server = "map_utils"
tool = "create_network_map_card"
kind = "inline_geojson_map_card"
schema = "map.v3"
mime_type = "application/vnd.open-web-codex.map-card+json"
display_name = "Warehouse network map"
```

Platform 不会从最终文字、Tool 显示名或普通 Resource 猜测交付。修改 producer 时，要在同一改动中
更新 manifest、Role allowlist、schema/fixture 和 Web 验收。详情见[交付与 UI](advanced/deliveries-and-ui.md)。

## 4. 完成本地门

```bash
./scripts/copilot.sh check ./copilots/warehouse-network-single-agent \
  --workspace "$(mktemp -d)"
```

本地门的确定性测试断言 `discover_workspace_sources` 返回空 `sources`，因此 `--workspace` 必须是一个新建的空目录；把仓库根目录当 Workspace 会因超过 500 个受支持文件而返回 `workspace_source_limit_exceeded`。

命令应输出 `passed validate, prepare, dev, and test`。当前 manifest 的本地测试是小而确定的
正常链，不代替真实模型和三轮业务验收。

需要把修改装入本地服务时：

```bash
./scripts/copilot.sh sync ./copilots/warehouse-network-single-agent \
  --workspace "$(mktemp -d)"
```

`sync` 每次都会先跑完整 `check`，再冷重启服务。成功信号是包 ID 与健康重启都被确认；失败见
[同步失败](testing-and-troubleshooting.md#同步失败)。

## 5. 做三轮真实 Web 地图验收

在一个新的 Workspace 上传
[`apps/web/scripts/fixtures/warehouse-network/mock_data/`](../../../apps/web/scripts/fixtures/warehouse-network/mock_data/)
中的六个业务文件，不上传 `manifest.json`。新建 Task，选择单 Agent 仓网包。
在**同一个 Task**按顺序发送三轮：

### 第一轮：12 小时基准

```text
根据我上传的文件计算 12 小时时效达标率并绘制地图。
```

验收：`evaluate_baseline` 的结构化结果同时包含 12 小时的城市达标率与需求量加权达标率；地图来自已计算分配，出现
标准 `create_network_map_card` 交付。

### 第二轮：只新增 Balikpapan

```text
只新增候选仓 Balikpapan，评估 12 小时时效达标率相对上一轮的变化，并绘制对比地图。
```

验收：`evaluate_scenario` 结果的 `added_warehouses` 精确是 `WH-CANDIDATE-BALIKPAPAN`，
`removed_warehouses` 为空；结果同时给出基线、方案以及城市和需求量加权变化，随后产生新的地图。
不要只凭回答文字出现 “Balikpapan” 判定通过。

### 第三轮：90% 的最少新增仓

```text
在 12 小时需求量加权达标率达到 90% 的前提下，找出最少的新增仓库数量和选址结果，并用地图展示。
```

验收：`find_sites_for_service_target` 的结果明确说明是否可达；可达时给出经 Tool 验证的最少新增数、精确选址和达标率，并生成
第三张地图；不可达时明确失败，不能伪造一个 90% 方案。

三轮共同成功信号：每轮都有结构化业务结果和独立地图卡片；第二、三轮复用同一 Task 中已经确认
的数据，而不是重读预览或从模型文字重建。页面刷新后仍能从正式 Task 历史看到三轮结果。

失败时先按现象进入 [Web 与真实业务验收](testing-and-troubleshooting.md#web-与真实业务验收)，
再判断 owner，不能用 Prompt 强制固定调用顺序来掩盖问题。

## 完成检查

- [ ] Planner 与 Maps 只保留在根级 `tools/`，Copilot 通过 registry 的 `package` 引用；
- [ ] 仓网包只有一个 Root，每类业务问题由一个分析 Tool 回答；
- [ ] 报告和地图 producer 有精确 delivery 声明；
- [ ] 包的 `check` 通过；
- [ ] 12h → Balikpapan → 90% 三轮都有真实结构化结果和地图。

## 维护 Planner 与 Maps 时的约束

仓网由一个 Root 处理。语义判断和追问交给模型，输入校验、复用、矩阵、计算和交付由 Tool 执行。
拆分角色的单元测试使用自带样例包，不依赖仓网产品包。

### 准备数据

1. `inspect_workspace_sources` 只检查原始来源的精确单元（文件、工作表或数组），拒绝 prepared
   路径。workspace_source_profile.v3 对完整记录流式统计类型、空值、去重数、数值范围和
   有界代表值，跟踪超过 256 个值时标明非精确。role_assessments 只辅助映射。
   业务查询使用 query_prepared_network_input。国家可显式指定或取唯一行政区目录的
   country_code，冲突或缺失时追问。行政区目录不充当规划角色。
2. `prepare_network_input` 在读取前后核对选中来源、映射及行政区内容。只有选中数据的
   歧义、单位或冲突需要追问。needs_input 不写文件，source_changed 最多重新检查一次。
   ready 时原子新建 prepared_network_input.v2，保留来源单元、映射、原始及行政区摘要、
   国家、角色、计数、质量问题和 selected_source_identity。数据或地理补全发生变化时
   重新生成完整文件，不覆盖上传源。准备、导航请求、计算证据与交付分别置于
   outputs/warehouse-network/ 下的 prepared、requests、calculations、deliverables。
3. `resolve_prepared_network_input` 只读检查显式候选路径和 required_roles，未选来源变化
   不影响复用。按国家与所需角色的规范化记录分组。等价时优先角色最多、其次路径最小，
   返回 equivalent_count。不同组返回 prepared_selection_required，无新鲜输入返回
   prepared_unavailable。已明确指定的 ready 快照可独立读取，复用和地理准备另验来源新鲜度。

### 分析与证据

| 对外分析 Tool | 计算范围 |
|---|---|
| evaluate_baseline | 现有仓 |
| evaluate_scenario | 现有仓和指定新增候选。增减按 ID 或唯一精确名称，拒绝歧义与模糊匹配 |
| find_sites_for_service_target | 全部仓，求满足目标的最少新增仓 |

- 未指定 prepared 路径时按问题角色解析唯一可复用输入，报告实际路径。缺路线或报价且
  用户未选口径时一次汇总 needs_input，由 Root 用原生 request_user_input 询问。
  选择后调用同一分析 Tool。禁止自动准备、猜口径或发布残缺的 ready 结果。
- 路线、导航、成本矩阵保存规范化 warehouse_ids。全部候选统一归为 all_warehouses。
  同一次比较的基线与方案共用相同范围的路线和成本，基线仅评估现有仓。复用 pair 须匹配
  prepared identity、方法、参数、仓集合和精确端点事实。Haversine 只补缺失线路，保留已给事实。
  报价均值、指定成本或补充报价须有用户依据。脚本仅在授权后聚合同一输入，逐字段核验证据。
- minimum_feasible 在一个预算内最多两阶段，先最小化新增数，再固定数量最小化成本。
  未证明最优标记 feasible_only，报告数量与证明状态。exact 只做固定仓数优化。
  network_plan_comparison.v2 要求同一输入身份与有效分配。报告区分单一基线与真实对比。
  矩阵、导入、求解与比较均在 Planner 内部完成，模型只接收业务结果与交付所需引用。
- 真实导航由 create_navigation_matrix_request 生成精确缺失线路和预估计费量，经原生费用确认
  后由 map_utils.execute_navigation_matrix 分批执行。分析 Tool 内部导入时校验身份、端点、
  范围和 Provider 来源。不可达、Provider 错误分别返回，不得伪作零距离或偷偷改用估算。
- Planner 根据真实分配和时限生成 attained、missed、unassigned 与 GeoJSON。
  create_network_map_card 用精确 data_ref 装配图层，Maps 不重算时效。行政区先经
  publish_workspace_geojson(require_polygon=true) 校验。用户明确要求特殊样式才用底层卡片工具。
  地图服务不可用时，仍允许与其无关的分析。
