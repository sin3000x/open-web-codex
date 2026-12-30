# 进阶：Skills 与 Roles

> **适合谁**：最小单 Agent 已通过，准备拆分专业角色或收紧能力的开发者
> **预计时间**：15 分钟
> **前置条件**：理解 [Copilot 核心概念](../concepts.md)
> **完成结果**：每个 Role 只有必要 Skill/Tool，Root 与 child 职责不重叠

## Skill 写方法

Skill 应描述业务目标、需要的信息、可自行判断与必须询问的边界、失败终态、回答质量。不要写
Transport、安装路径、固定重试、缓存协议或第二套协作流程。Tool 已可用时直接使用；只有当前
确实不可用时才做原生 Tool Search。

## Role 写分工与权限

Role 的 `developer_instructions` 保持短而硬：职责、不做什么、失败如何停止。Skill 开关放
`[[skills.config]]`；MCP policy 放 `plugins.<tool>.mcp_servers.<server>`。Role 不写 server command，
也不能启用 manifest 未声明的 Skill/Tool。

## 拆成多 Agent 的判断

只有当工作可形成稳定专业边界、权限确实不同、child 有清楚终态时才拆。Root 负责用户目标、必要
选择和最终解释；child 只执行有界任务。Root/child 使用 Codex 原生 context、mailbox、wait 和
follow-up，不在 Platform 新建消息或结果 API。

多角色示例见 [meeting-action-review](../../../../copilots/meeting-action-review/)。仓网由一个 Root 直接执行。

## 成功信号与失败跳转

成功信号：`validate` 能证明所有引用一致，`test` 能从 canonical history 证明目标 Role 调用了其
被授权 Tool，Root 不越权。若引用失败，见
[Role 找不到 Skill、Tool 或 server](../testing-and-troubleshooting.md#role-找不到-skilltool-或-server)。

## 发现与授权

- 每轮只显式选择一个常驻 Root Skill。直接执行业务的 Root 用 `[root].task_skills = "all"`
  发现任务 Skill，纯协调 Root 用 `"none"`。child 由原生 Role 配置确定范围。
  Catalog 提供 name、description、可选 metadata.short-description 和 locator。
  命中后才按精确 locator 读取正文和 references。平台不复制目录或接受浏览器传入路径。
- prepared Capability Root 和显式启用的 MCP server 是授权上限。每个启用的 server
  以 `omit_tools_from = ["direct"]` 提供全部已声明 Tool，不维护 enabled_tools 名称白名单。
  Runtime 只在授权范围搜索。发现不会绕过审批，也不会扩大文件、凭据或成果权限。
- 已完成的 client ToolSearchOutput 由原生历史保留。Chat 只对完整有效的 call/output 对
  生成当前请求的 schema 与反向映射。新 Turn 或 resume 后可复用仍可见的工具；
  ToolRouter 最终裁决。缺少类型化支持时不得模拟搜索、回放工具或注入全量 schema。
