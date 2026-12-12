# 第三方素材

| 素材 | 来源与版权 | 用途与许可 |
| --- | --- | --- |
| Fredoka | [Google Fonts](https://fonts.google.com/specimen/Fredoka)；Copyright 2016 The Fredoka Project Authors | Semibold 600、宽度 100，仅设计时生成 Makudon Shuttle 路径商标；[SIL OFL 1.1 完整原文](docs/licenses/fredoka-OFL.txt) |
| Noto Sans SC | Makudon 同源完整字库；Copyright The Noto Project Authors | 完整静态 400 / 500 字重，zlib 压缩后嵌入 EXE；[OFL 原文](docs/licenses/notosanssc-OFL.txt)、[生成记录](assets/fonts/provenance.json) |
| Lucide | Lucide Contributors；Makudon 同源路径及 [Lucide 0.468.0 窗口图标](https://github.com/lucide-icons/lucide/tree/0.468.0/icons)（`minus`、`square`、`copy`） | 线性界面图标；[许可原文](docs/licenses/lucide-LICENSE.txt)、[Makudon 路径生成记录](assets/ui/provenance.json) |
| Rust 依赖及回退字体 | 各组件作者 | 按 Cargo.lock 收集的[作者、许可与完整原文](docs/licenses/rust-dependencies.txt)，包括 egui、ZIP、图形后端和默认回退字体。完整文本嵌入 EXE 的许可页 |

Fredoka 字体原文件未提交，也不嵌入应用。仓库保留字标 SVG、组合及展示派生图像；设计来源、固定提交、SHA-256 和生成参数见 [品牌记录](assets/brand/provenance.json)。此处保留 Fredoka 许可用于来源追溯，路径商标与字体软件分别管理。界面使用的 Noto Sans SC 则按 OFL 许可嵌入，未按样本文字删减覆盖范围。

Shuttle 主图标由用户提供，原始资源见 [source/makudon-shuttle-icon.svg](assets/brand/source/makudon-shuttle-icon.svg)。

依赖原文由 `scripts/collect-licenses.py` 收集。发布包缺少原文时优先取固定 VCS 提交的上游文件，保留 URL 和 SHA-256 于 `docs/licenses/upstream`。enum-map、enum-map-derive、zune-core 0.4 和 zune-jpeg 0.4 的上游不可达，明确选用其 Cargo 元数据声明的 Apache-2.0 选项并附标准全文；不把标准模板伪称为这些项目的上游版权文件。完整依赖表包含构建期组件，不表示全部组件都进入运行时。
