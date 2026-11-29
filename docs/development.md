# Windows Rust 开发环境

## 全局工具与项目依赖

Rust 面向当前 Windows 用户全局安装，各仓库共享编译器和下载缓存。egui、ZIP 等框架由每个项目 Cargo.toml / Cargo.lock 管理，不进行全局安装。[Rustup 安装目录](https://rust-lang.github.io/rustup/installation/index.html)

| 工具 | 位置或策略 |
| --- | --- |
| rustup、Cargo、rustc、rustfmt、Clippy | %USERPROFILE%\.cargo\bin，追加用户 PATH |
| 工具链与标准库源码 | %USERPROFILE%\.rustup，全局默认官方 stable |
| 项目版本 | 本仓库 rust-toolchain.toml 锁定 1.93.0 |
| 下载缓存 | %USERPROFILE%\.cargo\registry，各项目共用 |
| C++ 编译与链接 | 已安装的 Visual Studio 2022 Build Tools / MSVC x64 |
| Windows 资源编译 | 已安装的 Windows 10 SDK |
| 编辑器 | VS Code 官方 rust-lang.rust-analyzer |

2026-11-29 已完成配置：默认 stable 为 Rust / Cargo 1.100.1，rustup 1.29.3，VS Code 扩展 0.3.3130。stable 已安装 rustfmt、Clippy、rust-src 和 rust-analyzer；1.93.0 已保留并补全 rust-src。MSVC 14.44.35207 与 Windows SDK 复用原安装。

独立环境工程已通过 rustfmt、Clippy（警告视为错误）、Windows 资源编译 / 链接、1 项原生 Unicode 文件往返测试及 release EXE 构建启动。验证未加载 VsDevCmd，不依赖临时开发终端。用户 PATH 原有项全部保留，Cargo bin 恰好一项；本轮仓库内重复 Rust / Cargo 副本已清理。

不修改机器级 PATH，不全局强制目标架构、静态 CRT、第三方镜像或代理，不关闭 TLS 验证。本项目 x64 与静态 CRT 只在 .cargo/config.toml 声明；Android 环境保持原样。

## 使用

环境配置后重新开终端；已运行的 VS Code / Codex 可能需要重启以刷新继承的 PATH。

    rustup show
    rustc --version
    cargo --version
    cargo fmt
    cargo clippy
    cargo test

在本仓库自动选择 1.93.0，其他未固定版本的项目使用 stable。更新全局版本用 rustup update stable；不会自动修改项目的 rust-toolchain.toml。VS Code 可自动使用 Rust 扩展与标准库源码。[rust-analyzer 安装说明](https://rust-analyzer.github.io/book/installation.html)

## 本项目命令

    pwsh -File scripts/dev.ps1 -Action Check
    pwsh -File scripts/dev.ps1 -Action Build
    pwsh -File scripts/dev.ps1 -Action Release

脚本定位全局 Cargo，并在本进程加载现有 VsDevCmd 的 x64 环境，不把版本化 MSVC 路径永久加入 PATH。Release 输出单 EXE 与 SHA-256 到忽略目录 dist；运行 EXE 不依赖开发工具。

产品检查使用锁定依赖；Check 包含格式、Clippy（警告视为错误）和全部测试。跨实现验证另运行 `powershell -File scripts/makudon-interop.ps1`，复用已有 Makudon JVM 类与 JDK，不构建或修改 Android。详见[验证记录](validation.md)。

字体生成用 `scripts/prepare-ui-assets.py --makudon <Makudon目录>`，需 Python 与 fontTools 4.67.0，生成完整覆盖的 400 / 500 字重并更新内部字体名和哈希。图标沿用 Android Lucide 路径。版权收集用 `python scripts/collect-licenses.py`；已有缓存时可离线运行。上述资源已入仓，不是普通 Cargo 构建或运行的前置步骤。

Git 局部设置、行尾、忽略与提交规范见 [Git 工作流](git-workflow.md)，重新克隆时按该页设置本仓库；不修改全局配置。日常修改先按 [测试指南](testing.md) 选择针对性检查，不因提供 Check 入口而要求每次文字 / 文档变更全量构建。

## 可选工具

CMake、Ninja、LLVM / Clang、MinGW、Node、Python、cargo-edit、cargo-watch 不属于当前 Rust / egui 基线。具体项目确实需要时再添加，不为准备环境安装全套工具。

字体与品牌生成的 Python 库属于设计依赖，不是运行发布 EXE 的前提，不要求每个 Rust 项目安装。

## 配置恢复

本次更改前的用户 PATH 和目录状态保存在本机忽略文件 .local/global-rust-setup-before.json。安装使用官方源与官方 VS Code 扩展，不覆盖已有编辑器设置。

恢复 PATH 时只移除本次 Cargo bin 条目，不直接用旧快照覆盖以后新增项。卸载前先确认其他项目不再依赖 Rust，再使用官方 rustup self uninstall；不按目录名猜测删除。
