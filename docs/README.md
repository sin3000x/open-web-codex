# 项目文档

当前交付面是单用户、单 Profile 的自托管 Codex 浏览器工作台。
**下一项工作是[删除 Task 和 Run](thread-turn-refactor-plan.md)，尚未切换。**

| 想了解什么 | 阅读入口 |
|---|---|
| 用户能完成什么、产品边界 | [产品设计](product-design.md) |
| 代码分工、执行路径和设计理由 | [系统架构](architecture.md) |
| 授权、隔离和发布条件 | [安全模型](security-model.md) |
| 已验证范围和缺口 | [能力基线](capability-baseline.md) |
| 下一步做什么 | [开发计划](development-plan.md) |
| 启动、配置、数据库重建和排错 | [运行手册](mvp-runbook.md) |
| 修改仓库 | [根目录规则](../AGENTS.md) · [Web](../apps/web/AGENTS.md) · [Codex](../codex/AGENTS.md) |

## 使用和扩展

- [仓网教程](tutorials/README.md) · [印尼示例](tutorials/indonesia-network-quickstart.md) · [审批与恢复](tutorials/approvals-and-recovery.md)
- [Copilot 开发者中心](developers/copilot/README.md) · [第一个 Copilot](developers/copilot/first-copilot.md) · [仓网业务合同](developers/copilot/warehouse-copilot.md)
- [Skill 与 Role](developers/copilot/advanced/skills-and-roles.md) · [凭据与审批](developers/copilot/advanced/secrets-and-approvals.md) · [交付与 UI](developers/copilot/advanced/deliveries-and-ui.md)

## 专项规格

- [上游同步](codex-upstream-sync.md) · [本地 Codex 补丁](custom-codex-patch-map.md)
- [Chat / Responses 转译](chat-responses-translation-spec.md) · [app-server 事件投影](app-server-event-adaptation.md)

长期规则写在对应主题下。实施方案留在计划中，完成后同步当前文档和验证结果，历史由 Git 保存。
