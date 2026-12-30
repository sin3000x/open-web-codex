# 进阶：交付与 UI

> **适合谁**：需要把报告或地图作为最终结果显示在 Web 的开发者
> **预计时间**：10 分钟
> **前置条件**：Tool 已返回稳定 typed result，且知道最终结果与中间 Resource 的区别
> **完成结果**：manifest 精确声明 producer，Web 只展示已验证交付

## 只有最终结果才声明 delivery

普通 Tool 文本、结构化中间结果、MCP Resource 和 Workspace 临时文件都不会自动成为 Artifact。
只有用户明确需要保留/展示的报告或地图，才在 `[[deliveries]]` 声明精确 `(server, tool)` producer。

当前 kind：

- `workspace_artifact`：最终文件；必须用受限 JSON Schema 或单行 Markdown marker 验证内容；
- `inline_geojson_map_card`：最终交互地图；使用固定媒体类型与平台版本化 map verifier。

仓网的当前四项 producer 见[精确声明浏览器交付](../warehouse-copilot.md#3-精确声明浏览器交付)。

## UI 不推断领域语义

Platform 只消费经过验证的 delivery envelope；不根据模型文字、Tool 显示名、文件扩展名或领域字段
猜类型。Browser 收到有界 DTO，不读取 server absolute path、内部 descriptor 或 Resource 内容。

地图的几何与业务结果由领域 Tool 生成，Maps Tool 只把 exact GeoJSON ref 变成卡片规格；纯样式
修订复用几何，不能暗中改变业务结论。

## 验收

同时检查 Tool Item、structured result、delivery producer、浏览器卡片和刷新后的 Task history。
只看最终回答或一张截图都不足以证明 producer/持久化正确。

成功信号：同一精确 Tool Item 产生通过 verifier 的交付；刷新后仍可解析；失败结果不会出现成功
卡片。若 Web 缺包或缺卡片，见
[Web 中找不到或没有真实调用](../testing-and-troubleshooting.md#web-中找不到或没有真实调用)。

## 消息内展示

- 地图由声明的 Tool 产生。Platform 验证 map.v3 和 provider 持有的 map_card_spec.v1，
  保存授权引用。完成 Tool 调用只登记结果。助手消息中的独立行
  `::codex-inline-vis{artifact="map-…"}` 决定卡片位置。拒绝代码块、缩进示例、未知引用、
  跨范围引用和冲突重用。卡片数据不放进模型正文，Chat 与 Responses 只保留文本顺序。
- 临时 HTML 使用独立一行 `::codex-inline-vis{workspace_file="report.html"}`。
  仅在 Agent Message 完成时，从权威事件解析归属，经 GitRuntime no-follow 读取授权目录内
  的 UTF-8 .html，最多 2 MiB。平台以不可泄露的文件名在对应 Thread 目录独占新建快照，
  浏览器投影改为原生 file 指令。失败时保留原指令并显示不可用。禁止给模型 Profile 写权限。
- 按原生 Item ID 恢复同一投影，验证流式分片、刷新和重连。遵循[文件沙箱要求](../../../security-model.md)。
  如果官方协议提供同等来源与权限的类型化 Item，迁移后移除对应的自定义解析。
