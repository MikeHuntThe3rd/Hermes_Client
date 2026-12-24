#![allow(warnings)]

use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// Which output type goes with which function
// ============================================================================
//
// Setup, Shutdown ............................. data: None
// Login ....................................... LoginData
// SignUp ...................................... SignUpData
// InviteNewUser ............................... InviteNewUserData
// SendFriendRequest, ManageFriendRequests,
// SetRelation, RemoveRelation,
// ManageDirectMessageInvites,
// RemoveDirectMessage, CreateMessage, EditMessage,
// GuildInvite, ManageGuildInvites, CreateGuild,
// UpdateGuild, RemoveGuild, RemoveGuildMember,
// CreateChannel, UpdateChannel, RemoveChannel,
// CreateGuildMessage, UpdateGuildMessage,
// UserUpdate, RemoveUser ...................... EmptyData
// CreateDirectMessage ......................... CreateDirectMessageData
// FriendRequests .............................. FriendRequestsData
// FriendsList ................................. FriendsListData
// DirectMessageInvites ........................ DirectMessageInvitesData
// DirectMessages .............................. DirectMessagesData
// Messages .................................... MessagesData
// GuildInvites ................................ GuildInvitesData
// Guilds ...................................... GuildsData
// GuildMembers ................................ GuildMembersData
// Channels .................................... ChannelsData
// GuildMessages ............................... GuildMessagesData
// UploadObject ................................ UploadObjectData
// PullObject .................................. String

// ============================================================================
// INPUTS
// ============================================================================

// ---- Users ------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshParams {
    pub refresh_tkn: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DsTokenParams {
    pub access: String,
    pub ds_id: Uuid,
    pub device_id: Uuid
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoginParams {
    pub username: String,
    pub password: String,
    pub private_key: String,
    pub certificate: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SignUpParams {
    pub key: String,
    pub nickname: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InviteNewUserParams {
    pub privilege_level: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserUpdateParams {
    pub nickname: String,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub profile_picture: Option<Uuid>,
}

// ---- Relations --------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct SendFriendRequestParams {
    pub user_id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FriendRequestsParams {
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ManageFriendRequestsParams {
    pub user_id: Uuid,
    pub accept: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FriendsListParams {
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SetRelationParams {
    pub user_id: Uuid,
    pub state: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveRelationParams {
    pub user_id: Uuid,
}

// ---- Direct messages --------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct CreateDirectMessageParams {
    pub member_id: Uuid,
    pub access: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DirectMessageInvitesParams {
    pub access: String,
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ManageDirectMessageInvitesParams {
    pub user_id: Uuid,
    pub accept: bool,
    pub access: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DirectMessagesParams {
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveDirectMessageParams {
    pub dm_id: Uuid,
}

// ---- DM messages ------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct CreateMessageParams {
    pub dm_id: Uuid,
    pub message: String,
    pub file_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MessagesParams {
    pub dm_id: Uuid,
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EditMessageParams {
    pub dm_id: Uuid,
    pub message_id: i64,
    pub message: String,
    pub file_ids: Vec<Uuid>,
}

// ---- Guilds -----------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct GuildInviteParams {
    pub guild_id: Uuid,
    pub user_id: Uuid,
    pub rank: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildInvitesParams {
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ManageGuildInvitesParams {
    pub invite_id: Uuid,
    pub accept: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateGuildParams {
    pub name: String,
    pub guild_picture: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildsParams {
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

/// Note: the spec has no guild id here.
#[derive(Debug, Clone, Deserialize)]
pub struct UpdateGuildParams {
    pub name: String,
    pub guild_picture: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveGuildParams {
    pub guild_id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildMembersParams {
    pub guild_id: Uuid,
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveGuildMemberParams {
    pub guild_id: Uuid,
    pub member_id: Uuid,
}

// ---- Channels ---------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct CreateChannelParams {
    pub guild_id: Uuid,
    pub name: String,
    pub category: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelsParams {
    pub guild_id: Uuid,
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateChannelParams {
    pub guild_id: Uuid,
    pub channel_id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveChannelParams {
    pub guild_id: Uuid,
    pub channel_id: Uuid,
}

// ---- Guild messages ---------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct CreateGuildMessageParams {
    pub guild_id: Uuid,
    pub channel_id: Uuid,
    pub message: String,
    pub file_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildMessagesParams {
    pub guild_id: Uuid,
    pub channel_id: Uuid,
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateGuildMessageParams {
    pub guild_id: Uuid,
    pub channel_id: Uuid,
    pub message_id: i64,
    pub message: String,
    pub file_ids: Vec<Uuid>,
}

// ---- Objects ----------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct UploadObjectParams {
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PullObjectParams {
    pub object_id: Uuid,
}

// ============================================================================
// OUTPUTS
// ============================================================================

// ---- Users ------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct LoginData {
    pub id: Uuid,
    pub nickname: String,
    pub privilege: String,
    pub profile_picture: Option<Uuid>,
    pub access_token: String,
    pub refresh_token: String,
    pub certificate: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DsTokenData {
    pub token: String,
    pub expires_at: i64
}

#[derive(Debug, Clone, Serialize)]
pub struct SignUpData {
    pub id: Uuid,
    pub nickname: String,
    pub privilege: String,
    pub profile_picture: Option<Uuid>,
    pub access_token: String,
    pub refresh_token: String,
    pub private_key: String,
    pub certificate: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InviteNewUserData {
    pub access: String,
}

// ---- Relations --------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct FriendRequestEntry {
    pub user_id: Uuid,
    pub nickname: String,
    pub profile_picture: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FriendRequestsData {
    pub cursor: String,
    pub pages: Vec<FriendRequestEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FriendEntry {
    pub user_id: Uuid,
    pub nickname: String,
    pub profile_picture: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FriendsListData {
    pub cursor: String,
    pub pages: Vec<FriendEntry>,
}

// ---- Direct messages --------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct CreateDirectMessageData {
    pub group_id: Uuid,
}

#[derive(Debug, Clone, Serialize)]
pub struct DirectMessageInviteEntry {
    pub id: Uuid,
    pub direct_message_id: Uuid,
    pub recipient: Uuid,
}

#[derive(Debug, Clone, Serialize)]
pub struct DirectMessageInvitesData {
    pub cursor: String,
    pub pages: Vec<DirectMessageInviteEntry>,
    pub access: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DirectMessageEntry {
    pub id: i64,
    pub user_a: Uuid,
    pub user_b: Uuid,
}

#[derive(Debug, Clone, Serialize)]
pub struct DirectMessagesData {
    pub cursor: String,
    pub pages: Vec<DirectMessageEntry>,
}

// ---- DM messages ------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct MessageEntry {
    pub id: i64,
    pub message: String,
    pub file_ids: Vec<Uuid>,
    pub dm_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Debug, Clone, Serialize)]
pub struct MessagesData {
    pub cursor: String,
    pub pages: Vec<MessageEntry>,
}

// ---- Guilds -----------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct GuildInviteEntry {
    pub id: Uuid,
    pub guild_id: Uuid,
    pub recipient: Uuid,
    pub rank: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct GuildInvitesData {
    pub cursor: String,
    pub pages: Vec<GuildInviteEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GuildEntry {
    pub id: Uuid,
    pub name: String,
    pub group_picture: Uuid,
}

#[derive(Debug, Clone, Serialize)]
pub struct GuildsData {
    pub cursor: String,
    pub pages: Vec<GuildEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GuildMemberEntry {
    pub user_id: Uuid,
    pub nickname: String,
    pub profile_picture: Option<Uuid>,
    pub rank: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct GuildMembersData {
    pub cursor: String,
    pub pages: Vec<GuildMemberEntry>,
}

// ---- Channels ---------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct ChannelEntry {
    pub id: Uuid,
    pub name: String,
    pub category: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChannelsData {
    pub cursor: String,
    pub pages: Vec<ChannelEntry>,
}

// ---- Guild messages ---------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct GuildMessageEntry {
    pub id: i64,
    pub message: String,
    pub file_ids: Vec<Uuid>,
    pub channel_id: Uuid,
    pub user_id: Uuid,
}

#[derive(Debug, Clone, Serialize)]
pub struct GuildMessagesData {
    pub cursor: String,
    pub pages: Vec<GuildMessageEntry>,
}

// ---- Objects ----------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct UploadObjectData {
    pub id: Uuid,
}