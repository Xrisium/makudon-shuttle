# 架构与扩展边界

采用 Makudon 的最小功能闭环、UI / 规则 / 存储职责分离与按需增长原则；不迁入 Kotlin / Compose、私有文稿索引或整库事务。

## 当前结构

单个 Cargo package，Rust + eframe / egui，当前交付 Windows 10 x64 离线 ZIP 工具。

| 文件 | 职责 |
| --- | --- |
| src/main.rs | 配置入口、原生窗口、系统图标、启动失败提示 |
| src/window.rs | Windows 主窗口圆角区域、标题栏及缩放边缘的系统命中处理 |
| src/ui.rs | 侧栏 / 主题 / 清单 / 预览 / 确认、后台任务与配置写入调度、取消和安全关闭 |
| src/archive.rs | 有界 ZIP / 文本 / 图片规则、目录扫描、摘要、暂存与不覆盖发布 |
| src/state.rs | Known Folder 配置位置、实例锁、配置读写、工作目录校验和有界记录 |
| tests/archive.rs | 归档与配置行为 / 失败路径回归 |
| examples/interop.rs、scripts/MakudonInterop.java | 合成材料及现有 Makudon JVM 归档实现双向验证 |
| build.rs、scripts/dev.ps1 | Windows 资源、项目检查、构建与单 EXE 产物 |
| scripts/prepare-ui-assets.py、scripts/collect-licenses.py | 设计时素材与许可生成，不属于运行时依赖 |

main 装配状态与 UI；UI 调用 archive / state，核心模块不依赖 egui。暂不为这些边界另建 crate、DI 或通用服务接口。

## 并发与发布

耗时归档任务在后台线程串行执行，使用取消 / 进度原子量和结果通道；GUI 消费结果并请求重绘。配置持久化由独立写入队列处理，实例锁保护共享设置。关闭操作先等待工作安全结束。

当前仍有少量目录元数据检查由 UI 回调触发，例如路径类型和工作目录有效性判断；不能声称已经完全消除同步文件 I/O。访问慢盘 / 网络路径时的后续改进应沿用后台结果与过期状态保护，不在此次规范同步中改写实现。

archive 在工作目录中写受控暂存，回读校验后不覆盖发布；state 在配置目录原子替换少量元数据。两种目录不可混用，详细失败边界见[数据安全](data-safety.md)和[存储约定](storage.md)。

## 扩展条件

- ZIP 是两端稳定契约，不共享手机数据库、私有 ID、恢复模式或调试协议。
- 未来 LAN / USB / 蓝牙只在获授权的功能中引入实际需要的收发 / 平台能力，不先建立空 transport 接口群。
- 标准 TLS 用于未来传输，ZIP 不增加口令加密；连接候选和手机配合范围分别见[连接方式](connections.md)、[Makudon 接入](makudon-integration.md)。
- 共享完整字体和设计语言不等于所有平台 / DPI 已验收；macOS 和其他架构保持候选状态，不能从 Rust 可跨平台直接推导已支持。

长期选择改变时记录 [ADR](adr/README.md)，功能事实以[状态](status.md)和[验证记录](validation.md)为准。
