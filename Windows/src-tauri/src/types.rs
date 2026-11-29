use serde::{Deserialize, Serialize};

/// 一个可切换的 Network：主工作区或 `~/.reason/workspaces/<id>`。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSummary {
    pub id: String,
    pub name: String,
    /// 团队 id：主工作区和独立工作区都填，用于把本机会话接入指定 Network。
    pub team_id: Option<String>,
    pub person: String,
    pub machine: String,
    pub joined: bool,
    pub primary: bool,
}

/// 已解散 Network 的本机归档。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSummary {
    /// 团队 id（`dissolved:<id>` 的后半段）。
    pub id: String,
    pub name: String,
    /// None 表示主工作区；Some 是 `~/.reason/workspaces` 下的目录名。
    pub home: Option<String>,
    /// 展示用位置（主工作区 / 工作区 <目录名>）。
    pub location: String,
}

/// 归档中的只读消息；发送方和接收方保留数据库里的原始地址。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveMessage {
    pub id: String,
    pub at: i64,
    pub sender: String,
    pub recipient: String,
    pub body: String,
    /// true 表示来自 `workspace_sent`（本机发出）。
    pub outgoing: bool,
    pub attachments: Vec<Attachment>,
}

/// 把本机会话接入某个 Network 后，daemon 返回的地址信息。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinResult {
    pub network_id: String,
    pub network_name: String,
    pub address: String,
    pub online: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    pub person: String,
    pub machine: String,
    pub endpoint: String,
    pub online: bool,
    pub is_me: bool,
    pub verified: bool,
}

/// 引擎数据库 `sessions` 表里登记的本地会话。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalSession {
    pub name: String,
    pub key: String,
    pub agent: String,
    pub cwd: String,
    pub repo: Option<String>,
    pub branch: Option<String>,
    pub doing: Option<String>,
    pub tier: String,
    pub last_seen: i64,
    pub online: bool,
}

/// 已暂停接入的本机会话；在概览里可以恢复。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PausedSession {
    pub name: String,
    pub key: String,
    pub agent: String,
}

/// `who --json` 返回的本机与队友会话目录。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectorySession {
    pub address: String,
    pub name: String,
    pub person: String,
    pub agent: String,
    pub status: String,
    pub doing: Option<String>,
    pub title: Option<String>,
    pub is_me: bool,
    pub unread: u32,
    pub since: Option<i64>,
}

/// 某个队友会话最近一条来信，用于桌面通知和未读提示。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IncomingNotice {
    pub peer: String,
    pub local: String,
    pub message_id: String,
    pub at: i64,
    pub sender: String,
    pub preview: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Conversation {
    pub peer: String,
    pub last_at: i64,
    pub preview: String,
    pub unread: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    pub name: String,
    /// 来信附件的收件箱子目录（26 位 ULID）；发件记录没有。
    pub directory: Option<String>,
}

/// 已通过校验、等待发送的本地附件。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentDraft {
    pub path: String,
    pub name: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub at: i64,
    /// `in` 或 `out`
    pub direction: String,
    pub peer: String,
    pub body: String,
    pub reply_to: Option<String>,
    pub stage: Option<String>,
    pub attachments: Vec<Attachment>,
    /// 这条收到的消息是否已被本机回复。
    pub replied: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub joined: bool,
    pub network_id: Option<String>,
    pub network_name: Option<String>,
    /// 当前机器是否是 Network 创建者（创建者才能解散、移除设备）。
    pub is_founder: bool,
    pub person: String,
    pub machine: String,
    pub members: Vec<Member>,
    pub directory: Vec<DirectorySession>,
    pub locals: Vec<LocalSession>,
    pub paused_sessions: Vec<PausedSession>,
    pub conversations: Vec<Conversation>,
    pub messages: Vec<ChatMessage>,
    /// 当前本机会话下，每个队友会话的最近一条来信。
    pub incoming: Vec<IncomingNotice>,
    pub selected_local: Option<String>,
    pub selected_peer: Option<String>,
    /// 后台或目录读取失败时的提示，界面只展示不阻塞。
    pub hint: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SendOutcome {
    pub output: String,
}

/// 环境配置向导展示的后台信息。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackendInfo {
    pub path: String,
    pub version: String,
    /// 环境变量、安装包内置、仓库构建或 PATH。
    pub source: String,
    /// 自动发现的 Codex CLI；未发现时为 None，唤醒只会在手动设置环境变量后可用。
    pub codex_cli: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeEntry {
    pub agent: String,
    pub id: String,
    pub cwd: Option<String>,
    pub project: Option<String>,
    pub title: Option<String>,
    pub updated: f64,
}

/// 批量暂停/恢复的结果：成功的数量和失败原因。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticipationBatch {
    pub changed: usize,
    pub failures: Vec<ParticipationFailure>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticipationFailure {
    pub key: String,
    pub error: String,
}
