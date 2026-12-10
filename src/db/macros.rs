// @generated automatically by Diesel CLI.

diesel::table! {
    channels (id) {
        id -> Text,
        guild_id -> Text,
        name -> Text,
        category -> Text,
    }
}

diesel::table! {
    dm_invites (id) {
        id -> Text,
        dm_id -> Text,
        recipient -> Text,
    }
}

diesel::table! {
    dm_messages (id) {
        id -> Nullable<Integer>,
        dm_id -> Text,
        message -> Nullable<Text>,
        user_id -> Nullable<Text>,
    }
}

diesel::table! {
    dms (id) {
        id -> Text,
        user_a -> Nullable<Text>,
        user_b -> Nullable<Text>,
    }
}

diesel::table! {
    guild_invites (id) {
        id -> Text,
        guild_id -> Text,
        recipient -> Text,
        rank -> Text,
    }
}

diesel::table! {
    guild_members (guild_id, member_id) {
        guild_id -> Text,
        member_id -> Text,
        rank -> Text,
    }
}

diesel::table! {
    guild_messages (id) {
        id -> Nullable<Integer>,
        channel_id -> Text,
        message -> Nullable<Text>,
        user_id -> Nullable<Text>,
    }
}

diesel::table! {
    guilds (id) {
        id -> Text,
        name -> Text,
        gp -> Nullable<Text>,
    }
}

diesel::table! {
    relations (relating_user, related_user) {
        relating_user -> Text,
        related_user -> Text,
        state -> Text,
    }
}

diesel::table! {
    users (id) {
        id -> Text,
        nickname -> Text,
        pfp -> Nullable<Text>,
    }
}

diesel::joinable!(channels -> guilds (guild_id));
diesel::joinable!(dm_invites -> dms (dm_id));
diesel::joinable!(dm_invites -> users (recipient));
diesel::joinable!(dm_messages -> dms (dm_id));
diesel::joinable!(dm_messages -> users (user_id));
diesel::joinable!(guild_invites -> guilds (guild_id));
diesel::joinable!(guild_invites -> users (recipient));
diesel::joinable!(guild_members -> guilds (guild_id));
diesel::joinable!(guild_members -> users (member_id));
diesel::joinable!(guild_messages -> channels (channel_id));
diesel::joinable!(guild_messages -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    channels,
    dm_invites,
    dm_messages,
    dms,
    guild_invites,
    guild_members,
    guild_messages,
    guilds,
    relations,
    users,
);
