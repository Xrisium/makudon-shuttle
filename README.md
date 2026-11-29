<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/makudon-shuttle-lockup-dark.svg">
    <img src="assets/readme/makudon-shuttle-lockup-light.svg" alt="Makudon Shuttle" width="480">
  </picture>
</h1>

Makudon 的 PC 文稿库 ZIP 交换工具。将手机导出的备份带到电脑，或把电脑上的文稿打包后送回 Makudon，继续使用熟悉的 ZIP 导入与恢复方式。

**免费开源、本地优先，无需账户。** Windows 10 x64 单 EXE 免安装运行。设置使用 Windows 用户配置目录，文稿和备份保存在你选择的工作目录中。

当前为 **0.1.0 离线验证版**，支持 ZIP 检查、正文预览、目录打包和安全解压。局域网、USB 与蓝牙连接仍在后续范围。

## 功能

- **普通 ZIP，自由带走**：沿用 Makudon 文稿库格式，保留文稿、目录和原图。
- **电脑整理，手机继续写**：检查 ZIP、打包文稿目录，或解压到选定位置。
- **独立工作目录**：输出自动避免同名覆盖，原 ZIP 与源文稿保持完整。
- **熟悉的界面**：延续 Makudon 的柔和配色、圆角、分组布局和简洁操作。

Shuttle 负责文件交换；导入模式、冲突和覆盖确认由手机 Makudon 处理。收到文件不会自动改变手机文稿库。

## 备份范围

与 Makudon 自带 ZIP 一致：当前文稿、目录和受支持图片，不包含设置、回收站、本地快照或完整文稿身份元数据。ZIP 不加口令；后续局域网传输采用标准 TLS。

## 快速使用

1. 运行 `MakudonShuttle-0.1.0-preview-windows-x64.exe`，选择工作目录。
2. 打开 Makudon 导出的 ZIP，查看文件清单和 Markdown / TXT 正文；需要时解压到新目录。
3. 或选择电脑上的文稿目录，检查清单后生成 ZIP，再自行交给 Makudon 原有导入入口。

支持 UTF-8 `.md` / `.txt`、JPEG / PNG / 静态 WebP 和目录；打包时会列出跳过的其他文件。查看[试用说明与限制](docs/trial.md)。字体、图标与许可均内嵌，无需安装 Rust、Python、WebView 或额外字体。

## 相关资料

- [Makudon](https://github.com/Xrisium/makudon)
- [文档索引与开发资料](docs/README.md)
- [品牌标志与使用规范](assets/brand/README.md)
- [MIT 许可](LICENSE)
- [第三方素材](THIRD_PARTY_NOTICES.md)
