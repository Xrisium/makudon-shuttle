# 文档索引

README 面向用户介绍产品；根 [AGENTS.md](../AGENTS.md) 保留少量始终适用的规则，开发专题按任务阅读。

| 任务 | 阅读 |
| --- | --- |
| 开始 / 接续 | [状态](status.md)、[产品约定与任务](development-plan.zh-CN.md)、[Agent 专题](agent-guide.md) |
| 分支、提交、发布 | [Git 工作流](git-workflow.md) |
| 全局 Rust、构建与项目命令 | [开发环境](development.md) |
| 修改实现 / 依赖 | [架构边界](architecture.md)、[代码规范](coding-standards.md) |
| ZIP、输出和清理 | [数据安全](data-safety.md)、[存储约定](storage.md)、[离线专题](offline-zip.md) |
| 选择检查范围 / 原生验收 | [测试指南](testing.md)、[验证记录](validation.md)、[验收模板](templates/manual-test.md) |
| 试用与支持范围 | [试用说明](trial.md) |
| 视觉与 egui | [界面设计](design.md) |
| 图标、字标和许可 | [品牌规范](../assets/brand/README.md)、[第三方来源](../THIRD_PARTY_NOTICES.md)、[Windows 图标](../assets/platform/windows/README.md) |
| 连接原理、USB 比较 | [连接方式](connections.md) |
| 手机配合范围 | [Makudon 接入](makudon-integration.md) |
| 已开始的复杂任务 | [任务模板](templates/task.md)、[仓库规范适配](tasks/0001-repository-workflow.md)、[自绘圆角窗口](tasks/0002-rounded-window.md)、[侧栏与主题预览](tasks/0003-sidebar-and-theme.md) |
| 改变长期技术选择 | [ADR 索引](adr/README.md)、[ADR 模板](templates/adr.md) |

## 维护方式

- status.md 记录当前结果、限制和下一步，不是聊天记录或逐条操作日志。任务清单不构成自动开始编码、设备操作或发布的授权。
- 已有产品约定与专题继续承载任务，不为目录整齐把现有内容拆成多份重复路线图；不写开发日程、估算或截止承诺。
- docs/tasks 仅保存已开始的复杂任务，完成后留下结论；小修无需建文件。docs/adr 保留长期决定及取代关系，不回写历史理由。
- 可执行设计须标明提议、接受、实现和验收边界；数字指标注明实测或限制。docs/testing 可保存值得留档的验收报告，目前离线版证据仍在 validation.md。
- 大日志、截图、EXE、真实文稿和本机资料留在忽略目录，不放入 README 或版本库。
- 只有根 AGENTS.md 作为通用入口；新增局部 AGENTS.md 时须在入口说明按任务显式读取，不能假定从根启动会加载任意深层文件。

## 复用来源

Git、按风险选测试、数据保护、最小职责及三个模板参照 Makudon 的 AGENTS.md 与对应 docs 专题，按 Windows / Rust / ZIP 工具适配。没有搬运 Android 私有库实现、手机测试授权、APK 签名、历史分支删除任务或远端 CI 结果；本项目事实以当前代码和验证记录为准。
