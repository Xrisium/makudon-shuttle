# Agent 专题与开发约定

根 [AGENTS.md](../AGENTS.md) 是始终适用的入口，本页只补充项目范围与按需阅读；Git 规则以 [git-workflow.md](git-workflow.md) 为准。

## 产品与权限边界

Windows 10 x64 离线 ZIP 验证版已实现，采用确认的侧栏方案。连接能力、macOS 等平台仍是候选任务；以 [status.md](status.md) 和用户当前要求为准，不自动推进路线图。

ZIP 是两端契约。Shuttle 负责检查、生成、接收 / 发送文件，手机导入模式和冲突确认留在 Makudon 原有入口；不扩成设备调试、手机私有文稿树管理或远程恢复工具。

阅读其他仓库前先读其 AGENTS.md 和文档索引。对 Makudon 的只读参考不等于修改、构建或操作手机的授权，也不继承其测试数据重置权限。确实需要手机开发 / 设备操作时，重新按该仓库当前开发与设备策略识别目标，不把历史手机序列号或旧环境当固定配置。

## 开发环境

Rust 使用当前用户全局 rustup / Cargo；框架依赖由项目管理。本仓库锁定 1.93.0，复用 MSVC 与 Windows SDK。先核对现有工具，不为例行开发安装重复工具链、修改全局 Git / Rust 策略或关闭 TLS。命令和现状见 [development.md](development.md)。

单 EXE 是发布形式，用户无需安装开发工具；配置在 LocalAppData，工作文件在用户选择的位置。运行 / 清理规则见 [storage.md](storage.md)、[data-safety.md](data-safety.md)。

## 按需维护文档

- README 是产品窗口，不放 TODO、开发日志或本机验收记录。
- 多步骤功能 / 数据迁移用 [task 模板](templates/task.md) 在 docs/tasks 建短计划；小修不新建计划。只维护用户范围、验收、必要步骤及结论，不加入开发日程或时长承诺。
- 状态维护在 status.md，任务清单维护在已有专题，长期选择变化记录 [ADR](adr/README.md)；不要把同一约定复制成多个互相冲突的版本。
- 核心文档和产品规则区分已实现、候选、未验证；规范不等于验收证据。已有 HTML 例图不能代表 egui、性能、DPI 或硬件验证。
- 验证按 [testing.md](testing.md) 选择最小必要范围，重要证据用 [manual-test 模板](templates/manual-test.md)。文档修改通常只查差异与链接，不触发产品构建。

## Git 交接

默认 main 串行，开始 / 接续以及每次暂存 / 提交前核对实际分支。每轮有实际修改时自动分组提交本任务内容，除非用户明确要求不提交；未经授权不 push。格式、Description、分支不符与收尾方式统一见 [Git 工作流](git-workflow.md)。

交付简述结果、验证与限制，并报告分支、提交和未推送状态。保留用户已有未提交改动；一次整理历史改动的授权不扩大为未来任意提交他人工作。
