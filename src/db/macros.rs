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
    openmls_encryption_keys (public_key) {
        provider_version -> Integer,
        public_key -> Nullable<Binary>,
        key_pair -> Binary,
    }
}

diesel::table! {
    openmls_epoch_keys_pairs (group_id, epoch_id, leaf_index) {
        provider_version -> Integer,
        group_id -> Binary,
        epoch_id -> Binary,
        leaf_index -> Integer,
        key_pairs -> Binary,
    }
}

diesel::table! {
    openmls_group_data (group_id, data_type) {
        provider_version -> Integer,
        group_id -> Binary,
        data_type -> Text,
        group_data -> Binary,
    }
}

diesel::table! {
    openmls_key_packages (key_package_ref) {
        provider_version -> Integer,
        key_package_ref -> Nullable<Binary>,
        key_package -> Binary,
    }
}

diesel::table! {
    openmls_own_leaf_nodes (id) {
        provider_version -> Integer,
        id -> Nullable<Integer>,
        group_id -> Binary,
        leaf_node -> Binary,
    }
}

diesel::table! {
    openmls_proposals (group_id, proposal_ref) {
        provider_version -> Integer,
        group_id -> Binary,
        proposal_ref -> Binary,
        proposal -> Binary,
    }
}

diesel::table! {
    openmls_psks (psk_id) {
        provider_version -> Integer,
        psk_id -> Nullable<Binary>,
        psk_bundle -> Binary,
    }
}

diesel::table! {
    openmls_signature_keys (public_key) {
        provider_version -> Integer,
        public_key -> Nullable<Binary>,
        signature_key -> Binary,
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
    openmls_encryption_keys,
    openmls_epoch_keys_pairs,
    openmls_group_data,
    openmls_key_packages,
    openmls_own_leaf_nodes,
    openmls_proposals,
    openmls_psks,
    openmls_signature_keys,
    relations,
    users,
);
