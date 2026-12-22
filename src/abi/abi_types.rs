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
// CreateDirectMessage, ManageDirectMessageInvites,
// RemoveDirectMessage, CreateMessage, EditMessage,
// GuildInvite, ManageGuildInvites, CreateGuild,
// UpdateGuild, RemoveGuild, RemoveGuildMember,
// CreateChannel, UpdateChannel, RemoveChannel,
// CreateGuildMessage, UpdateGuildMessage,
// UserUpdate, RemoveUser ...................... EmptyData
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

#[derive(Debug, Clone, Deserialize)]
pub struct LoginParams {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SignUpParams {
    pub key: String,
    pub nickname: String,
    pub username: String,
    pub password: String,
    #[serde(default)]
    pub profilePicture: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct InviteNewUserParams {
    pub priviligeLevel: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserUpdateParams {
    pub nickname: String,
    pub username: String,
    pub password: String,
    pub profilePicture: Uuid,
}

// ---- Relations --------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct SendFriendRequestParams {
    pub userId: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FriendRequestsParams {
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ManageFriendRequestsParams {
    pub userId: Uuid,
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
    pub userId: Uuid,
    pub state: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveRelationParams {
    pub userId: Uuid,
}

// ---- Direct messages --------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct CreateDirectMessageParams {
    pub memberId: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DirectMessageInvitesParams {
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ManageDirectMessageInvitesParams {
    pub userId: Uuid,
    pub accept: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DirectMessagesParams {
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveDirectMessageParams {
    pub dmId: Uuid,
}

// ---- DM messages ------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct CreateMessageParams {
    pub dmId: Uuid,
    pub message: String,
    pub fileIds: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MessagesParams {
    pub dmId: Uuid,
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EditMessageParams {
    pub dmId: Uuid,
    pub messageId: i64,
    pub message: String,
    pub fileIds: Vec<Uuid>,
}

// ---- Guilds -----------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct GuildInviteParams {
    /// Spelled `guilId` in the spec; rename the field if that is a typo.
    pub guilId: Uuid,
    pub userId: Uuid,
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
    pub inviteId: Uuid,
    pub accept: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateGuildParams {
    pub name: String,
    pub guildPicture: Uuid,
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
    pub guildPicture: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveGuildParams {
    pub guildId: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildMembersParams {
    pub guildId: Uuid,
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveGuildMemberParams {
    pub guildId: Uuid,
    pub memberId: Uuid,
}

// ---- Channels ---------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct CreateChannelParams {
    pub guildId: Uuid,
    pub name: String,
    pub category: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChannelsParams {
    pub guildId: Uuid,
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateChannelParams {
    pub guildId: Uuid,
    pub channelId: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RemoveChannelParams {
    pub guildId: Uuid,
    pub channelId: Uuid,
}

// ---- Guild messages ---------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct CreateGuildMessageParams {
    pub guildId: Uuid,
    pub channelId: Uuid,
    pub message: String,
    pub fileIds: Vec<Uuid>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GuildMessagesParams {
    pub guildId: Uuid,
    pub channelId: Uuid,
    pub limit: u32,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateGuildMessageParams {
    pub guildId: Uuid,
    pub channelId: Uuid,
    pub messageId: i64,
    pub message: String,
    pub fileIds: Vec<Uuid>,
}

// ---- Objects ----------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct UploadObjectParams {
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PullObjectParams {
    pub objectId: Uuid,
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
}

#[derive(Debug, Clone, Serialize)]
pub struct SignUpData {
    pub id: Uuid,
    pub nickname: String,
    pub privilege: String,
    pub profile_picture: Option<Uuid>,
    pub access_token: String,
    pub refresh_token: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InviteNewUserData {
    pub jwt: String,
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
    pub profile_picture: Uuid,
}

#[derive(Debug, Clone, Serialize)]
pub struct FriendsListData {
    pub cursor: String,
    pub pages: Vec<FriendEntry>,
}

// ---- Direct messages --------------------------------------------------------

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
    pub profile_picture: Uuid,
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