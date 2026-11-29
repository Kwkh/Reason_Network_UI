## 概述

> 状态：2026-11-29 已合并到 `windows`（merge commit `e6ade68`）；随后把 `main`
> 合进 `windows` 并快进，三支对齐到 `5f88adf`，再用 `e38c36a` 把 macOS
> Sources/Resources/Tools/Xcode/macOS 测试严格重置为 `7a82124`（Ken 的版本）。

按 Phase 1 handoff 完成 Windows x64 适配：从上游 `v0.12.17`（`5872711`）用既有补丁顺序构建后台，启用 Windows 命名管道与多工作区分发，并新增 Tauri v2 + React + TypeScript 客户端。界面按 `Sources/ContentView.swift` 的 SwiftUI 设计实现。

在第一阶段基础上，第二阶段完成了附件、每会话草稿与通知、工作区管理与会话暂停/恢复、Codex AF_UNIX 唤醒兜底、Codex CLI 自动发现、NSIS 安装包（内置后台）、环境配置向导、自动更新、网络管理、会话管理与已解散 Network 归档。

未改动 macOS SwiftUI 源码、后台仓库、`main`、`release/1.2.4`、`v1.2.4` 标签或已发布 Release 资产。

## 实现

### 后台（Engine/）

- `build-windows.ps1`：固定上游提交、校验、23 个补丁、4 个既有 cargo 测试、release 构建，产出 `Engine/Bin/reason-network-backend.exe`。
- `windows-workspaces.patch`：`ipc::connect_in(home)` 跨平台化；Windows 命名管道 + `ERROR_PIPE_BUSY` 重试 + `daemon.lock` PID 校验；放开工作区 dispatch。
- `windows-codex-resume.patch`：给 `resume_queued` 拆平台分支。
- `windows-codex-uds.patch`：Windows 上在阻塞线程里用 `uds_windows` 连接 Codex 的 AF_UNIX 控制套接字，再用同步 `tungstenite` 完成 WebSocket 握手，发送 `initialize` / `initialized` / `thread/resume`；失败回落到“消息已排队”。Cargo.lock 变更在补丁内，补丁自带 mock 服务端测试。

### 客户端与界面（Windows/）

- Tauri v2 + React 19 + TypeScript + Vite；只读 `network.db`，收发/目录/入网走 CLI。
- 双栏布局、person → agent 分组、labelColor 气泡、悬浮圆角 22 输入区、概览 sheet。
- 附件：文本附件选择、校验、chips、消息附件预览/另存、`--notify` 提醒开关。
- 草稿：按 Network + 本机会话 + 对方会话保存正文、附件、提醒、回复目标。
- 通知：`Snapshot.incoming` + Windows toast，点击通知切回会话。
- 工作区：概览新建/加入独立工作区，写 `workspace-id`，按团队 id 定位；会话暂停/恢复直接走 daemon 命名管道并回读确认。工作区可在概览里删除：两次确认后结束该工作区 daemon、删除本机数据库，当前工作区会切回主工作区；路径校验确保只删 `~/.reason/workspaces` 的直接子目录。
- 会话接入 Network：概览「本机会话接入」可把原生 agent 会话接入主工作区或任一独立工作区（daemon `join_current_session`），接入后会话同时出现在多个 Network，仍可暂停/恢复；常见错误给中文提示。
- Network 管理：概览可复制一次性邀请码、退出 Network、创建者解散 Network 与移除设备；退出走 CLI `leave`（45 秒超时），解散/移除走 daemon 操作，均二次确认并翻译错误。
- 会话管理：Codex 会话可切换即时推送 / 回合接收 / 手动收件（daemon `set_receive_mode`），支持全部暂停/全部恢复（批量逐项返回失败原因）；接收偏好优先于 `sessions.tier` 展示。
- Codex CLI 自动发现：按 `REASON_NETWORK_CODEX_BIN` → PATH → 应用执行别名 → AppX 注册表 `PackageRootFolder` 查找 `codex.exe`，给后台注入 `REASON_NETWORK_CODEX_BIN`，Store/MSIX 版 Codex 默认即可使用唤醒；普通用户无权枚举 WindowsApps，因此注册表是主要来源。环境配置向导显示发现路径或“未发现”。
- 已解散 Network 归档：概览扫描主工作区和独立工作区 `kv` 里的 `dissolved:<id>`，只读合并 `messages` 与 `workspace_sent`（最新 200 条）显示发送方、接收方、正文和附件名。「移除归档」只在 `localStorage` 隐藏本机列表项，不改写引擎数据库；独立工作区仍可用「删除工作区」彻底删除。
- 安装包：`tauri.release.conf.json` 内置后台与 NSIS 钩子，安装/升级/卸载前结束 daemon。
- 自动更新：`tauri-plugin-updater` 检查 Releases 的 `latest.json`，概览「检查更新」显示版本说明、下载进度并在确认后安装重启；`build-release.mjs` 在缺签名私钥时自动退化为普通安装包，`latest-json.mjs` 生成清单。
- 环境配置：显示后台信息、已接入工具、状态和 `setup --dry-run` 预览，二次确认后执行 `setup --no-service`。
- 新增 Per-Monitor V2 DPI 清单、逻辑尺寸、AppUserModelID、debug 构建隐藏控制台。

### CI / 文档

- `.github/workflows/windows.yml`：后台构建+冒烟、前端 typecheck/build、Tauri `cargo check`。
- `.github/workflows/windows-release.yml`：手动或 `windows-v*` 标签构建 NSIS，按 Secrets 生成更新签名与 `latest.json`、用 signtool 签名并创建 Release（prerelease），缺凭据时自动跳过对应步骤。
- `WINDOWS.md`、`Windows/README.md`、`README.md`、`CHANGELOG.md`。

## 验证

环境：Windows 11 26320，Rust 1.100.0 MSVC，VS 2022 Build Tools 14.44，Node 26。

```powershell
.\Engine\build-windows.ps1                 # 退出码 0；23 个补丁；四组测试；24 MB exe
.\Tests\windows-smoke.ps1                  # PASS
.\Tests\windows-smoke.ps1 -JoinCheck       # PASS（两个隔离实例经中继入网）
.\Tests\codex-e2e.ps1                      # 真实 Codex 联调准备（需先 codex login）
cd Windows; npm run build                  # tsc --noEmit + vite build
cd src-tauri; cargo test --lib             # 18 项
cd src-tauri; cargo check
cd ..; npm run tauri:build                 # NSIS 约 9.95 MB
```

UI Automation + `PrintWindow` 实测：空状态、概览、建网、附件选择/预览/另存、消息气泡、草稿切换与重启恢复、通知实际弹出、工作区创建/加入/切换、会话暂停/恢复、环境配置预览与写入。

安装包：静默安装到临时目录；把仓库后台改名后仍能启动，daemon 路径为安装目录 `backend\`；卸载后 daemon 停止、`~/.reason` 数据保留。

自动更新：开发密钥构建产出 `*-setup.exe.sig` 与 `latest.json`；本地临时更新端点实测“有新版本→更新对话框”“同版本→已是最新”“服务器不可达→中文错误”，缺私钥构建自动降级。真实下载安装和覆盖升级未在本机执行。

工作区删除：隔离 profile 实测删除当前/非当前工作区均成功，目录消失、对应 daemon 结束、主工作区数据保留。

会话接入：隔离 profile（MainNet + WsNet）用模拟 claude-code 会话实测“接入 WsNet → 切到 WsNet → 暂停/恢复 → 接回 MainNet”，两个数据库的 `workspace-member` 与暂停表符合预期；真实 Codex/Claude 会话验收待做。

网络与会话管理：隔离 A/B、C/D、S 实例实测一次性邀请码（剪贴板一致）、移除设备、解散 Network、退出 Network、全部暂停/恢复；持久注册 Codex 会话后实测 push ↔ pull 切换（kv 与界面标签一致），claude-code 切换给出“不支持”提示。

Codex CLI 自动发现：`cargo test --lib`（版本号比较、环境变量/PATH/别名/目录扫描优先级、后台注入）；本机实际识别出 Store 版 `OpenAI.Codex_26.1120.6357.0` 的 `codex.exe`；隔离 profile 下用 UI Automation 打开「检查环境」，确认界面显示该路径。

已解散 Network 归档：`cargo test --lib` 18 项（归档识别、名称回退、位置、消息合并排序、条数上限、`held=1` 排除、未归档拒绝、Codex 相关 7 项）；隔离 profile 造 `dissolved:` 与三条消息后，UI Automation 实测概览归档分区、只读消息与附件名、移除归档后分区消失。

## 已知限制

- 附件仅支持 UTF-8 文本。
- 通知点击在 Windows 仅 toast 显示期间上报；开发构建通知归属显示宿主进程名，安装包内显示产品名。
- 会话接收模式目前只支持 Codex；回合接收需要该会话先运行过真实回合；退出 Network 需要至少一位在线队友确认；真实 Codex/Claude 的跨工作区收发验收待做。
- 归档只提供只读记录（最新 200 条）和从本机列表隐藏；“移除归档”不会删除引擎数据库里的聊天记录，独立工作区可改用「删除工作区」。
- 真实 Codex 的 `resume_queued` 端到端唤醒未联调（本机 Store 版 Codex 未登录；客户端已能自动发现 MSIX 内置 CLI，`Tests\codex-e2e.ps1` 也保留隔离环境与手工设置方式）。已经运行的 daemon 不会重新读取环境变量，升级或重启后台后自动发现才生效。
- 安装包未做 Authenticode 签名、未在干净 Win10/杀软环境验证；自动更新使用开发公钥（私钥未入库），正式发布前需换正式密钥并实测一次升级。
- 未在真实 macOS ↔ Windows 双机环境跑完整端到端；本机双实例已通过。

## 提交

- `637a5f5` Windows 第一阶段：后台命名管道适配与 TypeScript 客户端
- `b35d385` 修复 Windows 冒烟脚本的双实例入网场景
- `96e636c` 修复 Tauri 桥接层 has_column 的借用生命周期
- `b3ec4da` 新建和加入 Network 固定写入主工作区
- `82a6056` 按 SwiftUI 设计重做 Windows 界面
- `685a97e` M1 附件收发与预览另存
- `e924665` M2 每会话草稿与桌面通知
- `cae3bc3` M3 工作区管理与会话暂停/恢复
- `19ba346` M4 Codex AF_UNIX 唤醒兜底
- `ab0dfc7` 补充通知点击所需的窗口权限
- `f02331d` M5 NSIS 安装包与内置后台
- `2d08fbd` M6 环境配置向导
- `edcc5bb` M7 工作区删除
- `022052a` M8 自动更新与签名脚手架
- `7528979` 修复 Windows Release 工作流校验与触发守卫
- `1fe7226` 补充自动更新发布说明
- `1cff041` 文档：补充工作区会话范围与删除说明
- `995f374` M9 本机会话接入 Network
- `47dd93e` 真实 Codex 联调准备脚本
- `1edd659` M10 网络管理与会话管理
- `eff3740` M11 自动发现 Codex CLI
- `ba1e5f6` M12 已解散 Network 归档
