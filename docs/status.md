# 当前状态

更新：2026-12-13。Windows 10 x64 离线 ZIP 验证版 0.1.0 已加入侧栏切页动效和主题预览。

## 侧栏与主题预览

- 商标居中作为左侧导航标题。切页时选中背景纵向滑动，页面依次淡出、淡入。外观设置可直接比较六项主题预览。
- 修复最小化后还原时商标被模糊拉伸的问题。普通、最大化和最小尺寸窗口都已在本机逐帧检查，最小化期间可完成 ZIP 检查并保存记录。
- Windows 10 x64、150% 缩放下检查了普通和最小窗口布局、动画中间帧、快速切页、六项主题选择与重启恢复。待扩大系统关闭动画、混合 DPI 和读屏验收。
- 最新本地试用文件为 `dist/MakudonShuttle-0.1.0-sidebar-preview-windows-x64.exe`，旁附 SHA-256。详见[任务记录](tasks/0003-sidebar-and-theme.md)。

## 自绘圆角窗口

- 标题栏沿用当前主题页面色，右侧为最小化、最大化 / 还原与关闭按钮。普通窗口四角为 18 逻辑单位圆角，最大化时贴合工作区。
- 在 Windows 10 22H2 x64、150% 缩放下，以隔离配置后台截图检查纸白和夜墨主题。四角裁切、标题区及缩放边缘命中、调整尺寸、双击和按钮操作通过。
- 初版圆角窗口预览为 `dist/MakudonShuttle-0.1.0-rounded-preview-windows-x64.exe`。待验证多屏混合 DPI、Windows 11、完整读屏和任务运行中关闭。详见[任务记录](tasks/0002-rounded-window.md)。

## 已交付范围

- 文件 / 操作记录 / 设置侧栏，跟随系统与 Makudon 五套配色。
- Makudon 同源完整 Noto Sans SC 400 / 500，Lucide 与原始品牌路径；字体、图标和许可内嵌。
- 打开 / 拖入 ZIP，检查库存、搜索路径、预览 Markdown / TXT。
- 目录扫描与跳过项确认、生成普通 ZIP、安全解压到新目录。
- 不覆盖、原始字节与目录保留、修改时间往返、CRC / SHA-256、取消和暂存清理。
- LocalAppData 配置，工作目录承载所有输出；最近 ZIP 与操作记录有上限。
- Windows GUI x64 / 静态 CRT，单实例配置锁，未签名预览 EXE。

早期离线版试用文件位于 `dist/MakudonShuttle-0.1.0-preview-windows-x64.exe`，旁附 SHA-256。使用与限制见[试用说明](trial.md)，早期验收见[验证记录](validation.md)。

## 检查结果

- 格式与 Clippy 警告视为错误检查通过，19 项归档 / 配置测试通过。
- 双向调用 Makudon 现有 JVM 归档实现，正文、原图、空目录和相对图片链接通过；未构建 Android。
- 实际 Windows 原生窗口的主题、侧栏、中文、工作目录、ZIP / 预览 / 解压流程已检查；发布版从仅有 EXE 的独立目录启动。
- PE 为 x64 / Windows GUI，静态依赖均为 Windows 系统 DLL，无 VC 运行库、外置字体或资源文件要求。

不把本机结果扩大为干净虚拟机、所有显卡 / DPI、完整读屏、磁盘满、断电或手机实测。资源占用仍需进一步优化和扩大设备试用。

## 协作与文档

根 AGENTS.md 作为统一入口，Git 采用与 Makudon 相同的 main 串行、每轮自动细粒度提交、中文 Conventional Commits 和未经授权不推送规则；本仓库局部行尾 / 快进 / 清理配置已对齐。详见 [Git 工作流](git-workflow.md)。

复用并适配了测试指南、数据安全、代码规范、架构边界和 task / ADR / 验收模板。README 继续面向用户，专题按索引加载，不继承手机操作授权。规范同步的范围和检查见[任务记录](tasks/0001-repository-workflow.md)，提交与未推送数以当轮 Git 状态为准。

## 全局开发环境

Rust 使用标准用户目录 .cargo / .rustup，各项目共享。默认 stable 1.100.1，本项目锁定 1.93.0；rustfmt、Clippy、rust-src、rust-analyzer 与 VS Code 扩展已安装。复用现有 MSVC 14.44 与 Windows SDK，不改变机器 PATH、全局目标或 TLS。详见[开发环境](development.md)。

## 后续任务

- [ ] 更多 DPI、中文 IME、键盘 / 读屏和图形驱动验收。
- [ ] 字体 / 图形初始化与内存优化，在不缩减字库覆盖的前提下测量。
- [ ] 干净 Windows 环境、FAT / 网络盘、磁盘满与强制终止后的恢复验证。
- [ ] LAN 文件收发与标准 TLS，保持 ZIP 低耦合，不扩成手机管理工具。
- [ ] USB 网络体验评估；蓝牙、AOA、其他系统与架构按需研究。

早期设计阅读基线 main / b3024d6babdbaa36c2ec375dc74189270a56386b 作为规划来源保留。本轮交叉验证时读取的 Makudon HEAD 为 e7ebc84d678220d549f09a18510b3e67c8a3db61；仅复用已有 JVM 编译产物。品牌源、预览和来源记录均保留。
