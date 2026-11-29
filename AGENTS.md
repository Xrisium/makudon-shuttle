# Makudon Shuttle — Agent 工作约定

## 开始与范围

1. 阅读 [当前状态](docs/status.md)、[产品约定](docs/development-plan.zh-CN.md)，执行 `git status --short --branch`、`git branch --show-current`、`git worktree list`；首次进度说明报告实际分支。
2. 按 [文档索引](docs/README.md) 读取涉及的专题。默认中文交流，代码标识符使用英文。
3. 遵守用户当前范围。任务清单不是自动推进授权；连接功能、其他平台及 Makudon 仓库修改须属于当前任务范围。
4. 多步骤功能或数据迁移使用 [任务模板](docs/templates/task.md) 在 docs/tasks 中记录短计划；小修直接实施。记录任务与验收条件，不写开发日程、时长估算或截止承诺。

## 实施

- README 是用户产品入口，禁止放 Agent TODO、开发流水账或本机验收日志；相关资料放 docs。
- Rust / egui 单 Cargo package，复用已安装的工具，依赖固定版本。职责与命令见 [架构](docs/architecture.md)、[代码规范](docs/coding-standards.md)、[开发环境](docs/development.md)。
- 先完成当前需求的最小可用功能链路，不预建通用同步框架、空接口群或多模块。ZIP 是两端契约，不深入手机文稿树、远程恢复或设备调试。
- 文稿与备份是用户数据：不静默覆盖、不吞掉失败、不把正文写入诊断；遵循 [数据安全](docs/data-safety.md) 与 [存储约定](docs/storage.md)。
- 界面遵循 [设计规范](docs/design.md) 和同源品牌资源；耗时文件操作放后台，不用默认控件风格替代已确认的 Makudon 设计语言。
- 不自行添加网络、遥测、账户或设备操作；需要时先确认它属于用户已经授权的任务，再说明实现取舍。其他环境约定见 [Agent 专题](docs/agent-guide.md)。

## Git 与完成标准

- 默认单人串行，直接在 main 开发和提交；实际分支不符时按 [Git 工作流](docs/git-workflow.md) 处理。任务大小不构成建分支或并行代理的授权。
- 每次暂存和提交前重新核对分支与工作区。每轮有实际修改时自动创建细粒度提交，只提交本任务负责内容；用户明确要求不提交时除外。
- 严格使用 Git 工作流中的 Conventional Commits、简体中文标题和有序列表 Description；构建、业务代码、测试与文档按职责拆分。未经授权不 push，不改全局 Git 配置。
- 按 [测试指南](docs/testing.md) 选择最小必要检查；文字和文档修改通常只审查差异与链接，不默认全量构建。修复回归优先覆盖实际触发和失败路径，不写镜像实现的测试。
- 更新 docs/status.md 的结果、限制与下一步；长期决定变化记录 ADR。交付报告实际分支、提交号、验证、未覆盖项与未推送状态。

## 审查重点

优先检查数据丢失、输出覆盖、归档路径逃逸、资源限额、取消与关闭竞争、配置 / 工作文件混放、主线程阻塞及错误的设备目标。指出具体触发条件与影响，格式问题交给工具。
