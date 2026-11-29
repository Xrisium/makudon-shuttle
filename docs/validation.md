# 离线 ZIP 验证记录

## 自动检查

本项目 Rust 1.93.0 / x86_64-pc-windows-msvc，静态 CRT。`cargo fmt --all -- --check`、`cargo clippy --locked --all-targets -- -D warnings` 与 `cargo test --locked` 通过，19 项归档 / 配置测试。

覆盖中文 / emoji、BOM 和换行、原始字节、图片、空目录、无额外包装、修改时间往返、同名输出不覆盖、跳过项、严格 UTF-8 和正文限额、有界预览、CRC 损坏、重复条目、路径穿越、链接、文件目录冲突、Windows 保留名和隐式目录大小写冲突、源文件变化、操作取消和暂存清理、配置锁、原子替换、损坏配置保留和配置 / 工作目录分离。

## 与 Makudon 交叉验证

`scripts/makudon-interop.ps1` 使用本机已有 JDK 17、Kotlin 标准库、CommonMark 及 Makudon 现有 release JVM 类，不构建或修改 Makudon，不连接 Android 或手机。

合成夹具包含中文 / emoji Markdown、相对图片链接、TXT、一张 PNG 和空目录。路径为普通 ZIP 根，无包装层。

- Shuttle `pack` → Makudon 实际 `LibraryArchive.read`，逐项比较原图与规范化正文。
- Makudon 实际 `LibraryArchive.writeMaterials`（包含其自身回读校验）→ Shuttle `inspect` / `extract`，比较清单、正文、原图和空目录。

两方向均通过。当前读取的 Makudon HEAD 为 `e7ebc84d678220d549f09a18510b3e67c8a3db61`。`LibraryArchive.kt` 源文件早于现有 class 的生成时间；本次运行复用已有编译产物，不将其表述为重新构建 Android 或手机导入人工验收。早期设计文档的读取基线仍作为当时来源保留。

## 原生检查

使用 computer-use 技能检查当前 Windows 原生程序：侧栏导航、纸白 / 夜墨主题、同源 Noto Sans SC 400 / 500 与 Lucide、商标、系统标题栏、工作目录选择、打开中文 ZIP、库存与正文预览、解压确认和完成输出。发布版从只有 EXE 的独立目录启动，生成同名 ZIP 时自动使用序号；许可页按文档选择并按行显示。UI Automation 能读取导航、按钮、搜索框及正文。

不将自动化树可读等同于完整读屏验收；未覆盖全部缩放比例、中文 IME、所有主题和窗口尺寸组合。未在干净虚拟机、不同显卡 / 驱动、FAT / 网络盘或磁盘满环境作完整矩阵验证；未进行强杀 / 断电破坏性验证。手机、LAN、USB 与蓝牙不在本版验收范围。

最终发布构建另用包含超长非法路径的合成 ZIP 复查：正确拒绝归档，提示内容有长度和滚动高度限制，文件区与选择按钮仍可用；收起提示恢复正常空白文件页。测试路径已从配置清理，不删除测试输出或用户工作文件。

## 发布证据

本地发布产物、SHA-256、PE 架构 / GUI 子系统与 DLL 依赖的检查结果随构建维护于 `dist`。完整字体、SVG 图标、Windows 图标及依赖许可编入 EXE；运行不依赖 Cargo、Python 或外部资源文件。开发机已安装工具链，因此 DLL 静态检查与本机运行不等同于干净系统矩阵验证。

当前参考机 Windows 10 10.0.19045，EXE 约 21.7 MiB。PE 机器码 8664、GUI 子系统 2；静态 DLL 导入均为 Windows 系统组件（包括 OpenGL、UI Automation 和输入法 API），没有 VCRUNTIME / MSVCP 或外置应用 DLL。独立目录中的 EXE 与 dist 交付文件哈希一致。

完整 400 / 500 字重各覆盖 30,890 码点，与 Makudon 原始 cmap 集合一致，内部名称和 OS/2 字重同步；无样本文字子集。一次发布版试用的工作集约 221–223 MiB，私有提交约 194–209 MiB（含原生图形后端及完整字体初始化）；这不是跨设备保证，也不能称为极低内存。优化仍列为后续任务，避免只以 EXE 大小代表整体轻量程度。
