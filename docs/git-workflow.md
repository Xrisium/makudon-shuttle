# 单人 Git 工作流

通用规则同步自 Makudon 的 [Git 工作流](https://github.com/Xrisium/makudon/blob/e7ebc84d678220d549f09a18510b3e67c8a3db61/docs/git-workflow.md)。仓库地址、产物和发布入口按 Shuttle 适配，不迁入手机授权、Android 签名或历史分支清理任务。

## 当前配置

- 远程：origin = https://github.com/Xrisium/makudon-shuttle.git。
- 主分支：main 跟踪 origin/main。本地跟踪引用不代表已实时查询 GitHub。
- 沿用已有 Git 身份与认证，不改全局设置。
- 仓库局部配置：core.autocrlf=false、core.eol=lf、pull.ff=only、fetch.prune=true、push.default=simple。
- .gitattributes 约定文本 LF、Windows 批处理 CRLF、二进制原样。带哈希的上游许可源文件保留原字节，许可原文不自动修剪上游空白。
- .gitignore 排除缓存、EXE、备份 ZIP、私人路径、密钥、日志和测试构建产物；保留应用 Cargo.lock、字体 / 图标及许可来源。需版本化的合成夹具必须明确限定路径并审查，不以强制暂存绕过忽略规则。

重新克隆后可执行下列本仓库配置；.git/config 不随版本库分发：

```powershell
git config --local core.autocrlf false
git config --local core.eol lf
git config --local pull.ff only
git config --local fetch.prune true
git config --local push.default simple
```

## 日常循环

1. 开始和接续会话时执行 `git status --short --branch`、`git branch --show-current`、`git worktree list`，首次进度说明报告实际分支；默认目标为 `main`，不能根据会话标题、上轮记忆或任务名称推断当前分支。保留未提交的手动修改；需要远程更新时 `git fetch origin --prune`，干净且可快进时 `git pull --ff-only`。
2. 单人串行任务默认直接在 `main` 开发和提交，不因功能较大自动建分支。一次只允许一个会修改同一工作区的开发会话；VS Code、终端和 Agent 共用的工作区切换分支会互相影响。
3. 完成一件可说明的改动，执行相关检查，随时用测试入口试用。
4. `git diff` / VS Code Source Control 审查，按文件暂存。避免无检查地 `git add .`。每次暂存 / 提交前重新执行 `git branch --show-current` 与 `git status --short --branch`，确认仍在本任务目标分支；不能只在会话开始时检查一次。
5. 每轮会话完成、且对项目有实际修改后，自动对本次修改的内容创建细粒度的 commit（规范见下），对于不同模块的改动（例如同时改变了业务代码和文档）应该拆分后分开提交。提交后检查工作区，交付报告实际分支、提交号、验证结果及相对上游的未推送提交数。
6. 默认由用户本人 push；用户当轮明确授权 Agent 推送时可执行，无需重复确认。本地提交 / 合并 / 删分支不会自动更新 GitHub。

### 分支不符合目标时

- 实际分支不是 `main`，且本轮没有明确授权在该功能分支开发时，先停止修改文件。工作区干净、`main` 未被其他 worktree 占用，且 `git merge-base --is-ancestor HEAD main` 返回 0 时，可直接 `git switch main` 并重新核对状态。
- 如果有未提交改动、当前分支有 main 未包含的提交、main 被占用或处于 detached HEAD，先报告实际情况并明确归属；不得自动 stash、丢弃、带着改动跨分支或在旧分支继续新任务。合并与清理需要属于当前用户授权范围，本次分支整理不构成今后任意合并的长期授权。
- 不把“GitHub 默认分支为 main”当作本地已切到 main 的证据；日常可在 VS Code 状态栏核对分支。

### 临时分支的例外与收尾

仅用户明确要求隔离试验、暂停未完成工作或并行开发时创建 `codex/<topic>`；从已核对的 main 建立，任务计划写明目标分支、范围、验收和合并方式。新任务超出该分支范围时回到 main，不继续堆叠。

授权隔离任务默认包含本地收尾：验证完成后回到 main，优先 `git merge --ff-only codex/<topic>`；发生分叉先审查差异，不能为得到直线历史而自动改写提交。确认 `git merge-base --is-ancestor codex/<topic> main` 成功后，使用 `git branch -d codex/<topic>` 安全删除。暂时不能合并时报告原因和剩余分支，不能宣称已收尾。远端分支删除和 push 仍需用户授权。

### 直接在 main 开发的边界

单人串行开发可以只使用 main；分支用于隔离，并非保存历史的前提。保持小步、可说明的提交，完成相关检查后再提交；撤销已共享修改优先用新的 `git revert` 提交，发布版本继续用标签定位。定期由用户推送，避免唯一副本只在电脑上。

此模式下 main 表示最新开发状态，不保证每个中间提交都是正式发布版本。需要长期保留不完整试验、同时维护旧版本或并行会话时，再明确启用临时分支。可在 GitHub 保护 main，禁止删除和强制推送并约束管理员绕过；保持允许直接推送，不强制 PR / 他人批准，否则与该模式冲突。GitHub 保护只能约束远端更新，无法阻止本地提交到错误分支；文档核对是行为约定，不是强制技术拦截。参见 [GitHub 分支保护](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)。

只提交本任务负责内容；用户明确要求不提交时例外。没有 fetch 时，交付中的未推送数以本地上游引用为准，不能声称 GitHub 状态已核实。当前未配置或核实 Shuttle 的远端分支保护；同步规则不代表已在 GitHub 设置保护。

## Commit Message 规范（Agent 必须遵守）

本仓库使用 Conventional Commits。所有 commit message 必须符合：

`<type>(<scope>): <subject>`

### 强制规则

1. type 只能从以下列表选择：
   - feat: 新增用户可感知的功能
   - fix: 修复缺陷
   - docs: 仅文档/翻译/注释变更
   - style: 仅代码格式，不改变逻辑
   - refactor: 重构，不修 bug 不加功能
   - perf: 性能优化
   - test: 测试相关
   - build: 构建系统、打包器、编译器、Dockerfile
   - ci: CI/CD 配置或脚本
   - chore: 依赖升级、工具配置等杂项
   - revert: 回滚提交

2. scope 可选，仅在需要时添加，使用小写英文或短横线，如 archive、ui、windows、deps、git。
3. subject 使用祈使句、现在时、必须使用简体中文，不超过 72 字符，不加句号。
4. 一次提交只做一件事。构建配置与业务代码必须分开提交。
5. 破坏性变更必须在标题中以 `!` 标记（有 scope 时置于右括号之后），并在 body/footer 写 `BREAKING CHANGE:`。
6. 禁止使用未列出的 type，如 update、change、misc。
7. 禁止空泛描述，如“更新配置”“修改代码”。
8. 除了上述 `<type>(<scope>): <subject>` 的 commit message 规范外，还应附带较为详细的 Description。使用简体中文，用有序列表描述此次 commit 涉及的改动。

### 类型选择决策

- 改构建系统本身 → build
- 改 CI/CD 流水线 → ci
- 只升级依赖/锁文件 → chore(deps)
- 只改翻译/文档 → docs(i18n) 或 docs
- 修复错误翻译导致显示错误 → fix(i18n)
- 不确定且不影响业务 → chore，但必须在 body 说明原因

### 正例

- `build(windows): 配置静态运行库与应用图标`
- `ci(github-actions): 增加 Windows 检查任务`
- `docs(git): 对齐单人串行提交约定`
- `fix(archive): 拒绝隐式目录大小写冲突`
- `chore(deps): 固定 ZIP 依赖版本`

### 反例

update config
fix: 改了点东西
build: 更新配置
feat: 修改翻译文件

有 scope 的破坏性标题写作 `feat(archive)!: 调整归档契约`。首次建立构建与依赖清单属于 build，单纯升级依赖 / 锁文件属于 chore(deps)。许可证原文及来源可与对应素材生成链路一起提交。

## 保护与恢复

- 不自动 amend 已推送提交、force push、reset --hard、clean -fd 或覆盖用户工作；共享 / 已推送历史用新提交修复。
- 不添加自动安装依赖、提交后启动应用、模拟器或产生网络副作用的 Git hooks。
- 不提交密钥、代理凭据、本机测试日志、私人备份和文稿。
- 用户明确要求整理既有改动不构成今后代为提交他人修改的授权。

## Windows 单文件发布

在最终候选上按[测试指南](testing.md)完成 Check、Release 与必要的原生检查，记录 EXE 的 SHA-256、目标系统、源代码 HEAD / 未提交状态和未覆盖项。命令见[开发环境](development.md)，当前范围见[试用说明](trial.md)。产物留在 dist，不提交 Git；本地提交不会自动把 EXE 上传 GitHub。

用户授权发布时，再对已检查的源提交打标签，由用户或获授权的 Agent 推送分支和该标签，创建 GitHub Release 并上传 EXE / SHA-256。验证版标记 pre-release；公开发布与签名须按当次范围处理，不沿用 Android 密钥，不擅自购买证书。一次 push 授权不自动包含发布 Release。

当前未配置 Shuttle GitHub Actions。本地 Check 成功不代表远端 CI 成功，也不因同步规则自动新增 CI。
