#![allow(warnings)]

use core::alloc;
use dashmap::DashMap;
use diesel::{Connection, SqliteConnection, deserialize};
use diesel_migrations::{EmbeddedMigrations, embed_migrations};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use time::OffsetDateTime;
use tokio::sync::Mutex;
use uuid::Uuid;

pub static GLOBAL_STORE: LazyLock<DashMap<u64, String>> = LazyLock::new(|| DashMap::new());

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub type Conn = Mutex<SqliteConnection>;

#[repr(C)]
pub struct InternalStringBuffer {
    pub ptr: *mut u8,
    pub len: usize,
}

#[derive(Deserialize)]
pub struct YamlObject {
    pub FunctionName: String,
    pub Params: String,
}

pub struct RawResponse {
    pub status: http::StatusCode,
    pub headers: http::HeaderMap,
    pub body: Option<bytes::Bytes>,
}

// ===== external types =====

#[derive(Serialize, Deserialize, PartialEq)]
pub enum TokenType {
    Access,
    Refresh,
}

#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub enum PrivilegeT {
    Consumer,
    Proprietor,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum RankT {
    User,
    Admin,
    Owner,
}

#[derive(Serialize, Deserialize)]
pub enum ChannelT {
    Text,
    Voice,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogKind {
    Commit,
    Proposal,
    Application,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MailboxKind {
    Welcome,
    FriendRequest,
    FriendResponse,
    InviteAccept,
    InviteDecline,
    DeviceLink,
    Other,
}

#[derive(Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub prv: PrivilegeT,
    pub home_ds: Uuid,
    pub nickname: String,
    pub username: String,
    pub password: String,
    pub changes: i64,
    pub pfp: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct UserTokenObj {
    pub user_data: User,
    pub token_data: TokenPair,
}

#[derive(Serialize, Deserialize)]
pub struct SingleJwtObj {
    pub token: String,
}

#[derive(Serialize, Deserialize)]
pub struct TokenPair {
    pub access_tkn: String,
    pub refresh_tkn: String,
}

#[derive(Serialize, Deserialize)]
pub struct DsCreds {
    pub ds_id: Uuid,
    pub device_id: Uuid,
}

// ===== input types =====

#[derive(Serialize)]
pub struct KeyPackageInput {
    pub key_packages: Vec<String>,
    pub last_resort: String,
}

#[derive(Serialize)]
pub struct StrippedUser {
    nickname: String,
    username: String,
    password: String,
    pfp: String,
    home_ds: String,
}

#[derive(Serialize)]
pub struct PrivLevel {
    pub prv_level: PrivilegeT,
}

#[derive(Serialize)]
pub struct LoginCred {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct SignupCred {
    pub nickname: String,
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct KeyPkgClaimInput {
    pub user_id: Uuid,
}

#[derive(Serialize)]
pub struct GroupMemberElement {
    pub user_id: Uuid,
    pub device_id: Uuid,
}

#[derive(Serialize)]
pub struct NewGroupInput {
    pub id: Uuid,
    pub group_info: String,
    pub memeber_hints: Vec<GroupMemberElement>,
}

#[derive(Serialize)]
pub struct GroupProposalInput {
    pub epoch: i64,
    pub proposal: String,
}

#[derive(Serialize)]
pub struct WelcomeElement {
    pub recipient_user: Uuid,
    pub recipient_device: Uuid,
    pub welcome: String,
}

#[derive(Serialize)]
pub struct HintElement {
    pub user_id: Uuid,
    pub device_id: Uuid,
}

#[derive(Serialize)]
pub struct CommitInput {
    pub epoch: i64,
    pub commit: String,
    pub group_info: String,
    pub welcomes: Vec<WelcomeElement>,
    pub add_hints: Vec<HintElement>,
    pub remove_hints: Vec<HintElement>,
}

#[derive(Serialize)]
pub struct PrivateMessageInput {
    pub epoch: i64,
    pub ciphertext: String,
}

#[derive(Serialize)]
pub struct MailboxInput {
    pub recipient_user: Uuid,
    pub recipient_device: Option<Uuid>,
    pub kind: MailboxKind,
    pub payload: String,
}

// ===== output types =====

#[derive(Deserialize)]
pub struct SeqEpochResp {
    pub seq: i64,
    pub epoch: i64,
}

#[derive(Deserialize)]
pub struct SeqResp {
    pub seq: i64,
}

#[derive(Deserialize)]
pub struct KeyPkgsClaimElementResp {
    pub device_id: Uuid,
    pub key_package: String,
    pub is_last_resort: bool,
}

#[derive(Deserialize)]
pub struct KeyPackagesResp {
    pub stored: i64,
    pub avalible: i64,
}

#[derive(Deserialize)]
pub struct DeviceCredential {
    pub device_id: Uuid,
    pub credential_type: String,
    pub credential: String,
    pub key_id: String,
    pub not_after: i64,
}

#[derive(Deserialize)]
pub struct IntermediateKeys {
    pub key_id: String,
    pub public_key: String,
    pub not_before: i64,
    pub not_after: i64,
    pub root_signature: String,
}

#[derive(Deserialize)]
pub struct UserProfile {
    user_id: Uuid,
    nickname: String,
    pfp: Option<String>,
    home_ds: Uuid,
}

#[derive(Deserialize)]
pub struct Devices {
    device_id: Uuid,
    user_id: Uuid,
    sig_pubkey: String,
    created_at: i64,
    revoked: bool,
}

#[derive(Deserialize)]
pub struct DeviceElement {
    pub device_id: Uuid,
    pub sig_pubkey: String,
    pub created_at: i64,
}

#[derive(Deserialize)]
pub struct SignedDeviceList {
    pub user_id: Uuid,
    pub version: i64,
    pub devices: Vec<DeviceElement>,
    pub iat: i64,
    pub key_id: String,
    pub signature: String,
}

#[derive(Deserialize)]
pub struct Ds {
    pub id: Uuid,
    pub base_url: String,
    pub name: String,
    pub max_key_pkgs: i16,
}

#[derive(Deserialize)]
pub struct SignedDsList {
    ds: Vec<Ds>,
    iat: i64,
    key_id: String,
    signature: String,
}

#[derive(Deserialize)]
pub struct Jwks {
    pub kty: String,
    pub crv: String,
    pub x: String,
    pub kid: Uuid,
    pub alg: String,
    #[serde(rename = "use")]
    pub usage: String,
}

#[derive(Deserialize)]
pub struct DeletedUserElement {
    pub seq: i64,
    pub user_id: Uuid,
    pub deleted_at: i64,
    pub key_id: String,
    pub signature: Vec<u8>,
}

#[derive(Deserialize)]
pub struct DeletedUsers {
    pub cursor: Option<String>,
    pub deletions: Vec<DeletedUserElement>,
}

#[derive(Deserialize)]
pub struct PkgsResp {
    pub avalible: i64,
    pub has_last_resort: bool,
}

#[derive(Deserialize)]
pub struct GroupInfoResp {
    pub infos: Vec<GroupInfoElement>,
    pub pin: Option<i64>,
}

#[derive(Deserialize)]
pub struct GroupInfoElement {
    pub seq: i64,
    pub epoch: i64,
    pub group_info: String,
}

#[derive(Deserialize)]
pub struct LogEntry {
    pub seq: i64,
    pub epoch: i64,
    pub kind: LogKind,
    pub payload: String,
    pub created_at: OffsetDateTime,
}

pub struct LogEntryByteArray {
    pub seq: i64,
    pub epoch: i64,
    pub kind: LogKind,
    pub payload: Vec<u8>,
    pub created_at: OffsetDateTime,
}

#[derive(Deserialize)]
pub struct LogsResp {
    pub logs: Vec<LogEntry>,
    pub pin: Option<i64>,
}

#[derive(Deserialize)]
pub struct MailboxItem {
    pub id: Uuid,
    pub kind: MailboxKind,
    pub payload: String,
    pub ord: i64,
}

#[derive(Deserialize)]
pub struct MailboxPage {
    pub items: Vec<MailboxItem>,
    pub pin: Option<i64>,
}

#[derive(Deserialize)]
pub struct DsInfo {
    pub name: String,
    pub max_key_pkgs: u8,
}
