# Windows 第二阶段路线图（compact 交接）

更新时间：2026-11-29
基线分支：`windows-first-milestone`（与 `windows`、`main` 同步；macOS 修正提交 `e38c36a`，M1–M12 已推送）
PR：#1 https://github.com/Kwkh/Reason_Network_UI/pull/1（base `windows`）
已于 2026-11-29 合并到 `windows`（merge commit `e6ade68`）；随后 `main` 合入
`windows` 并快进到 `5f88adf`，再用 `e38c36a` 把 macOS 区域严格重置到 `7a82124`
（Ken 版本），删除 Windows 线额外带进的 macOS 文件。
配套文档：

- `WINDOWS-PROGRESS.md`：第一阶段完成情况、本机验证命令、当前环境。
- `WINDOWS-PR.md`：PR 描述副本（PR #1 已合并）。
- 本文件：下一阶段功能拆解。

> 本文件与 `WINDOWS-PROGRESS.md`、`WINDOWS-PR.md` 已随分支提交，作为阶段交接记录。

## 0. 当前基线

- 后台：`Engine/build-windows.ps1` 从上游 `v0.12.17`（`5872711`）构建，23 个补丁，
  产出 `Engine/Bin/reason-network-backend.exe`。
- 客户端：Tauri v2 + React 19 + TypeScript + Vite，界面按 `Sources/ContentView.swift`
  的 SwiftUI 设计实现。
- 本地验证已通过：
  - 四组 `cargo test` + release 构建；
  - `Tests/windows-smoke.ps1` 主流程与 `-JoinCheck`；
  - `npm run build`、`cargo check`、`cargo build`；
  - UI Automation + `PrintWindow` 实测空状态、概览、建网对话框、消息气泡、复制邀请。
- CI：M1–M11 及修复/文档提交的 push/PR 均三 job 通过（`eff3740` 的 push/PR 两个
  run 于 2026-11-29 确认 success）；M12（`ba1e5f6`）的 push/PR 两个 run 也已确认
  success；PR #1 已合并到 `windows`（`e6ade68`）。
- 未提交的本地文件：`WINDOWS-PROGRESS.md`、`WINDOWS-PR.md`、本文件。
- M1–M6 全部落地，M7 工作区删除、M8 自动更新/签名脚手架、M9 会话接入 Network、
  M10 网络管理与会话管理、M11 Codex CLI 自动发现、M12 已解散 Network 归档补充
  完成；剩余主要是正式凭据、真实 Codex 联调和 Win10/杀软验收。

环境（每次新 PowerShell 会话）：

```powershell
$vswhere = 'C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe'
$vs = (& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath).Trim()
$vcvars = Join-Path $vs 'VC\Auxiliary\Build\vcvars64.bat'
$lines = cmd /c "`"$vcvars`" >nul 2>&1 && set"
foreach ($line in $lines) { if ($line -match '^([^=]+)=(.*)$') { [Environment]::SetEnvironmentVariable($matches[1], $matches[2], 'Process') } }
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
```

```powershell
.\Engine\build-windows.ps1
.\Tests\windows-smoke.ps1
.\Tests\windows-smoke.ps1 -JoinCheck
cd Windows; npm run build
cd src-tauri; cargo check
npm run tauri:dev
```

## 1. 代码地图

| 路径 | 职责 |
| --- | --- |
| `Engine/build-windows.ps1` | 固定上游、补丁顺序、四组测试、release 构建 |
| `Engine/windows-workspaces.patch` | 跨平台 `ipc::connect_in(home)`、Windows 命名管道、`daemon.lock` PID 校验、放开 workspace dispatch |
| `Engine/windows-codex-resume.patch` | Windows 上 `resume_queued` 临时降级 |
| `Tests/windows-smoke.ps1` | 隔离目录冒烟；`-JoinCheck` 双实例入网 |
| `Windows/src-tauri/src/backend.rs` | 后台二进制查找、CLI 调用、Tauri commands |
| `Windows/src-tauri/src/store.rs` | 只读 `network.db`、快照/目录/消息解析 |
| `Windows/src-tauri/src/lib.rs` | Tauri 初始化、命令注册、窗口逻辑尺寸 |
| `Windows/src-tauri/windows-app-manifest.xml` | Per-Monitor V2 DPI 清单 |
| `Windows/src/App.tsx` | 轮询、选择状态、发送、对话框 |
| `Windows/src/components/Sidebar.tsx` | 本机会话菜单、搜索、person → agent 分组、历史会话 |
| `Windows/src/components/ChatView.tsx` | 标题/状态、气泡、回复、附件名 |
| `Windows/src/components/Composer.tsx` | 悬浮输入区、回复 chip、发送 |
| `Windows/src/components/OverviewDialog.tsx` | Network 切换、复制邀请、统计、设备 |
| `Windows/src/styles.css` | macOS 风格的 label/material/separator 变量与布局 |

协议关键点：

- 发送：`send --from <session-key> [--notify] [--file <path>]... <to> -`，正文走 stdin。
- 同机收件地址要加 `@<machine>` 钉住。
- 工作区调用：`REASON_NETWORK_HOME=<workspace 目录>` +
  `REASON_NETWORK_LOCAL_PARTICIPATION=1`；主工作区不设 `LOCAL_PARTICIPATION`。
- 跨工作区发送在 macOS 里用 `<network-id>::<address>`；单工作区 daemon 内可省略，
  但第二阶段要实测确认。
- macOS 的会话控制操作走 daemon 命名管道，不是 CLI：
  `session_participation`、`set_session_participation`、`enable_workspaces`、
  `create_team`、`join`。

## 2. M1 附件收发 ✅（2026-11-27 完成）

已实现：`parse_files` 支持来信 `{dir,files}` 对象；`attachments.rs` 做文本/大小/
数量校验与收件箱路径校验；`send_message` 支持 `--file` 与 `--notify`；新增
`inspect_attachments`、`attachment_text`、`save_attachment` 命令；前端「＋」选择、
chips、消息附件预览与另存。`cargo test --lib` 6 项通过；两个隔离实例经中继互发
`outgoing.txt`，B 的 `messages.files` 与 `inbox/<ULID>/outgoing.txt` 均已核对；
UI Automation 验证了附件显示、预览、另存和文件选择。

### 现状（实现前）

- 后端 `messages`/`workspace_sent` 已读 `files`，UI 只显示文件名。
- Composer 的 `+` 按钮禁用，标题为“附件将在后续版本支持”。
- 后台 CLI 已支持 `--file`；macOS 客户端 `ReasonService.send` 已使用。

### 协议与限制（来自 `Sources/Models.swift`、`ReasonService.swift`）

- 每条最多 10 个附件。
- 每个附件必须是 UTF-8 文本，≤ 256 KiB；合计 ≤ 512 KiB。
- 只有附件没有正文时，正文用 `附件`。
- 收件存储：`<network-root>/inbox/<26 位 ULID>/<name>`。
- 来信 `messages.files` 形如 `{"dir":"<ULID>","files":[{"name":"a.txt"}]}`。
- 发件 `workspace_sent.files` 是 JSON 字符串数组 `["a.txt"]`。
- `MessageAttachment.readText` 会校验：目录必须是 26 位 Crockford Base32、
  文件名非空且不含 `/`、解析后仍在 inbox 内、必须是普通文件。

### 实现步骤

1. **修 `store.rs::parse_files`**：当前只处理数组，来信对象会解析为空。改成：
   ```rust
   let items = value.get("files").and_then(Value::as_array)
       .or_else(|| value.as_array());
   ```
   同时给 `Attachment` 增加 `directory: Option<String>`（来信顶层 `dir`），
   供后续读取。
2. **发送参数**：`send_message` 增加 `files: Vec<String>` 与 `notify: bool`；
   `backend.rs` 拼接 `--file` 和 `--notify`；在 Rust 侧校验数量、大小、UTF-8。
3. **文件选择**：接入 `tauri-plugin-dialog`，新增 `pick_attachments` 命令；
   前端 `+` 按钮打开选择器，chips 显示，可移除。
4. **读取/保存来信附件**：新增 `read_attachment(directory, name)` 命令，
   校验 ULID/路径穿越后读取文本；前端点击附件弹预览或另存。
   另存可用 `tauri-plugin-dialog` 的保存对话框。
5. **权限**：`capabilities/default.json` 增加 dialog 权限；
   `Cargo.toml`/`package.json` 加插件；`lib.rs` 注册插件。
6. **UI**：Composer 上方显示附件 chips；ChatView 的附件名可点击；
   概览或 Composer 增加“在对方电脑上弹窗提醒”开关（`--notify`）。

### 验收

- 两个隔离实例互发一个 `.txt`，接收端 UI 显示并可预览/另存。
- 拒绝二进制、超 256 KiB、合计超 512 KiB、超过 10 个。
- 只有附件时正文显示“附件”。
- 原 macOS 端能收到 Windows 发送的附件（手工联调）。

### 风险

- Tauri dialog 插件版本需与 Tauri 2.12 对齐。
- 不要复制来信附件到临时目录后忘记清理；优先直接读 inbox。
- 路径校验必须用 canonicalize，防 symlink 逃逸。

## 3. M2 每会话草稿 + 系统通知 ✅（2026-11-27 完成）

已实现：`lib/drafts.ts` 按 `network:local:peer` 保存正文、附件路径、`notify` 和
`replyTo` 到 `localStorage`（300ms 去抖，切换会话时同步落盘）；恢复附件时逐个
重新校验，失效文件自动移除。后端 `Snapshot` 新增 `incoming`（每个队友会话最近
一条来信），前端据此在切换本机会话时建立基线，之后只有更新的来信才弹通知；正在
查看该会话且有焦点时跳过。接入 `tauri-plugin-notification`，注册 `onAction` 聚焦
窗口并切回会话；启动时设置 `AppUserModelID`。
验证：草稿在 bob/carol 间切换与重启后均恢复（含附件 chip）；注入新来信后实际弹出
`carol · agent / 通知测试-TOAST`。Windows 只在 toast 显示期间上报点击，通知点击
未做端到端自动化验证；开发构建的通知归属显示为宿主进程名，安装包内显示产品名。

### 现状（实现前）

- `App.tsx` 只有一个全局 `draft`；切换会话不会保存/恢复。
- 没有桌面通知；轮询每 3 秒拉快照。

### 草稿

- 键：`${network}:${local}:${peer}`（network 用当前选择 id）。
- 值：`{ text, files, notify, replyTo }`，与 macOS `NetworkModel.Draft` 对齐。
- 持久化：优先 `localStorage`（每个 WebView 独立）；键前缀
  `rn.draft.`；写入去抖 300ms；切换/刷新时恢复；发送成功后删除。
- 若后续要多设备同步，再换 Tauri store/后端；第一阶段不做。

### 通知

- 用 `tauri-plugin-notification`，首次启动请求权限；Windows 需要 AppUserModelID，
  Tauri 会处理，但要在安装包里验证。
- 轮询时比较每个会话最后一条来信 id；首次加载只记录基线，不弹历史。
- 只有 `direction === "in"` 且不是当前窗口聚焦的会话才通知；当前会话可只更新
  badge/标题。
- 点击通知：聚焦窗口并切到对应 `local/peer`。
- 注意：`--notify` 是发给**对方**的提醒开关，不等同于本机收到消息的通知。

### 验收

- A/B 两个会话各写一半草稿，来回切换不丢；重启客户端后仍在。
- 注入一条来信（见第 5 节临时库写法），3 秒内出现 Windows 通知；
  点击能切到该会话；初次启动不补弹历史。

## 4. M3 工作区新建/管理 + 暂停/恢复 ✅（2026-11-27 完成；删除见本节 M7 补充）

实际实现与最初建议不同：**没有新增引擎 `daemon-op` 补丁**。Tauri 直接连
`\\.\pipe\reason-network-<FNV-1a(home)>` 发送一行 JSON，复用上游
`serve` 的请求格式；打开后校验 `GetNamedPipeServerProcessId` 与 `daemon.lock`
一致。已完成：

- `daemon_ipc.rs`：`session_participation`、`set_session_participation`、
  `enable_workspaces`；10 秒超时、`ERROR_PIPE_BUSY` 重试。
- `create_workspace` / `join_workspace`：主工作区先 `enable_workspaces`，再在新的
  `~/.reason/workspaces/<时间戳>` 里跑 `init`/`join`（`LOCAL_PARTICIPATION=1`），
  写 `workspace-id`；失败时结束半成品 daemon 并删目录。
- `list_networks` / `home_for` 优先用 `workspace-id`，旧工作区退回目录名。
- 概览新增「工作区」「本机会话接入」；暂停/恢复回读 daemon 状态确认。
- 验证：UI 新建 `WsNet`、加入 `OtherNet` 均成功并在三个 Network 间切换；
  `testpause` 暂停后从侧栏消失、DB `paused_sessions` 写入，恢复后返回；
  同名加入返回中文提示且不留下目录。
- 归档已在 M12 补上（只读记录 + 本机列表隐藏）。工作区里的 `listen`/终端会话无法注册：工作区只接受原生 agent
  （codex / claude-code / gemini / dsh）且要求 `workspace-member` 绑定；拒绝时复用了
  暂停文案（“disconnected … by its user”），实际不是网络侧拒绝。详见下方补充。
  删除已在 M7 补充实现。

### M3 补充：工作区会话排查（2026-11-28）

- 复现：在 `~/.reason/workspaces/<目录>`（`REASON_NETWORK_HOME` +
  `LOCAL_PARTICIPATION=1`）里执行 `listen --as x` 立即失败；同样的二进制用普通
  `REASON_NETWORK_HOME` 目录则正常。daemon 的 `session_participation` 返回
  `paused: []`，所以不是暂停状态。
- 源码结论（上游 `sessions.rs::register_source`）：`paths::managed_workspace()`
  为真时走 manual 分支，要求 `workspace_agent(agent)`（codex/claude-code/gemini/dsh）
  且 `workspace-member:<key>` 等于当前 team id；否则
  `bail!(SESSION_PAUSED)`。`listen` 的 agent 是 `cli`，必然命中。
- 模拟原生会话验证：向工作区 daemon 发
  `join_current_session`（claude-code / probe1）→ 返回地址 `tester/probe1`；
  随后 `hook` 成功；`set_session_participation` 暂停后 hook 被拒、恢复后再次成功。
  说明**工作区的原生会话暂停/恢复在后端可用**。
- 真正的缺口在客户端：Windows 目前没有把本机会话接入/移出指定工作区的 UI
  （daemon 的 `join_current_session` / `agent_networks` 未接），所以真实
  Codex/Claude 会话只能留在主工作区，跨工作区收发无法在界面上完成。

### 现状（实现前）

- 概览可切换 `~/.reason/workspaces/<id>` 下已有工作区。
- “新建/加入”固定写主工作区。
- 暂停只体现在 `read_locals` 过滤 `paused_sessions`，UI 不能操作。

### 工作区协议（来自 `Sources/NetworkWorkspaces.swift`、`Tests/workspace-checks.py`）

- 目录：`~/.reason/workspaces/<uuid>`；加入成功后写 `workspace-id`（ULID）。
- 主 daemon 先执行 `enable_workspaces`，否则工作区注册/分发不完整。
- 工作区 daemon 环境：`REASON_NETWORK_HOME=<dir>`、
  `REASON_NETWORK_LOCAL_PARTICIPATION=1`。
- 创建/加入：在目标 home 里跑 `init` / `join --no-setup --json`；
  完成后 daemon 会重启，`daemon.lock` PID 变化。
- 跨工作区发送：`<network-id>::<person/session>`。
- 归档：不是移动目录。引擎把解散记录写进 `kv` 的 `dissolved:<团队 id>`；macOS 从
  自己的 `local-ui/messages.sqlite3` 缓存显示，Windows 直接只读 `network.db`。

### 实现建议

1. **不要在前端复刻命名管道哈希**。在引擎侧加一个隐藏 CLI（新补丁
   `windows-daemon-ops.patch`），复用 `ipc::connect()`：
   - `daemon-op session_participation --json`
   - `daemon-op set-session-participation --key <key> --paused <bool>`
   - `daemon-op enable-workspaces`
   这样 Tauri 仍然只调 CLI，和现有架构一致。
2. 新增 Tauri commands：
   - `enable_workspaces(network)`（主工作区）
   - `create_workspace(name, person)`
   - `join_workspace(invite, person)`
   - `archive_workspace(id)` / `delete_workspace(id)`
   - `pause_session(network, local, paused)`
3. `store.rs::list_networks` 优先读 `workspace-id`，没有再用目录名；
   名称重复时 UI 显示 id 前缀（参考 macOS 概览菜单）。
4. UI：
   - 概览的“新建/加入”增加“主工作区 / 新工作区”选择；
   - 工作区行支持归档/删除（二次确认）；
   - 本机会话菜单增加“暂停/恢复接入”。
5. 拉起工作区 daemon：设置环境后跑 `team --json`，轮询
   `daemon.lock` PID，确认重启完成。

### 验收

- 主工作区 + 两个新工作区共存；概览可切换；重启客户端后仍在。
- 新工作区可通过邀请入网；跨工作区发送用 `network::address` 成功。
- 暂停后该会话不再出现在目录、不能发送；恢复后回来。
- 归档后只读可见，不参与分发；删除后从列表消失。

### 风险

- `enable_workspaces` 在 Windows 上是否必需，需要实测；我们的 dispatch 补丁已去掉
  `cfg(unix)`，但注册表/配置可能仍受开关影响。
- 工作区 daemon 生命周期：应用退出后 daemon 是否保留？macOS 用 launchd；
  Windows 目前是按需拉起，需明确“关闭客户端是否停 daemon”。
- 删除工作区前必须确认没有 daemon 持有该目录。

### M7 补充：工作区删除 ✅（2026-11-28）

- `store::workspace_dir_for(id)`：拒绝 `primary`、分隔符和 `..`；用 `home_for`
  解析后 `canonicalize`，要求结果是 `workspaces_root()` 的**直接子目录**，防止符号
  链接/联接点把删除带出数据目录。单元测试覆盖根目录、嵌套目录和目录外路径。
- `backend::delete_workspace(id)`：在 `spawn_blocking` 里按 `daemon.lock` 结束该
  工作区 daemon，再 `remove_dir_all`；失败时重试 10 次（每次重新结束 daemon）。
- 前端：概览「工作区」列出全部 Network（主工作区无删除按钮），行内两次确认
  （删除 → 确认删除）并提示“消息记录无法恢复”；删除当前工作区时**先切回主工作区**
  再调用命令，避免 3 秒轮询把 daemon 重新拉起来占住数据库；删除后清掉该 Network
  的 localStorage 草稿（`removeNetworkDrafts`）。
- 工作区列表移出“当前 Network 已加入”分支：主工作区未入网时仍能管理独立工作区。
- 实测（隔离 `USERPROFILE`）：删除当前工作区、非当前工作区、未入网主工作区下的
  工作区都成功；目录消失、该工作区 daemon 结束、主工作区 daemon 与数据保留；
  失败场景（轮询重启 daemon）曾报 `os error 32`，即本轮修复的竞态。

## 5. M4 Codex AF_UNIX 兜底 ✅（2026-11-27 完成）

实际实现：`Engine/windows-codex-uds.patch`（追加在 `windows-codex-resume` 之后）。
Windows 分支在 `tokio::task::spawn_blocking` 里用 `uds_windows::UnixStream` 连接
`<CODEX_HOME>/app-server-control/app-server-control.sock`，设置 12 秒读写超时，再用
`tungstenite` 同步 WebSocket 客户端完成 handshake，按 Unix 分支同样的顺序发送
`initialize`、`initialized`、`thread/resume` 并校验回复 id/thread id。失败时错误信息
补上“消息已排队，打开原线程即可继续”。依赖 `uds_windows 1.2.1`、`tungstenite 0.30`，
Cargo.lock 变更一并放在补丁里（构建仍用 `--locked`）。补丁自带一个 mock AF_UNIX
WebSocket 服务端的测试，已通过，验证握手和请求/响应，不依赖真实 Codex。

待做：真实 Codex 上的端到端唤醒联调（需要能触发 resume 警告的排队场景）。

### 现状（实现前）

- `resume_queued` 在 Windows 直接 `bail!`；`codex queue --resume` 出现警告后不会
  直接调用 `thread/resume`。
- 消息仍在 Codex 队列里，打开原线程可继续。

### 目标

在 `codex queue --resume` 返回 resume 警告时，连接到 Codex 控制套接字并发送
`thread/resume`，让原线程自动继续。

### 技术事实

- Windows Codex 用 WinSock AF_UNIX 暴露控制端点；tokio 没有 Windows AF_UNIX。
- Codex 自己用 `codex_uds` + `uds_windows` + `async_io`。
- 现有 unix 实现见 `Engine/codex-resume-server.patch` / `codex-wake.patch`；
  `resume_queued` 的请求/响应 framing 可直接复用。

### 方案

- **推荐（改动小）**：加 `uds_windows` 依赖，用同步 `UnixStream` +
  `tokio::task::spawn_blocking` 完成一次短请求/响应；设置读超时。
- **备选（更贴近 Codex）**：`uds_windows` + `async_io` +
  `tokio-util/compat`，把 `AsyncRead/AsyncWrite` 适配到 tokio；依赖更多。
- 补丁：`Engine/windows-codex-uds.patch`，只改 `#[cfg(windows)]` 分支；
  保留现有 unix 实现。
- Cargo：`build-windows.ps1` 用 `--locked`，加依赖必须同时更新 `Cargo.lock`。
  可在补丁里带 lock 变更，或在脚本里加一步 `cargo update -p <crate> --precise ...`；
  后者会降低可复现性，优先前者。
- 测试：构造 resume 警告场景较难；至少加一个单元测试覆盖 socket 路径不存在时的
  降级，并在真实 Codex 上手工验证。macOS 行为不能回归。

### 风险

- Codex 控制套接字路径/命名规则随版本变化；需要从 `codex_uds` 源码确认。
- 超时/重连：不要阻塞 daemon 主循环；失败要回落到“消息已排队”。
- 新增依赖可能拉高构建时间，CI 缓存更值得做（见第 6 节）。

## 6. M5 安装包、签名与更新 ✅（2026-11-28 完成安装包；M8 补自动更新与签名脚手架）

已完成：

- `tauri.conf.json` 的 `bundle.resources` 把 `Engine/Bin/reason-network-backend.exe`
  放进 `backend/`；`backend_binary()` 启动时解析 `resource_dir()`，优先级为
  `REASON_NETWORK_BIN` → 内置后台 → 仓库 `Engine/Bin` → PATH。
- `nsis/hooks.nsh` + `backend/stop-daemons.ps1`：安装、升级、卸载前结束主工作区
  和各工作区的 daemon。
- `installMode: currentUser`，NSIS 安装包已能在本机构建。
- `.github/workflows/windows-release.yml`：手动或 `windows-v*` 标签触发，构建后台、
  跑冒烟、构建 NSIS 并上传 artifact。

未完成（需要真实凭据/环境）：正式更新密钥与代码签名证书、干净 Win10 虚拟机和
杀软验证、真实的双机升级验证。

### M8 自动更新 + 签名脚手架 ✅（2026-11-28）

- 依赖：`tauri-plugin-updater` 2.14 / `tauri-plugin-process` 2.4（Rust + JS），
  注册插件，capability 加 `updater:default`、`process:allow-restart`。
- `tauri.conf.json` 的 `plugins.updater`：端点
  `https://github.com/Kwkh/Reason_Network_UI/releases/latest/download/latest.json`，
  公钥为开发密钥（私钥在 `%USERPROFILE%\.tauri\reason-network-windows.key`，未提交）。
- `tauri.release.conf.json` 开 `createUpdaterArtifacts`；`scripts/build-release.mjs`
  在没有签名私钥时自动关掉该开关，CI 缺 Secrets 也能只出普通安装包。
- 概览「检查更新」：无新版提示“已是最新版本（x.y.z）”；有新版弹 `UpdateDialog`
  （版本、说明、下载进度），确认后 `downloadAndInstall` + `relaunch`；网络/更新源
  错误映射成中文提示。
- `scripts/latest-json.mjs`：从 `*_setup.exe.sig` 生成 updater 清单。Tauri v2 的
  Windows 更新包就是 NSIS 安装器本身，不是 `.nsis.zip`。
- `windows-release.yml`：`contents: write`；Secrets 守卫下生成 `.sig`/`latest.json`、
  signtool 签名安装器（`WINDOWS_CERTIFICATE_BASE64`/`_PASSWORD`），标签触发时创建
  草稿 Release。注意 GitHub 不允许在 step 级 `if` 用 `secrets` 上下文，已改为
  job env 转接，并给两个 job 加了手动/标签触发守卫（`7528979`）。
- 本地验证：开发密钥构建出 `*-setup.exe.sig`；`latest.json` 内容正确；临时本地
  更新端点下“有新版 → 对话框”“同版本 → 已是最新”“服务器不可达 → 中文错误”三条
  路径均通过；无密钥构建自动降级。真实下载安装/升级未在本机执行（会覆盖当前安装）。

### 现状（实现前）

- `tauri.conf.json` 已配置 NSIS，但未出包；`backend_binary()` 只找
  `REASON_NETWORK_BIN` → 仓库 `Engine/Bin` → PATH。
- 安装包不会自带后台。

### 实现步骤

1. **内置后台**：
   - 方案 A（推荐）：`bundle.resources` 放
     `reason-network-backend.exe`，运行时用 `app.path().resource_dir()` 查找；
   - 方案 B：`externalBin` sidecar，文件名必须带 target triple，
     例如 `reason-network-backend-x86_64-pc-windows-msvc.exe`。
   - `backend_binary()` 增加 resource 目录优先级（在仓库路径之前）。
2. **安装/卸载**：NSIS hook 停止 daemon；保留 `%USERPROFILE%\.reason`；
   可选首次启动引导 `setup --no-service`。
3. **签名**：Windows OV/EV 证书，CI 用 `signtool`；证书放 Secrets。
4. **自动更新**：`tauri-plugin-updater` + 签名 manifest（`latest.json`），
   GitHub Releases 托管；公钥写进 `tauri.conf.json`。
5. **CI release job**：构建后台 + 客户端，签名，上传 NSIS 和更新签名；
   只对 Windows 分支/标签触发，不动 macOS 的 `v1.2.4` 资产。
6. **验证**：干净 Win11 VM 安装、卸载保留数据、升级后 Network 仍可用；
   检查 SmartScreen/杀软误报。

### 风险

- WebView2 运行时：Win11 自带，Win10 需要 bootstrapper。
- 每用户安装 vs 每机器安装、长路径、中文用户名。
- 自动更新必须校验签名，不能只信 HTTPS。

## 7. M6 环境配置向导 ✅（2026-11-28 完成）

已实现：新增 `backend_info`、`app_integrations`、`setup_preview`、`setup_configure`
命令和 `SetupDialog`。入口在未加入 Network 的空状态「检查环境」和概览「环境配置」。
向导显示后台路径/版本/来源、`app-integrations <后台>` 的工具列表、Network/本机会话/
原生会话目录状态，以及 `setup --dry-run` 预览；点「配置本机工具…」后还要再点
「确认写入」才执行 `setup --no-service`，不会安装服务。验证：隔离 `USERPROFILE` 下
后台识别为“仓库构建”，预览显示 Claude Code 将被写入，确认后生成
`.claude/settings.json` 并在界面显示结果；debug 构建不再使用 `target\debug` 下的
旧资源，release/安装包仍优先内置后台。

- macOS 参考：`Sources/SetupView.swift`、`SetupService.swift`、
  `ParticipationInstaller.swift`。
- Windows 步骤：
  1. 找到内置后台并校验 `--version`；
  2. `setup --no-service`；
  3. `app-integrations --json` 检测 Codex/Claude/Gemini/dsh；
  4. 引导打开原对话并 `native-session-catalog` 确认登记；
  5. 显示 daemon/目录/会话状态，失败可重试。
- 不要未经确认改用户的工具配置；每一步展示将要写入的内容。

## 8. 已知问题与坑位

1. **来信附件名解析**：`store.rs::parse_files` 目前只处理数组；来信
   `messages.files` 是 `{"dir","files":[...]}` 对象，会被解析成空。M1 先修。
2. **工作区发送地址**：macOS 在 workspace 下用 `<network>::<address>`；
   Windows 当前传纯地址，需实测；若失败，`send_message` 增加 network 前缀。
3. **`enable_workspaces`**：Windows dispatch 已放开，但注册可能仍依赖该 op；
   工作区功能必须先调一次。
4. **`workspace-id`**：`list_networks` 现在用目录名；真实 id 在
   `workspace-id` 文件里，M3 要改。
5. **debug 版加载 devUrl**：直接 `cargo build` 的 debug 程序会连
   `http://localhost:1420`；要么 `npm run tauri:dev`，要么 release 构建。
6. **wry 覆盖 WebView2 环境变量**：`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`
   不生效；临时调试端口只能通过 `tauri.conf.json` 的
   `additionalBrowserArgs`，验证完必须删除。
7. **DPI**：`windows-app-manifest.xml` 已声明 Per-Monitor V2；
   `lib.rs` 用 `LogicalSize` 再设一次尺寸。测试截图的 PowerShell 进程
   不一定 DPI-aware，`GetWindowRect` 可能是逻辑坐标；用
   `GetDpiForWindow` 换算或先加载 UIAutomation。
8. **只读 DB 与 WAL**：打开 `network.db` 前先跑 `team --json` 拉起 daemon，
   避免撞上 WAL 恢复。
9. **命名管道名**：`\\.\pipe\reason-network-<FNV1a(home)>`；
   不要在 Tauri 里自己算，优先走引擎 CLI/新增 daemon-op。
10. **`send --from`**：要传 `sessions.key`，不是 `person/name`。
11. **补丁换行**：补丁文件保持 LF；Git autocrlf 只影响工作区警告。
12. **UI 测试坐标**：窗口在 150% 缩放下物理/逻辑尺寸不同；截图用
    `PrintWindow` + 物理尺寸，交互用 UI Automation 名称（“概览与设置”、
    “新建 Network”、“复制邀请链接”等）。
13. **WindowsApps 权限**：普通用户不能用 Rust/Python 枚举
    `C:\Program Files\WindowsApps`（`os error 5`），但可读 AppX 注册表
    `HKCU\...\AppModel\Repository\Packages\<包>\PackageRootFolder`，也能对显式
    包内路径做 `metadata`。找 Store 应用要用注册表，不要依赖目录遍历。
14. **UI 自动化窗口选择**：UIA 的根节点下可能有多个同进程窗口（包括无名的
    `Tao Thread Event Target`），用 `AutomationElement.FromHandle($proc.MainWindowHandle)`
    比按 ProcessId 找更稳；WebView2 内容会以 `ControlType.Document` 暴露按钮名。

## 9. 测试与调试手册

### 后台冒烟

```powershell
.\Tests\windows-smoke.ps1
.\Tests\windows-smoke.ps1 -JoinCheck
```

### 临时库注入（用于 UI 验证，不碰真实数据）

```powershell
$Root = Join-Path $env:TEMP ('rn-ui-' + [guid]::NewGuid().ToString('n'))
$State = Join-Path $Root '.reason\network'
New-Item -ItemType Directory -Force $State | Out-Null
$env:USERPROFILE = $Root; $env:HOME = $Root
$env:REASON_NETWORK_HOME = $State
& .\Engine\Bin\reason-network-backend.exe init ShotNet --as alice --no-setup --json
```

用 Python 只读/写入临时 `network.db` 可造 `sessions`、`messages`、
`workspace_sent`、`sent_receipts` 数据，具体列见第一阶段验证记录。
备注：SQLite 写连接要 `timeout=5`，daemon 可能同时持锁。

### UI 自动化

- 用 `UIAutomationClient` 从窗口句柄找按钮，`InvokePattern.Invoke()`；
- 截图用 `PrintWindow(hWnd, hdc, 2)`，位图尺寸取
  `GetWindowRect * GetDpiForWindow/96`；
- 需要调试端口时临时加 `additionalBrowserArgs`，不要提交。

### 真实 Codex 联调（2026-11-28 准备就绪，待登录）

- 本机是 Microsoft Store 版 Codex（`OpenAI.Codex_26.1120.6357.0`），内置
  `app\resources\codex.exe`（0.171.0-alpha.13.2），不在 PATH；后台
  `agent::find_bin` 支持 `REASON_NETWORK_CODEX_BIN` 指向它。
- 当前 `codex login status` = Not logged in；登录是浏览器 OAuth，只能用户本人完成。
- `Tests/codex-e2e.ps1`：临时 `CODEX_HOME` 只复制 `auth.json`（不读内容、不改真实
  配置），隔离 `USERPROFILE`/`REASON_NETWORK_HOME`，验证登录复用、init、
  `setup --no-service` 写 MCP、`codex exec` 建真实线程、`native-session-catalog`
  识别，并打印唤醒手工步骤（需原对话保持打开）。
- **M11 已实现**（`eff3740`）：客户端按 `CODEX_BIN` → PATH → 应用执行别名 →
  AppX 注册表查找 Codex CLI，并给后台进程注入 `REASON_NETWORK_CODEX_BIN`；
  Store 版用户默认即可使用唤醒。本脚本仍保留 `Find-CodexCli` 供独立运行。

### CI

- workflow：`.github/workflows/windows.yml`；
- 前端和 Tauri job 约 2–3 分钟；后台 job 冷编译约 15–20 分钟；
- 当前 token 无 Actions 日志下载权限；失败时看 job/step 名，必要时本地复现；
- 可优化：`Swatinem/rust-cache` + 固定 `CARGO_TARGET_DIR`，但改动 workflow
  会触发新一轮全量构建，等第二阶段一起做。

## 10. 实施顺序建议

1. ✅ **M1 附件**（2026-11-27 完成）。
2. ✅ **M2 草稿 + 通知**（2026-11-27 完成）。
3. ✅ **M3 工作区 + 暂停/恢复**（2026-11-27 完成；改为 Tauri 直连命名管道，无需引擎补丁）。
4. ✅ **M4 Codex AF_UNIX**（2026-11-27 完成；`windows-codex-uds.patch`）。
5. ◐ **M5 安装包/签名/更新**（2026-11-28 完成安装包与内置后台；签名/更新待凭据）。
6. ✅ **M6 配置向导**（2026-11-28 完成）。
7. ✅ **M7 工作区删除**（2026-11-28 完成；含 daemon 占用重试）。
8. ✅ **M8 自动更新 + 签名脚手架**（2026-11-28 完成；正式密钥/证书待提供）。
9. ✅ **M9 会话接入 Network**（2026-11-28 完成）。
10. ✅ **M10 网络管理与会话管理**（2026-11-28 完成；见下方 M10 小节）。
11. ✅ **M11 Codex CLI 自动发现**（2026-11-28 完成；见下方 M11 小节）。
12. ✅ **M12 已解散 Network 归档**（2026-11-29 完成；见下方 M12 小节）。

### M12 已解散 Network 归档 ✅（2026-11-29）

- `store::list_archives()`：扫描主工作区和 `~/.reason/workspaces` 下所有
  `network.db`，读取 `kv` 的 `dissolved:<id>` 与 `$.meta.body.name`；同名/同 id
  去重，主工作区优先。`archives_in()` 独立出来方便单测。
- `store::archive_messages(home, id, limit)`：校验 `dissolved:<id>` 存在后，把
  `messages`（`held=0`）与 `workspace_sent` 合并，按 `sent_at DESC` 取最近 N 条
  （默认 200、上限 500），再反转为时间正序；附件复用 `parse_files`。
- 命令 `list_archives` / `archive_messages`，`home` 复用 `home_for` 校验，DB 只读。
- UI：概览「已解散 Network 的记录」（不依赖入网状态），`ArchiveDialog` 显示
  sender → recipient、时间、正文、附件名；「移除归档」写入 localStorage
  `rn.hiddenArchives.v1`，只隐藏本机列表，不删引擎数据。
- 验证：18 项单测（归档识别、名称回退、位置、合并排序、条数上限、held 排除、
  未归档拒绝）；隔离 profile 造 `dissolved:` + 3 条消息，UIA 实测列表、只读记录、
  移除后分区消失。

### M11 Codex CLI 自动发现 ✅（2026-11-28）

- `Windows/src-tauri/src/codex.rs`：`REASON_NETWORK_CODEX_BIN`（仅当文件存在）→
  PATH `codex.exe` → `%LOCALAPPDATA%\Microsoft\WindowsApps\codex.exe` →
  HKCU AppX 注册表 `PackageRootFolder`（取最高版本 `OpenAI.Codex_*_x64__*`）→
  目录扫描兜底；结果 `OnceLock` 缓存。
- 关键事实：普通用户 `read_dir("C:\Program Files\WindowsApps")` 会得到
  `os error 5`（Rust/Python 一致），但 PowerShell/.NET 的 `GetDirectories` 能列出；
  因此注册表是 Store 版最可靠的来源。显式路径 `metadata` 可以正常读取。
- 注入点在 `backend_command()`：有效环境变量原样继承；未设置或指向不存在的文件
  才注入自动发现结果。`BackendInfo.codex_cli` 在环境配置向导显示路径或未发现。
- 限制：已运行的 daemon 不会重新读取环境变量；升级安装包会先结束 daemon。
- 验证：16 项 `cargo test --lib`；本机识别出 Store 版 CLI；隔离 profile 下
  UI Automation 打开「检查环境」，界面显示 Codex CLI 路径。

### M10 网络管理与会话管理 ✅（2026-11-28）

- 新命令：`invite_code`、`leave_network`（45 秒超时 + 退出校验）、
  `dissolve_network`（daemon op + 轮询确认）、`remove_device`、`set_receive_mode`、
  `set_sessions_participation`（批量，逐项失败原因）。
- `Snapshot.isFounder`：团队 `founder` vs 本机 endpoint；仅创建者显示解散/移除。
- 概览：Network 管理（邀请码复制、退出、解散、移除设备，均二次确认）；
  会话行「接收…」与「全部暂停/全部恢复」；接收偏好 kv 覆盖 sessions.tier 展示。
- 隔离实测：邀请码剪贴板一致；移除 B 后 B 未入网；解散后 A 未入网；退出 C 成功；
  批量暂停/恢复 DB 一致；持久 Codex 会话 push↔pull 切换成功，claude-code 提示不支持。
- 未覆盖：回合接收需要真实 hook；退出 Network 没有在线队友时的错误提示。
  归档已在 M12 补上。
- 坑位：PowerShell `$home` 是只读变量，测试脚本用 `$sHome` 并显式
  `REASON_NETWORK_HOME`，否则后台会把 `%USERPROFILE%` 当作 home。

### M9 会话接入 Network ✅（2026-11-28）

- `NetworkSummary.teamId`（主工作区 `read_team`、工作区 `workspace-id`）；
  `join_session_network` 校验原生 agent 后，向**主工作区** daemon 发
  `join_current_session`，主 daemon 按团队 id 选中工作区并转发。
- 概览「本机会话接入」每行「接入 Network…」：排除当前 Network 的目标按钮、
  二次确认、成功提示地址；`join` 是“多归属”，会话可以同时出现在多个 Network。
- 错误映射：未加入、同名歧义、原生身份缺失、Codex 线程不可用、接入中被暂停、
  Network 状态变化。
- 验证：隔离 profile（MainNet + WsNet）用 `register` 模拟 claude-code 会话，
  UI 实测接入工作区、切换查看、暂停/恢复、接回主工作区；两库
  `workspace-member` 与 `paused_sessions` 均符合预期。
- 待办：真实 Codex/Claude 会话的跨工作区收发验收。

每个里程碑：

- 单独提交，中文提交信息；
- 更新 `WINDOWS.md` / `Windows/README.md` / `CHANGELOG.md`；
- 本地跑构建、冒烟、`npm run build`、`cargo check`；
- 推送后等 CI；失败先看 job/step，再本地复现；
- 不修改 macOS SwiftUI 源码、`main`、`release/1.2.4`、`v1.2.4` 标签和
  已发布 Release 资产。
