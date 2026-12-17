# 企业多 Agent 平台的架构选择

本文解释长期设计取舍。产品目标见[产品愿景](product-vision.md)，交付顺序见[路线图](roadmap.md)
和[开发计划](development-plan.md)。判断一个能力能否使用，请核对[系统架构](architecture.md)和
[能力基线](capability-baseline.md)。

## 从一个决策问题出发

假设零售企业要决定是否在华东新增区域仓。决策者需要知道现网的服务缺口、候选仓能改善多少、
成本如何变化，以及哪些结论依赖未确认的报价。先确定这些问题需要哪些证据，再决定怎样分工。

| 情况 | 合适的执行方式 | 主要代价 |
| --- | --- | --- |
| 输入已确认，计算规则固定 | 领域 Tool 直接计算 | 需要定义单位、完整性检查和失败结果 |
| 需要反复澄清口径，多个步骤共享同一组假设 | 单 Agent 结合 Skill 与业务 Tool | 长任务需要管理上下文 |
| 多个独立假设可以并行核实，或需要独立复核 | 经授权的原生子 Agent | 增加交接、等待、冲突处理和推理成本 |
| 需要跨人员审批和追责 | 平台记录授权、审批和审计，Runtime 继续执行 | 必须处理过期决定、断线和重复投递 |

仓网的基线评估和方案求解共享准备输入。把路线、成本、评估拆成多个角色，会让模型反复转发
相同引用，任何一次转发错误都可能改变结果。[ADR-026](adr/026-single-agent-warehouse-copilot-and-business-question-tools.md)
因此选择单 Agent，把确定性步骤放进按业务问题划分的 Tool。增加角色前，应在同一组任务上比较
结果正确率、人工纠正次数、耗时和成本，并列出哪些步骤可以独立失败和重做。

## 谁决定、谁执行、谁保存

```mermaid
flowchart LR
  B[浏览器] -->|用户操作| P[平台]
  P -->|已授权的执行请求| H[Profile Host]
  H -->|app-server| R[Codex Runtime]
  R -->|原生协作| C[子 Agent]
  R -->|调用| T[领域 Tool]
  T -->|中间结果| M[MCP Resource]
  T -->|普通文件| W[授权 Workspace]
  P -->|授权和保留| A[最终交付 Artifact]
```

- **平台**回答谁能执行、在哪个 Workspace 执行、何时需要批准，以及哪些结果可以交付。
  一次 Run 记录一次调度尝试。重试与取消不应改变 Workspace、Thread 或既有交付物的所有权。
- **Codex**负责上下文、推理、原生协作和工具执行。根 Thread 可以分派和综合任务。
  另建平台调度循环会使两个执行者同时判断何时继续，重连时尤其容易重复执行。
- **能力包**描述模型能使用的知识和工具。Skill 解释业务规则，Tool 检查输入并执行确定性操作。
  包存在、已安装、Runtime 已发现、调用成功是不同的事实。Task 选包和共享 Tool 的边界见
  [ADR-019](adr/019-task-selected-copilot-packages-and-shared-tools.md)。
- **浏览器**呈现已授权的投影。刷新后应能从权威数据恢复，关闭页面不应影响任务语义。

企业环境还需要隔离不同用户的 Profile、凭据、缓存、事件订阅和执行根。角色说明或提示词无法
强制隔离。启用多用户前须验证并发访问、撤权和跨用户拒绝，详见[安全模型](security-model.md)。

## 如何交换信息

共享看板便于查阅，但如果每次工具调用都把数据复制到平台，平台就必须同时处理版本、
读写冲突、删除、权限和恢复。优先按信息的用途选择已有通道。

| 内容 | 权威来源 | 恢复与边界 |
| --- | --- | --- |
| 分工、追问和子任务结论 | Codex Thread、原生消息和终态 | 恢复官方历史，避免用相同文本关联不同 Item |
| 可查询的中间数据 | 提供方的 MCP Resource | 从获授权的 Tool Item 取得精确 server 和 URI，重新读取时验证权限 |
| 用户需要查看或继续编辑的数据 | 授权 Workspace 内的文件 | 校验相对路径及符号链接，按实际文件内容重新检查输入 |
| 正式报告和地图 | 有独立身份的 Artifact | 按交付物权限和保留策略读取，生产 Run 只提供来源信息 |

例如，用户修改了候选仓后，需要重新核实受影响的准备输入。是否能复用某对起终点的路线或
成本，由掌握算法和参数的领域 Tool 判定。平台无法仅凭文件名或上一次对话判断数据仍然有效。
参见 [ADR-023](adr/023-workspace-prepared-inputs-and-domain-geospatial-execution.md) 和
[ADR-025](adr/025-source-unit-prepared-v2-reuse.md)。

## 用失败场景检验设计

| 场景 | 应验证的结果 |
| --- | --- |
| 缺少路线或报价 | 一次呈现需要用户决定的问题，未确认前不发布可消费的完整结果 |
| 两个浏览器同时提交审批 | 只有有效版本的决定生效，另一个请求得到明确结果 |
| 工具已产生副作用，连接随后断开 | 先核实执行状态，缺少幂等合同的操作不自动重试 |
| 子 Agent 中断或超时 | 能区分部分结果、失败和完成，根 Thread 可以解释结论的缺口 |
| 用户切换 Workspace 或权限被撤回 | 旧引用和订阅不会绕过新授权检查 |
| Run 被清理 | 仍在保留期内的交付物可按独立权限读取 |

这些场景用于评审方案。是否已通过验证由能力基线记录。

## 历史方案与决策依据

[ADR-017](adr/017-clean-copilot-platform-spine.md) 曾研究独立工作状态、统一数据接入、
平台资源中介和分层发布。[ADR-018](adr/018-built-in-network-copilot-runtime-closure.md)
收回了这些职责，明确了原生执行、数据交换与交付边界。旧方案的工作包不能直接作为实施清单。

完整推演和四份专题研究可在 Git 提交 `e22d0f20` 的 `docs/` 目录中查阅。
如需重新评估某项设计，先说明现有机制无法满足的实际任务、需要增加的权威状态和验证方式，
再通过[架构决策记录](adr/README.md)确定范围。

## 延伸阅读

### Agent 与 Workflow

- Anthropic, [Building effective agents](https://www.anthropic.com/engineering/building-effective-agents)
- Anthropic, [How we built our multi-agent research system](https://www.anthropic.com/engineering/multi-agent-research-system)
- Google Cloud, [Choose a design pattern for your agentic AI system](https://docs.cloud.google.com/architecture/choose-design-pattern-agentic-ai-system)
- OpenAI Agents SDK, [Agent orchestration](https://openai.github.io/openai-agents-python/multi_agent/)

### Codex 多 Agent

- OpenAI, [Multi-agent — Codex](https://learn.chatgpt.com/docs/agent-configuration/subagents.md)

### MCP

- Model Context Protocol, [Versioning](https://modelcontextprotocol.io/docs/learn/versioning)
- Model Context Protocol, [Specification 2025-11-25](https://modelcontextprotocol.io/specification/2025-11-25)
- Model Context Protocol, [Experimental Tasks](https://modelcontextprotocol.io/specification/2025-11-25/basic/utilities/tasks)

### Durable Workflow

- Temporal, [Workflow](https://docs.temporal.io/workflows)
- Temporal, [Event History](https://docs.temporal.io/encyclopedia/event-history)

### Blackboard

- Lee D. Erman et al., [The Hearsay-II Speech-Understanding System](https://www.ijcai.org/Proceedings/77-2/Papers/055.pdf)
- Penny Nii, [The Blackboard Architecture: Example Systems](https://wrap.warwick.ac.uk/id/eprint/60797/12/WRAP_cs-rr-101.pdf)

### Agent Security

- OWASP, [AI Agent Security Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/AI_Agent_Security_Cheat_Sheet.html)
