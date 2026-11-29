# Windows 迁移 · 进度交接（compact 用）

更新时间：2026-11-29
分支：`windows-first-milestone`（已推送）
PR：#1 → `windows` https://github.com/Kwkh/Reason_Network_UI/pull/1
已于 2026-11-29 合并到 `windows`（merge commit `e6ade68`）。随后把 `main` 合进
`windows` 并把 `main` 快进到 `5f88adf`：`main`、`windows`、`windows-first-milestone`
指向同一提交；macOS Sources/工程/Tests 采用 `main` 1.3.9 版本，Windows 客户端
与文档保留。随后 `e38c36a` 又把 macOS 区域严格重置到 `7a82124`（Ken 的 main
末次提交）：`Sources`、`Resources`、`Tools`、Xcode 工程和 macOS 测试与该提交完全
一致，删除了 Windows 线额外带进的 `AppLanguage.swift`、`NetworkWorkspaces.swift`、
本地化、许可证和 workspace 测试；Windows 客户端、Windows 测试脚本、文档和
CHANGELOG 的 Windows 段落保留。macOS 工程未在本机构建验证。
配套文档：`WINDOWS-PR.md`（PR 描述副本）、`WINDOWS-NEXT.md`（路线图与坑位）。
这三份 `WINDOWS-*.md` 随分支提交，作为阶段交接记录。

compact 后先读本文件的「一眼状态」「未完成与建议下一步」，需要细节再查
`WINDOWS-NEXT.md` 的对应里程碑；PR 描述可直接复制 `WINDOWS-PR.md`。

提交序列：

- `685a97e` M1 附件收发与预览另存
- `e924665` M2 每会话草稿与桌面通知
- `cae3bc3` M3 工作区管理与会话暂停/恢复
- `19ba346` M4 Codex AF_UNIX 唤醒兜底
- `ab0dfc7` 通知点击所需窗口权限
- `f02331d` M5 NSIS 安装包与内置后台
- `2d08fbd` M6 环境配置向导
- `edcc5bb` M7 工作区删除
- `022052a` M8 自动更新与签名脚手架
- `7528979` 修复 Windows Release 工作流的 secrets 校验与触发守卫
- `1fe7226` 补充自动更新发布说明
- `1cff041` 文档：补充工作区会话范围与删除说明
- `995f374` M9 本机会话接入 Network
- `47dd93e` 真实 Codex 联调准备脚本
- `1edd659` M10 网络管理与会话管理
- `eff3740` M11 自动发现 Codex CLI
- `ba1e5f6` M12 已解散 Network 归档
- `5177e44` 文档：Windows 第二阶段交接记录（M1–M12）
- `e6ade68` 合并 Windows 第二阶段到 `windows`（PR #1）
- `5f88adf` 合并 `main` 到 `windows` 并把 `main` 快进（三支对齐）
- `e38c36a` 修正 macOS 部分为 Ken 的 `7a82124` 版本

## 一眼状态

- 第一阶段（命名管道、Tauri 客户端、SwiftUI 风格界面）已完成，CI 全绿。
- 第二阶段 M1–M12 功能都已实现、本机验证并推送。
- M1–M12 及修复/文档提交的 push/PR CI 全部三 job 通过（`ba1e5f6` 的 push/PR
  两个 run 于 2026-11-29 确认 success）。
- PR #1 已合并到 `windows`（`e6ade68`）；GitHub 已把 PR 标记为 merged。
- 2026-11-29 已做进度对齐：`main` 合进 `windows`（macOS 取 main 版本），再把
  `main` 与 `windows-first-milestone` 快进到 `5f88adf`；随后 `e38c36a` 把 macOS
  区域严格重置为 `7a82124`（Ken 版本），删除 Windows 线的额外 macOS 文件。
- `release/macos`（1.2.10）和 `codex/reason-network-chat-1.2` 仍是独立开发线，
  各有 6 个独有提交，未合并。
- M5–M9 的 push/PR CI 全部三 job 成功（含 `995f374`、`1cff041`）。
- `022052a` 曾有一次 `windows-release.yml` 校验失败（step 级 `if` 用了 `secrets`），
  已在 `7528979` 修复；该旧 run 仍显示红色，不代表当前代码。
- 未完成：正式更新密钥/代码签名证书、真实下载安装升级验证、真实 Codex 唤醒联调、
  干净 Win10/杀软验证、macOS ↔ Windows 双机验收。

## 第二阶段交付内容

### M1 附件（`685a97e`）

- `Windows/src-tauri/src/attachments.rs`：文本校验（UTF-8、单文件 256 KiB、合计
  512 KiB、最多 10 个）、收件箱路径校验（26 位 Crockford Base32、拒绝 `..`、
  `canonicalize` 防符号链接逃逸）。
- 修 `store::parse_files`：来信 `messages.files` 是 `{"dir","files":[...]}` 对象。
- `send_message` 支持 `--file` / `--notify`；新增 `inspect_attachments`、
  `attachment_text`、`save_attachment`。
- 前端：`+` 选附件、chips、预览、另存、对方桌面提醒开关；接入
  `tauri-plugin-dialog`。
- debug 构建改 `#![windows_subsystem = "windows"]`，不再弹黑控制台。

### M2 草稿与通知（`e924665`）

- `Windows/src/lib/drafts.ts`：按 `network:本机会话:对方会话` 保存正文、附件路径、
  `notify`、`replyTo` 到 `localStorage`（300ms 去抖），切换/重启恢复；附件恢复时
  逐个重新校验。
- `Snapshot.incoming`：每个队友会话最近一条来信；前端按本机会话建立基线，只对新
  来信弹通知；正在看该会话且窗口有焦点时跳过。
- `tauri-plugin-notification` + `onAction` 点击聚焦并切回会话；启动设置
  `AppUserModelID`。
- `ab0dfc7` 补了 `core:window:allow-show/unminimize/set-focus`。
- 已知：Windows 只在 toast 显示期间上报点击，未做端到端自动验证；开发构建的通知
  归属显示为宿主进程名，安装包内显示产品名。

### M3 工作区与会话接入（`cae3bc3`）

- `Windows/src-tauri/src/daemon_ipc.rs`：直连
  `\\.\pipe\reason-network-<FNV-1a(home)>`，`GetNamedPipeServerProcessId` 与
  `daemon.lock` 比对，`ERROR_PIPE_BUSY` 重试，10 秒超时。
- 命令：`enable_workspaces`、`set_session_participation`、`create_workspace`、
  `join_workspace`；创建/加入时先对主工作区发 `enable_workspaces`，再在
  `~/.reason/workspaces/<时间戳>` 里跑 `init`/`join`（`LOCAL_PARTICIPATION=1`），
  写 `workspace-id`；失败会结束半成品 daemon 并删目录。
- `list_networks`/`home_for` 优先按 `workspace-id`（团队 id）定位，旧工作区回退目录名；
  同一团队/主工作区去重。
- 概览新增「工作区」「本机会话接入」，支持暂停/恢复。
- 归档已在 M12 补上（只读记录 + 本机列表隐藏）。工作区 `listen` 失败的根因已查明：工作区只接受原生 agent
  （codex/claude-code/gemini/dsh）并需 `workspace-member` 绑定，`cli` 会话必然被拒，
  但错误文案复用了暂停状态（“disconnected … by its user”）；不是网络侧拒绝。
  用模拟 claude-code 会话验证了工作区 join/暂停/恢复均正常。客户端还缺“会话接入
  工作区”的 UI（`join_current_session`/`agent_networks`）。

### M4 Codex AF_UNIX（`19ba346`）

- 新增 `Engine/windows-codex-uds.patch`（第 23 个补丁，追加在
  `windows-codex-resume` 之后）。
- Windows 分支在 `spawn_blocking` 里用 `uds_windows::UnixStream` 连
  `<CODEX_HOME>/app-server-control/app-server-control.sock`，12 秒读写超时，用
  `tungstenite` 同步 WebSocket 客户端发 `initialize` → `initialized` →
  `thread/resume`，校验回复 id/thread id；失败补“消息已排队”。
- 依赖 `uds_windows 1.2.1`、`tungstenite 0.30`，Cargo.lock 在补丁内。
- 补丁自带 mock AF_UNIX WebSocket 服务端测试，已通过。
- 真实 Codex 唤醒未联调；`ensure_resume_server` 仍要求 Codex CLI 在 PATH。

### M5 安装包（`f02331d`）

- `Windows/src-tauri/tauri.release.conf.json`：安装包专用配置，资源映射
  `../../Engine/Bin/reason-network-backend.exe → backend/…`，NSIS
  `installerHooks`、`installMode: currentUser`。`npm run tauri:build` 用 `--config`
  合并；基础 `tauri.conf.json` 保持无资源，保证 CI `cargo check` 不依赖后台产物。
- `backend_binary()`：env → 内置资源 → 仓库 `Engine/Bin` → PATH；debug 构建不用
  内置资源（避免把工具配置指向 `target\debug`）。
- `nsis/hooks.nsh` + `backend/stop-daemons.ps1`：安装/升级/卸载前结束主工作区和各
  工作区 daemon；卸载区用 `un.StopReasonDaemons`。
- `.github/workflows/windows-release.yml`：手动或 `windows-v*` 标签构建后台、冒烟、
  NSIS 并上传 artifact。
- 本机安装验证：NSIS 9.95 MB；静默安装文件齐全；把仓库后台改名后仍能启动，
  daemon 路径为 `安装目录\backend\reason-network-backend.exe`；卸载后 daemon 停止、
  `~/.reason` 数据保留。
- 未做签名/自动更新/干净 Win10/杀软验证。

### M6 环境配置（`2d08fbd`）

- 命令：`backend_info`、`app_integrations`（传后台路径才能识别正在使用的工具）、
  `setup_preview`（`setup --dry-run`）、`setup_configure`（`setup --no-service`）。
- `Windows/src/components/SetupDialog.tsx`：后台路径/版本/来源、已接入工具、
  Network/本机会话/原生会话目录状态、写入预览；「配置本机工具…」后需再点
  「确认写入」才改配置，不安装服务。
- 入口：未加入 Network 空状态的「检查环境」、概览「环境配置」。
- 隔离 profile 验证：识别 Claude Code、预览 `.claude/settings.json`、确认后写入并
  显示结果。未做真实工具 MCP 端到端调用。

### M7 工作区删除（`edcc5bb`）

- `store::workspace_dir_for`：拒绝主工作区、分隔符和 `..`，`canonicalize` 后要求是
  `~/.reason/workspaces` 的直接子目录；单测覆盖根目录、嵌套目录、目录外路径。
- `backend::delete_workspace`：结束该工作区 daemon 后删目录，被占用时重试 10 次；
  错误提示“请关闭正在使用该工作区的程序后重试”。
- 概览「工作区」列出全部 Network，行内两次确认；主工作区无删除按钮；删除当前
  工作区先切回主工作区（避免 3 秒轮询把 daemon 重新拉起），并清理该 Network 的
  localStorage 草稿。工作区列表不再依赖“当前 Network 已加入”。
- 实测（隔离 profile）：删除当前 / 非当前 / 未入网主工作区下的工作区均成功，
  目录消失、该工作区 daemon 结束、主工作区数据保留；修复了首次遇到的
  `os error 32`（daemon 被轮询重启占住 SQLite）。

### M8 自动更新与签名脚手架（`022052a`）

- 插件：`tauri-plugin-updater` 2.14、`tauri-plugin-process` 2.4；capability 加
  `updater:default`、`process:allow-restart`。
- `tauri.conf.json`：`plugins.updater` 端点指向
  `https://github.com/Kwkh/Reason_Network_UI/releases/latest/download/latest.json`；
  公钥是开发密钥的公钥，私钥在 `%USERPROFILE%\.tauri\reason-network-windows.key`
  （无密码，**未提交**，正式发布前必须更换）。
- `tauri.release.conf.json` 开 `createUpdaterArtifacts`；`scripts/build-release.mjs`
  在缺 `TAURI_SIGNING_PRIVATE_KEY(_PATH)` 时自动关掉，只出普通安装包。
- 概览「检查更新」（已入网/未入网都有）：无新版提示“已是最新版本（x.y.z）”；有新版
  弹 `UpdateDialog`，显示版本/说明/下载进度，确认后下载安装并重启；网络错误映射为
  中文提示。
- `scripts/latest-json.mjs` 生成清单；Windows 的更新包是 NSIS 安装器本身
  （`*-setup.exe` + `.exe.sig`），不是 `.nsis.zip`。
- `windows-release.yml`：`contents: write`；有更新私钥时生成 `.sig`/`latest.json`；
  配 `WINDOWS_CERTIFICATE_BASE64`/`WINDOWS_CERTIFICATE_PASSWORD` 时用 signtool 签名；
  标签触发时创建 Release（2026-11-29 起为 prerelease，不再草稿）。
- 本机验证：开发密钥构建出 `.exe.sig`，`latest.json` 内容正确；本地更新端点实测
  “有新版本→对话框”“同版本→已是最新”“服务器不可达→中文错误”；无密钥构建降级成功。
  真实下载安装/覆盖升级未在本机执行。

### M9 本机会话接入 Network（`995f374`）

- `NetworkSummary.teamId`：主工作区写 `read_team` 的 id，独立工作区写 `workspace-id`
  对应的团队 id；概览据此列出“可以接入的其它 Network”。
- 命令 `join_session_network(key, agent, name, cwd, target)`：只接受
  codex / claude-code / gemini / dsh；把 `SessionReg`（tier `pull`）发给**主工作区**
  daemon 的 `join_current_session`，由主 daemon 按 team id 找到工作区再转发；返回
  `networkId / networkName / address / online`。
- 错误映射：未加入、同名歧义、原生身份缺失、Codex 线程不可用、接入中被暂停、
  Network 状态变化，都给中文提示。
- 概览「本机会话接入」每行新增「接入 Network…」：展开目标按钮（排除当前
  Network），确认后接入；成功后提示地址并刷新。会话可以同时出现在多个 Network。
- 实测（隔离 profile，主工作区 MainNet + 工作区 WsNet）：
  `register` 模拟 claude-code 会话 → 概览点「接入 WsNet」→ 工作区 DB 写入
  `workspace-member:claude-code:probe1` 与 session 行 → 切到 WsNet 能看到会话 →
  界面暂停（成员值清空、行变“已暂停”）→ 恢复 → 「接入 MainNet」后主工作区 DB
  写回主团队 id。全程只动临时 profile。

### M10 网络管理与会话管理（`1edd659`）

- 后端新命令：`invite_code`（`invite --code` 解析四词码）、`leave_network`
  （`leave` 带 45 秒超时，退出后校验团队状态）、`dissolve_network`
  （daemon `dissolve_network` + 轮询确认）、`remove_device`
  （daemon `remove_device`）、`set_receive_mode`（daemon `set_receive_mode`）、
  `set_sessions_participation`（批量暂停/恢复，逐项返回失败原因）。
- `Snapshot.isFounder`：从团队 JSON 的 `founder` 与自身 endpoint 比较；只有创建者
  显示解散、移除设备。
- 概览新增「Network 管理」：一次性邀请码（复制 + 提示）、退出 Network…、解散
  Network…、设备行移除…，全部二次确认；危险操作提示写在按钮上方。
- 本机会话行新增「接收…」（即时推送 / 回合接收 / 手动收件）与「全部暂停 /
  全部恢复」；接收偏好从 kv `receive-mode:<key>` 覆盖 `sessions.tier` 展示。
- 实测（隔离实例）：
  - A/B 组网：界面复制邀请码（剪贴板一致）→ 移除 B 设备（B 变为未入网）→
    解散 Network（A 回到未入网）；
  - C/D 组网：界面退出 Network（C 团队清空）；
  - S：两个模拟会话全部暂停（paused_sessions 写入两条）→ 全部恢复（清空）；
  - 持久连接注册 codex 会话（daemon 带 `REASON_NETWORK_CODEX_BIN`）后，界面把
    即时推送切到手动收件再切回，kv 与界面标签同步；claude-code 会话切换时给出
    “不支持”提示（上游仅 Codex 支持接收模式）。
- 测试期间发现并清理了一个环境错误：PowerShell `$home` 是只读变量，脚本赋值失败
  导致后台把 `%USERPROFILE%` 当 home；泄漏文件已删除、进程已停止，真实
  `~/.reason` 未受影响。

### M11 自动发现 Codex CLI（`eff3740`）

- 新增 `Windows/src-tauri/src/codex.rs`：按 `REASON_NETWORK_CODEX_BIN` → PATH →
  `%LOCALAPPDATA%\Microsoft\WindowsApps\codex.exe` → AppX 注册表
  `PackageRootFolder` 的顺序查找 `codex.exe`，结果用 `OnceLock` 缓存。
- 普通用户枚举 `C:\Program Files\WindowsApps` 会得到 `os error 5`（Rust/Python 都是，
  即使 PowerShell/.NET 能列出）；因此 Store 版以 HKCU 的 AppX 注册表为主要来源，
  目录扫描只作兜底。注册表枚举出 `OpenAI.Codex_*_x64__*` 后按版本号取最高，
  再拼 `app\resources\codex.exe` 并校验存在。
- `backend_command()` 在用户设置有效路径时原样继承；未设置或指向不存在文件时注入
  自动发现结果，CLI 和按需拉起的 daemon 都会继承。`BackendInfo.codex_cli` 供
  环境配置向导显示路径或“未发现（唤醒不可用）”。
- 验证：`cargo test --lib` 16 项（新增版本号比较、覆盖优先级、PATH 兜底、别名、
  目录扫描、后台注入）；本机实际发现
  `C:\Program Files\WindowsApps\OpenAI.Codex_26.1120.6357.0_x64__2p2nqsd0c76g0\app\resources\codex.exe`；
  隔离 `USERPROFILE` 启动开发版，用 UI Automation 打开「检查环境」，界面显示
  “Codex CLI”与该路径；`npm run build`、`cargo check` 通过。
- 限制：已经运行的 daemon 不会重新读取环境变量；升级安装包会先结束 daemon，
  开发环境需手动重启后台。真实唤醒仍待 Codex 登录后联调。

### M12 已解散 Network 归档（`ba1e5f6`）

- `store::list_archives()`：扫描主工作区和 `~/.reason/workspaces` 下所有
  `network.db`，把 `kv` 的 `dissolved:<id>` 连同 `$.meta.body.name` 作为归档；
  同一 id 只保留第一份（主工作区优先）。
- `store::archive_messages(home, id, limit)`：先确认该 id 确实在 `dissolved:` 里，
  再合并 `messages`（`held=0`）和 `workspace_sent`，取最近 N 条（默认 200、上限
  500），按时间正序返回；附件复用 `parse_files`，来信保留收件箱目录。
- 命令 `list_archives` / `archive_messages`：`home` 只接受主工作区或工作区目录名，
  复用 `home_for` 的路径校验；`network.db` 始终只读。
- 概览新增「已解散 Network 的记录」（不依赖当前是否入网）：每行显示名称和位置，
  「查看记录」打开只读 `ArchiveDialog`（发送方 → 接收方、时间、正文、附件名）。
- 「移除归档」：写入 WebView `localStorage` 的 `rn.hiddenArchives.v1`，只隐藏本机
  列表项；引擎 DB 里的聊天记录保留。独立工作区仍可用原有的「删除工作区」彻底删除。
- 验证：`cargo test --lib` 18 项（新增归档识别、名称回退、位置、消息合并/排序/
  条数上限、`held=1` 排除、未归档 Network 拒绝）；隔离 profile 用 `init` 建网后
  手工写入 `dissolved:` 和三条消息，UI Automation 实测归档分区、只读记录（含
  `old.txt`/`reply.txt`）和移除后分区消失；`npm run build` 通过。

## 验证记录

- 后台：23 个补丁在干净的 `v0.12.17`（`5872711`）上应用；四组既有 cargo 测试 +
  release 构建通过；产物 24,190,976 字节，`--version` = `reason-network 0.12.17`。
- `Tests/windows-smoke.ps1` 主流程 PASS；`-JoinCheck` 曾经中继双实例入网成功。
- 前端 `npm run build`；Tauri `cargo check` / `cargo build`；`cargo test --lib`
  （第一阶段 7 项，M11 后 16 项）。
- UI Automation 实测过：空状态、概览、建网、附件选择/预览/另存、消息气泡、草稿
  切换与重启恢复、通知实际弹出、工作区创建/加入/切换/删除、会话暂停/恢复、环境配置
  预览与写入。
- 安装包静默安装/卸载验证见 M5。
- M8：`TAURI_SIGNING_PRIVATE_KEY=<key路径> npm run tauri:build` 产出
  `Reason Network_0.1.0_x64-setup.exe`（10.54 MiB）+ `.exe.sig`；
  `node scripts/latest-json.mjs` 生成清单；无密钥构建只出安装包。
- 工作区排查：隔离工作区里 `listen` 失败、普通 `REASON_NETWORK_HOME` 正常；
  daemon `session_participation` 的 paused 为空；模拟 `claude-code:probe1` 经
  `join_current_session` 接入后 hook 成功，暂停被拒、恢复后成功。
- M9：`cargo test --lib` 9 项；隔离 profile 下 UI Automation 实测会话接入工作区、
  切回主工作区、工作区暂停/恢复；两个 DB 的 `workspace-member` 与暂停表均符合预期。
- M10：`cargo test --lib` 9 项；隔离 A/B/C/D/S 实例实测邀请码、移除设备、解散、
  退出、批量暂停/恢复、Codex 接收模式切换（kv 与界面标签一致）。
- M11：`cargo test --lib` 16 项；本机识别出 Store 版 Codex CLI；隔离 profile 下
  UI Automation 打开环境配置，确认“Codex CLI”一行显示自动发现路径；
  `npm run build`、`cargo check` 通过。
- M12：`cargo test --lib` 18 项；隔离 profile 造归档后，UI Automation 验证概览
  归档分区、只读消息与附件名、移除归档后分区消失；`npm run build` 通过。

## 环境（每次新 PowerShell 会话）

```powershell
$vswhere = 'C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe'
$vs = (& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath).Trim()
$vcvars = Join-Path $vs 'VC\Auxiliary\Build\vcvars64.bat'
$lines = cmd /c "`"$vcvars`" >nul 2>&1 && set"
foreach ($line in $lines) { if ($line -match '^([^=]+)=(.*)$') { [Environment]::SetEnvironmentVariable($matches[1], $matches[2], 'Process') } }
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
```

- Rust 1.100.0 MSVC；VS 2022 Build Tools 14.44；Node 26 / npm 11；`Windows\node_modules` 已装。
- 构建后台：`.\Engine\build-windows.ps1`（15–20 分钟）。
- 构建安装包：`cd Windows; npm run tauri:build`（约 3 分钟，release 已缓存时约 1 分钟）。
- 冒烟：`.\Tests\windows-smoke.ps1`；双实例：`-JoinCheck`。
- 注意：调用 `.ps1` 用 pwsh 7；用 Windows PowerShell 5.1 会因 UTF-8 中文注释解析失败。

## 关键协议/环境事实（容易踩）

- `send --from` 要传 `sessions.key`（如 `codex:<uuid>`），不是 `person/name`。
- 正文走 stdin：`send --from <key> [--notify] [--file <path>]... [--reply-to <id>] <to> -`。
- 同机收件地址要加 `@<machine>` 钉住。
- 附件：来信 `files` 是 `{"dir","files":[{"name"}]}`；收件文件在
  `<home>/inbox/<ULID>/<name>`；发件记录只有文件名。
- 工作区：`REASON_NETWORK_HOME=<目录>` + `REASON_NETWORK_LOCAL_PARTICIPATION=1`；
  主工作区不设 `LOCAL_PARTICIPATION`。
- daemon 管道名：`\\.\pipe\reason-network-<FNV-1a(canonical home)>`；请求是一行
  JSON，回复一行 `{"id","ok","result"|"error"}`。
- 客户端普通调用可设 `NO_UPDATE=1`、`NO_TRAY=1`、`NO_SERVICE=1`；**配置类命令
  （setup/app-integrations）不要设 NO_SERVICE**，由 `--no-service` 决定。
- `app-integrations` 需要把后台路径作为参数传入，否则可能返回空数组。
- 更新签名：私钥 `%USERPROFILE%\.tauri\reason-network-windows.key`（无密码）；
  构建时设 `TAURI_SIGNING_PRIVATE_KEY=<路径>`。Windows 更新资产是 NSIS 安装器 +
  `.exe.sig`；`latest.json` 的 `platforms.windows-x86_64.url` 指向 `*-setup.exe`。
- CI Secrets：`TAURI_SIGNING_PRIVATE_KEY`、`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`、
  `WINDOWS_CERTIFICATE_BASE64`、`WINDOWS_CERTIFICATE_PASSWORD`，都没有时只会出
  未签名、无更新包的安装器。`releases/latest` 不包含草稿 Release，检查更新前要正式发布。
- 补丁文件保持 LF；`git apply` 用 `--whitespace=nowarn`。
- debug 构建固定用仓库后台；release/安装包才用内置 `backend/`。

## 代码地图（Windows 侧）

- `Windows/src-tauri/src/backend.rs`：CLI 调用、附件/工作区/会话/设置命令、后台查找、
  会话接入 Network（`join_session_network`）、向子进程注入 `REASON_NETWORK_CODEX_BIN`。
- `Windows/src-tauri/src/codex.rs`：Codex CLI 自动发现（环境变量 / PATH / 应用执行
  别名 / AppX 注册表）。
- `Windows/src-tauri/src/attachments.rs`：附件校验与收件箱读取。
- `Windows/src-tauri/src/daemon_ipc.rs`：命名管道会话控制。
- `Windows/src-tauri/src/store.rs`：只读 `network.db`、快照/目录/消息/暂停会话、
  已解散 Network 归档（`list_archives` / `archive_messages`）。
- `Windows/src-tauri/src/lib.rs`：插件、命令注册、资源后台、窗口尺寸。
- `Windows/src-tauri/tauri.release.conf.json`、`nsis/`：安装包与卸载钩子。
- `Windows/src/App.tsx`：轮询、选择、发送、草稿、通知、工作区、设置对话框。
- `Windows/src/components/`：Sidebar、ChatView、Composer、OverviewDialog、
  ArchiveDialog、JoinDialog、AttachmentPreview、SetupDialog。
- `Windows/src/lib/`：format、drafts、notify、updater、archives（归档隐藏项）。
- `Windows/scripts/`：`build-release.mjs`（发布构建配置）、`latest-json.mjs`（更新清单）。
- `Engine/build-windows.ps1` + `Engine/windows-*.patch`：后台构建与 Windows 适配。
- `.github/workflows/windows.yml`：CI；`windows-release.yml`：安装包。
- `Tests/windows-smoke.ps1`：后台冒烟；`Tests/codex-e2e.ps1`：真实 Codex 联调准备
  （需要 Codex 登录）。

## 未完成与建议下一步

1. M1–M12 的 CI 已全绿；后续文档提交以最新 run 为准，失败先看 job/step 再本地复现。
2. 正式发布前更换更新密钥与代码签名证书（Secrets + `plugins.updater.pubkey`），
   并在真实安装环境验证一次“下载安装 → 重启 → 版本更新”。
3. 真实 Codex 联调：`Tests/codex-e2e.ps1` 已就绪（隔离 CODEX_HOME、复制 auth.json、
   setup 写 MCP、真实线程、catalog 校验、唤醒手工步骤）。本机 Store 版 Codex
   `0.171.0-alpha.13.2` 尚未登录，等用户完成 `codex login` 后运行；M11 已让客户端
   自动找到该 CLI，脚本不再需要手动设置 `REASON_NETWORK_CODEX_BIN`。
4. M10 剩余验收：真实 Codex 的回合接收（需要真实 hook）、退出 Network 无在线队友时
   的中文错误提示。
5. 干净 Win10/11 虚拟机安装、卸载、升级与杀软误报检查。
6. macOS ↔ Windows 双机真实收发验收（附件、回复、通知、工作区）。
7. PR #1 已合并到 `windows`（`e6ade68`），描述副本保留在 `WINDOWS-PR.md`。
8. `main` 已对齐到 `5f88adf`；如需再把 `release/macos`（6 个提交）或
   `codex/reason-network-chat-1.2`（6 个提交）并入同一基线，需要另行决定 macOS
   代码以谁为准（与 `release/macos` 合并预演只冲突 `CHANGELOG.md`）。
