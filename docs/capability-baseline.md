# 能力基线

这里记录已有验证的范围。代码存在、模拟器通过、真实 Runtime、真实 Provider 和浏览器验收
分别计证。变更合同后只沿用仍适用的结果。下表是仓库已有的验证记录，未重新执行的项目不代表当前提交通过。

| 范围 | 已有证据 | 仍需验证 |
|---|---|---|
| Copilot SDK | 单元测试、包校验、临时 Profile 的真实 app-server 发现与确定性调用。meeting child 和仓网 Root 有局部验证 | 生产模型质量、Web 创作与分发 |
| 单 Agent 仓网 | Planner 单元测试、真实 stdio 领域闭环覆盖数据准备、三类分析、对比地图及报告。另有 Server、Adapter、Browser 局部测试和 Provider 脚本自测 | 当前三工具合同下的完整平台、真实 Provider 和干净 Profile Web 路径 |
| 原生协作 | 存在子 Thread 投影与 SDK Role 用例 | 未建立当前产品级多 Agent 验收。不能用旧仓网演示替代 |
| 平台与存储 | 有授权、重启、审批和持久化测试。重构盘点在独立 PostgreSQL 空库直接执行过 72 份 SQL | 新合同下的 SQLx 初始化、真实通知时序、跨主体隔离、故障注入和事件恢复 |
| 发布 | 当前单用户、单 Profile | 多用户并发、生产安全和灾备门禁均未通过完整验收 |

## 如何复核

- [Web 检查](../apps/web/AGENTS.md)覆盖静态检查、单元测试、构建和隔离数据库集成。
  [开发者测试](developers/copilot/testing-and-troubleshooting.md)区分 validate、dev、test 和 check。
- [平台验收](mvp-runbook.md)区分确定性模型剧本和真实 Provider。对照权威历史中的
  Tool、参数、结构化结果、实际地图引用和终态，不能仅按回答文本或截图判定。
- [重构验收矩阵](thread-turn-refactor-plan.md)单独跟踪新合同。每次更新记录适用版本、
  环境、命令、结果与未覆盖项。失败要保留安全诊断，过期结果移出当前基线。
