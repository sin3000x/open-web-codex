# 系统架构

当前代码仍使用 Task 和 Run。删除它们的[重构计划](thread-turn-refactor-plan.md)单独维护。
以下说明现有路径和各层必须遵守的边界。验证范围见[能力基线](capability-baseline.md)。

## 从浏览器到 Codex

```text
WebApp → webClient → browser/client
       → Platform Server (REST + WebSocket) → PostgreSQL
       → CodexAdapter → Profile Host → Codex app-server → Skills / MCP / Provider
```

| 所有者 | 责任与入口 |
|---|---|
| Browser | apps/web/src 管交互与可丢弃视图。只访问已认证的 Platform API。无桌面壳、sidecar、独立代理或第二网关 |
| Platform | apps/web/server 以 Axum、Tower、Tokio 组合路由和依赖。crates/platform-contracts 定义有界 DTO，platform-store 用 SQLx 访问 PostgreSQL。领域逻辑放在相应库中 |
| 身份与配置 | auth、profile-registry 解析主体和 Profile；provider-service 管 Provider 配置，secret-store 管加密凭据。只有拥有该 Profile 的进程接收对应凭据 |
| 执行与文件 | run-orchestrator 现管启动、租约、恢复和 Workspace 清理；git-runtime 管仓库、托管目录及文件边界。approval-service 负责请求与决策 |
| 桥接 | codex-adapter 提供类型化操作，真实实现经 profile-host 的版本化 JSONL 通道访问 app-server。Fake 仅供开发测试。每个 Profile 使用隔离持久的 CODEX_HOME 和一个主进程 |
| Codex | 拥有 Thread、Turn、Item、上下文、历史、压缩、记忆、Agent 调度、Provider 传输，以及 Skill、Plugin、MCP 的发现与执行 |

浏览器只见授权投影，不得透出原始协议、RPC 请求 ID、服务器绝对路径、配置键路径或凭据。
Runtime 能力以类型化发现和生成合同为准，平台能力以授权持久事实为准。不得按名称、文件、
版本、报错或 UI 猜测支持。真实调用前仍需核对授权与能力。

## 当前对话路径

1. Workspace 属于 Project，独立于对话。用户显式选择目录和 Copilot，Task 固定一个
   Workspace 和包 ID。Run 引用同一目录，只有显式 Workspace 操作可以创建 clone/worktree。
2. 浏览器创建 Task、提交带幂等键的 Run，再等待 Thread。worker 领取租约并启动或分叉
   原生 Thread，Run 保存 Codex ID。启动、冷恢复和更新必须验证授权 cwd。Root 和子 Agent 共用该目录。
3. 消息路由按 Task 选择 Run，直接调用 Adapter 启动 Turn。Codex 保有实际模型设置；
   平台偏好用于初选。Thread 是可以继续的上下文，Turn 才有完成、失败和中断。
4. 事件和审批先持久化再发布。WebSocket 首帧认证，断线按游标补拉。实时、回放和
   历史必须收敛到同一原生 Item。投影不得发起 Turn、替代审批或调度 Agent。
5. 原生协作使用 spawn、wait、mailbox、steer 和 follow-up。按是否需要历史明确选择
   fork_turns。子 Agent 表单由原请求接收决定，Root 不转发问题或复制上下文。

## Copilot 发现与安装

- 只枚举部署指定的 `--copilots-root` 一级目录。严格解析 copilot.toml 中的 ID，从
  `--copilot-prepared-root` 解析对应 descriptor。非法、重复、缺失或 revision 不符明确失败。
  不扫描 Workspace、Profile 或源码路径猜包。浏览器只选择稳定 ID，不能提交目录和配置。
- 每包一个 Root Skill，可选一个 Root Agent 配置。存在可用包时用户必须显式选择；
  没有发现包的部署才允许普通无包工作。不能用提示词、别名或默认仓网包兜底。
- SDK 按显式 Tool registry 的一级 tool.toml 和 runtime.toml 解析共享实现。按 preparation
  fingerprint 在 build_store_root 原子构建，共享下载缓存，descriptor 引用发布结果。
  只回收无引用构建。失败保留诊断，禁止启动旧 descriptor。
- 冷启动前按 Profile 收敛 active 包。Skill 与可安装 child Role ID 全局唯一，冲突失败。
  Root config 按 package ID 选择，不能注册成 child。只管理明确归属的文件，禁止覆盖
  用户 Role 或私改隐藏配置。安装表只记录期望、版本、受管目标和失败。
- 平台只呈现 Installed、Configured、Unavailable、Failed。准入校验 active 与配置版本。
  每次状态查询至多一次 skills/list，不扫描历史子线程推断可用性。实际执行由当前 Runtime 判定。
  [发现范围与审批规则](developers/copilot/advanced/skills-and-roles.md)适用于所有包。

## 文件、引用与交付

| 数据 | 约束 |
|---|---|
| 普通文件 | Workspace 内共享，校验相对路径和 no-follow 边界。拒绝绝对路径、穿越、符号链接逃逸、模糊 source_ref 与旧 asset/Dataset ID。原子新建，覆盖须明确授权 |
| 中间 Resource | 内容归 MCP provider。只投影官方 Tool Item 中精确、已授权的 server 和 URI。显式选择后重新授权。不得从模型文字推断、复制内容、建立版本库或中转服务 |
| 最终 Artifact | 只收用户交付，校验声明的 producer 与 verifier，独立授权和保留。生产者 ID 只记来源，不能作为授权或 Agent 输入 |
| 对话内展示 | [地图与 HTML](developers/copilot/advanced/deliveries-and-ui.md)分别使用经过验证的地图卡片与 Thread 作用域文件。HTML 展示快照不产生 Workspace 数据版本 |

平台不提供 Task 间通信、私有文件层、覆盖层、写时复制、数据注册与绑定或整库摘要复用门。
领域 Tool 负责规范化、确定性计算与局部复用。业务问题和失败分支见[仓网开发指南](developers/copilot/warehouse-copilot.md)。

## 已知偏差

- Run 实际跨多轮复用。模拟器发送的 thread/completed 和平台等待的 thread/failed
  缺少当前正式通知合同依据。Fork、发送、归档和 Workspace 占用的目标粒度不统一。
- 部分导航与推送只按组织过滤。单 Profile 运行、宿主认证导入和 Bearer 会话不能证明多用户隔离。
- 历史关联仍有按文本或工具名匹配的路径。事件尺寸、敏感内容、保留期和待审批回放成本需要审查。
- 当前服务启动默认执行 SQLx migration。下一版将显式初始化与日常启动分离，禁止自动修补旧库。
