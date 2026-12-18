use std::ops::DerefMut;

use diesel::{
    ExpressionMethods, OptionalExtension, RunQueryDsl, insert_into,
    query_dsl::methods::{FilterDsl, SelectDsl},
};
use openmls_traits::storage::StorageProvider;

use crate::{mls::types::DataType, responses::errors::InternalError, types::Conn};

macro_rules! to_bytes {
    ($v:expr) => {
        serde_json::to_vec($v)
            .map_err(|_| InternalError::ConversionError)?
            .as_slice()
    };
}

macro_rules! from_bytes {
    ($v:expr) => {
        serde_json::from_slice(&$v).map_err(|_| InternalError::ConversionError)
    };
}

macro_rules! generic_insert {
    ($self:expr, $target:ident, { $($col:ident => $val:expr),+ $(,)?}) => {{
        use crate::db::macros::$target;

        insert_into($target::table)
            .values(($target::provider_version.eq(VERSION as i32),
                    $($target::$col.eq($val)),+))
            .execute($self.connection.blocking_lock().deref_mut())
            .map_err(|_| InternalError::SqliteExecuteError)?;
        Ok(())
    }};
}

macro_rules! group_data_insert {
    ($self:expr, $enum:expr, { $($col:ident => $val:expr),+ $(,)?}) => {{
        use crate::db::macros::openmls_group_data;

        insert_into(openmls_group_data::table)
            .values((openmls_group_data::provider_version.eq(VERSION as i32),
                    openmls_group_data::data_type.eq($enum),
                    $(openmls_group_data::$col.eq(to_bytes!($val))),+))
            .execute($self.connection.blocking_lock().deref_mut())
            .map_err(|_| InternalError::SqliteExecuteError)?;
        Ok(())
    }};
}

macro_rules! generic_select {
    ($self:expr, $target:ident, $col:ident, $rt:ty, { $($filter:ident => $fval:expr),+ }) => {{
        use crate::db::macros::$target;

        let data = $target::table
            .select($target::$col)
            $(.filter($target::$filter.eq($fval)))+
            .load::<Vec<u8>>($self.connection.blocking_lock().deref_mut())
            .map_err(|_| InternalError::SqliteExecuteError)?;

        let result = data
            .into_iter()
            .map(|val| {
                serde_json::from_slice(&val).map_err(|_| InternalError::ConversionError)
            })
            .collect::<Result<Vec<$rt>, InternalError>>()?;

        return Ok(result);
    }};
}

macro_rules! group_data_select {
    ($self:expr, $gid:expr, $data_type:expr) => {{
        use crate::db::macros::openmls_group_data;

        let result = openmls_group_data::table
            .select(openmls_group_data::group_data)
            .filter(openmls_group_data::group_id.eq(to_bytes!($gid)))
            .filter(openmls_group_data::data_type.eq($data_type))
            .first::<Vec<u8>>($self.connection.blocking_lock().deref_mut())
            .optional()
            .map_err(|_| InternalError::SqliteExecuteError)?;

        return match result {
            Some(s) => Ok(Some(from_bytes!(s)?)),
            None => Ok(None),
        };
    }};
}

macro_rules! generic_delete {
    ($self:expr, $target:ident, { $($col:ident => $val:expr),+ $(,)?}) => {{
        use crate::db::macros::$target;

        diesel::delete(
            $target::table
                $(.filter($target::$col.eq($val)))+
        )
        .execute($self.connection.blocking_lock().deref_mut())
        .map_err(|_| InternalError::SqliteExecuteError)?;

        Ok(())
    }};
}

pub struct MlsStorage<'c> {
    connection: &'c Conn,
}

impl<'c> MlsStorage<'c> {
    pub fn new(conn: &Conn) -> MlsStorage<'_> {
        return MlsStorage { connection: conn };
    }
}

impl<'c, const VERSION: u16> StorageProvider<VERSION> for MlsStorage<'c> {
    type Error = InternalError;

    fn write_mls_join_config<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        MlsGroupJoinConfig: openmls_traits::storage::traits::MlsGroupJoinConfig<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        config: &MlsGroupJoinConfig,
    ) -> Result<(), Self::Error> {
        group_data_insert!(self, DataType::join_group_config, {
            group_id => group_id,
            group_data => config
        })
    }

    fn append_own_leaf_node<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        LeafNode: openmls_traits::storage::traits::LeafNode<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        leaf_node: &LeafNode,
    ) -> Result<(), Self::Error> {
        generic_insert!(self, openmls_own_leaf_nodes, {
            group_id => to_bytes!(group_id),
            leaf_node => to_bytes!(leaf_node)
        })
    }

    fn queue_proposal<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        ProposalRef: openmls_traits::storage::traits::ProposalRef<VERSION>,
        QueuedProposal: openmls_traits::storage::traits::QueuedProposal<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        proposal_ref: &ProposalRef,
        proposal: &QueuedProposal,
    ) -> Result<(), Self::Error> {
        generic_insert!(self, openmls_proposals, {
            group_id => to_bytes!(group_id),
            proposal_ref => to_bytes!(proposal_ref),
            proposal => to_bytes!(proposal)
        })
    }

    fn write_tree<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        TreeSync: openmls_traits::storage::traits::TreeSync<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        tree: &TreeSync,
    ) -> Result<(), Self::Error> {
        group_data_insert!(self, DataType::tree, {
            group_id => group_id,
            group_data => tree
        })
    }

    fn write_interim_transcript_hash<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        InterimTranscriptHash: openmls_traits::storage::traits::InterimTranscriptHash<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        interim_transcript_hash: &InterimTranscriptHash,
    ) -> Result<(), Self::Error> {
        group_data_insert!(self, DataType::interim_transcript_hash, {
            group_id => group_id,
            group_data => interim_transcript_hash
        })
    }

    fn write_context<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        GroupContext: openmls_traits::storage::traits::GroupContext<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        group_context: &GroupContext,
    ) -> Result<(), Self::Error> {
        group_data_insert!(self, DataType::context, {
            group_id => group_id,
            group_data => group_context
        })
    }

    fn write_confirmation_tag<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        ConfirmationTag: openmls_traits::storage::traits::ConfirmationTag<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        confirmation_tag: &ConfirmationTag,
    ) -> Result<(), Self::Error> {
        group_data_insert!(self, DataType::confirmation_tag, {
            group_id => group_id,
            group_data => confirmation_tag
        })
    }

    fn write_group_state<
        GroupState: openmls_traits::storage::traits::GroupState<VERSION>,
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        group_state: &GroupState,
    ) -> Result<(), Self::Error> {
        group_data_insert!(self, DataType::group_state, {
            group_id => group_id,
            group_data => group_state
        })
    }

    fn write_message_secrets<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        MessageSecrets: openmls_traits::storage::traits::MessageSecrets<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        message_secrets: &MessageSecrets,
    ) -> Result<(), Self::Error> {
        group_data_insert!(self, DataType::message_secrets, {
            group_id => group_id,
            group_data => message_secrets
        })
    }

    fn write_resumption_psk_store<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        ResumptionPskStore: openmls_traits::storage::traits::ResumptionPskStore<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        resumption_psk_store: &ResumptionPskStore,
    ) -> Result<(), Self::Error> {
        group_data_insert!(self, DataType::resumption_psk_store, {
            group_id => group_id,
            group_data => resumption_psk_store
        })
    }

    fn write_own_leaf_index<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        LeafNodeIndex: openmls_traits::storage::traits::LeafNodeIndex<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        own_leaf_index: &LeafNodeIndex,
    ) -> Result<(), Self::Error> {
        group_data_insert!(self, DataType::own_leaf_index, {
            group_id => group_id,
            group_data => own_leaf_index
        })
    }

    fn write_group_epoch_secrets<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        GroupEpochSecrets: openmls_traits::storage::traits::GroupEpochSecrets<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        group_epoch_secrets: &GroupEpochSecrets,
    ) -> Result<(), Self::Error> {
        group_data_insert!(self, DataType::group_epoch_secrets, {
            group_id => group_id,
            group_data => group_epoch_secrets
        })
    }

    fn write_signature_key_pair<
        SignaturePublicKey: openmls_traits::storage::traits::SignaturePublicKey<VERSION>,
        SignatureKeyPair: openmls_traits::storage::traits::SignatureKeyPair<VERSION>,
    >(
        &self,
        public_key: &SignaturePublicKey,
        signature_key_pair: &SignatureKeyPair,
    ) -> Result<(), Self::Error> {
        generic_insert!(self, openmls_signature_keys, {
            public_key => to_bytes!(public_key),
            signature_key => to_bytes!(signature_key_pair)
        })
    }

    fn write_encryption_key_pair<
        EncryptionKey: openmls_traits::storage::traits::EncryptionKey<VERSION>,
        HpkeKeyPair: openmls_traits::storage::traits::HpkeKeyPair<VERSION>,
    >(
        &self,
        public_key: &EncryptionKey,
        key_pair: &HpkeKeyPair,
    ) -> Result<(), Self::Error> {
        generic_insert!(self, openmls_encryption_keys, {
            public_key =>  to_bytes!(public_key),
            key_pair => to_bytes!(key_pair)
        })
    }

    fn write_encryption_epoch_key_pairs<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        EpochKey: openmls_traits::storage::traits::EpochKey<VERSION>,
        HpkeKeyPair: openmls_traits::storage::traits::HpkeKeyPair<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        epoch: &EpochKey,
        leaf_index: u32,
        key_pairs: &[HpkeKeyPair],
    ) -> Result<(), Self::Error> {
        generic_insert!(self, openmls_epoch_keys_pairs, {
            group_id =>  to_bytes!(group_id),
            epoch_id =>  to_bytes!(epoch),
            leaf_index => leaf_index as i32,
            key_pairs => to_bytes!(key_pairs)
        })
    }

    fn write_key_package<
        HashReference: openmls_traits::storage::traits::HashReference<VERSION>,
        KeyPackage: openmls_traits::storage::traits::KeyPackage<VERSION>,
    >(
        &self,
        hash_ref: &HashReference,
        key_package: &KeyPackage,
    ) -> Result<(), Self::Error> {
        generic_insert!(self, openmls_key_packages, {
            key_package_ref => to_bytes!(hash_ref),
            key_package => to_bytes!(key_package)
        })
    }

    fn write_psk<
        PskId: openmls_traits::storage::traits::PskId<VERSION>,
        PskBundle: openmls_traits::storage::traits::PskBundle<VERSION>,
    >(
        &self,
        psk_id: &PskId,
        psk: &PskBundle,
    ) -> Result<(), Self::Error> {
        generic_insert!(self, openmls_psks, {
            psk_id => to_bytes!(psk_id),
            psk_bundle => to_bytes!(psk)
        })
    }

    fn mls_group_join_config<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        MlsGroupJoinConfig: openmls_traits::storage::traits::MlsGroupJoinConfig<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Option<MlsGroupJoinConfig>, Self::Error> {
        group_data_select!(self, group_id, DataType::join_group_config)
    }

    fn own_leaf_nodes<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        LeafNode: openmls_traits::storage::traits::LeafNode<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Vec<LeafNode>, Self::Error> {
        generic_select!(self, openmls_own_leaf_nodes, leaf_node, LeafNode, {
            group_id => to_bytes!(group_id)
        })
    }
    fn queued_proposal_refs<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        ProposalRef: openmls_traits::storage::traits::ProposalRef<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Vec<ProposalRef>, Self::Error> {
        generic_select!(self, openmls_proposals, proposal_ref, ProposalRef, {
            group_id => to_bytes!(group_id)
        })
    }

    fn queued_proposals<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        ProposalRef: openmls_traits::storage::traits::ProposalRef<VERSION>,
        QueuedProposal: openmls_traits::storage::traits::QueuedProposal<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Vec<(ProposalRef, QueuedProposal)>, Self::Error> {
        use crate::db::macros::openmls_proposals;

        let data = openmls_proposals::table
            .select((openmls_proposals::proposal_ref, openmls_proposals::proposal))
            .filter(openmls_proposals::group_id.eq(to_bytes!(group_id)))
            .load::<(Vec<u8>, Vec<u8>)>(self.connection.blocking_lock().deref_mut())
            .map_err(|_| InternalError::SqliteExecuteError)?;

        let result: Vec<(ProposalRef, QueuedProposal)> = data
            .into_iter()
            .map(|val| Ok::<_, InternalError>((from_bytes!(val.0)?, from_bytes!(val.1)?)))
            .collect::<Result<Vec<_>, InternalError>>()?;

        return Ok(result);
    }

    fn tree<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        TreeSync: openmls_traits::storage::traits::TreeSync<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Option<TreeSync>, Self::Error> {
        group_data_select!(self, group_id, DataType::tree)
    }

    fn group_context<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        GroupContext: openmls_traits::storage::traits::GroupContext<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Option<GroupContext>, Self::Error> {
        group_data_select!(self, group_id, DataType::context)
    }

    fn interim_transcript_hash<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        InterimTranscriptHash: openmls_traits::storage::traits::InterimTranscriptHash<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Option<InterimTranscriptHash>, Self::Error> {
        group_data_select!(self, group_id, DataType::interim_transcript_hash)
    }

    fn confirmation_tag<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        ConfirmationTag: openmls_traits::storage::traits::ConfirmationTag<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Option<ConfirmationTag>, Self::Error> {
        group_data_select!(self, group_id, DataType::confirmation_tag)
    }

    fn group_state<
        GroupState: openmls_traits::storage::traits::GroupState<VERSION>,
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Option<GroupState>, Self::Error> {
        group_data_select!(self, group_id, DataType::group_state)
    }

    fn message_secrets<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        MessageSecrets: openmls_traits::storage::traits::MessageSecrets<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Option<MessageSecrets>, Self::Error> {
        group_data_select!(self, group_id, DataType::message_secrets)
    }

    fn resumption_psk_store<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        ResumptionPskStore: openmls_traits::storage::traits::ResumptionPskStore<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Option<ResumptionPskStore>, Self::Error> {
        group_data_select!(self, group_id, DataType::resumption_psk_store)
    }

    fn own_leaf_index<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        LeafNodeIndex: openmls_traits::storage::traits::LeafNodeIndex<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Option<LeafNodeIndex>, Self::Error> {
        group_data_select!(self, group_id, DataType::own_leaf_index)
    }

    fn group_epoch_secrets<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        GroupEpochSecrets: openmls_traits::storage::traits::GroupEpochSecrets<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<Option<GroupEpochSecrets>, Self::Error> {
        group_data_select!(self, group_id, DataType::group_epoch_secrets)
    }

    fn signature_key_pair<
        SignaturePublicKey: openmls_traits::storage::traits::SignaturePublicKey<VERSION>,
        SignatureKeyPair: openmls_traits::storage::traits::SignatureKeyPair<VERSION>,
    >(
        &self,
        public_key: &SignaturePublicKey,
    ) -> Result<Option<SignatureKeyPair>, Self::Error> {
        let result_fn = || {
            generic_select!(self, openmls_signature_keys, signature_key, SignatureKeyPair, {
                public_key => to_bytes!(public_key)
            })
        };

        let result = result_fn()?.into_iter().next();

        return Ok(result);
    }

    fn encryption_key_pair<
        HpkeKeyPair: openmls_traits::storage::traits::HpkeKeyPair<VERSION>,
        EncryptionKey: openmls_traits::storage::traits::EncryptionKey<VERSION>,
    >(
        &self,
        public_key: &EncryptionKey,
    ) -> Result<Option<HpkeKeyPair>, Self::Error> {
        let result_fn = || {
            generic_select!(self, openmls_encryption_keys, key_pair, HpkeKeyPair, {
                public_key => to_bytes!(public_key)
            })
        };

        let result = result_fn()?.into_iter().next();

        return Ok(result);
    }

    fn encryption_epoch_key_pairs<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        EpochKey: openmls_traits::storage::traits::EpochKey<VERSION>,
        HpkeKeyPair: openmls_traits::storage::traits::HpkeKeyPair<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        epoch: &EpochKey,
        leaf_index: u32,
    ) -> Result<Vec<HpkeKeyPair>, Self::Error> {
        generic_select!(self, openmls_epoch_keys_pairs, key_pairs, HpkeKeyPair, {
            group_id => to_bytes!(group_id),
            epoch_id => to_bytes!(epoch),
            leaf_index => leaf_index as i32
        })
    }

    fn key_package<
        KeyPackageRef: openmls_traits::storage::traits::HashReference<VERSION>,
        KeyPackage: openmls_traits::storage::traits::KeyPackage<VERSION>,
    >(
        &self,
        hash_ref: &KeyPackageRef,
    ) -> Result<Option<KeyPackage>, Self::Error> {
        let result_fn = || {
            generic_select!(self, openmls_key_packages, key_package, KeyPackage, {
                key_package_ref => to_bytes!(hash_ref)
            })
        };

        let result = result_fn()?.into_iter().next();

        return Ok(result);
    }

    fn psk<
        PskBundle: openmls_traits::storage::traits::PskBundle<VERSION>,
        PskId: openmls_traits::storage::traits::PskId<VERSION>,
    >(
        &self,
        psk_id: &PskId,
    ) -> Result<Option<PskBundle>, Self::Error> {
        let result_fn = || {
            generic_select!(self, openmls_psks, psk_bundle, PskBundle, {
                psk_id => to_bytes!(psk_id)
            })
        };

        let result = result_fn()?.into_iter().next();

        return Ok(result);
    }

    fn remove_proposal<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        ProposalRef: openmls_traits::storage::traits::ProposalRef<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        proposal_ref: &ProposalRef,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_proposals, {
            group_id => to_bytes!(group_id),
            proposal_ref => to_bytes!(proposal_ref)
        })
    }

    fn delete_own_leaf_nodes<GroupId: openmls_traits::storage::traits::GroupId<VERSION>>(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_own_leaf_nodes, {
            group_id => to_bytes!(group_id)
        })
    }

    fn delete_group_config<GroupId: openmls_traits::storage::traits::GroupId<VERSION>>(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_group_data, {
            group_id => to_bytes!(group_id),
            data_type => DataType::join_group_config
        })
    }

    fn delete_tree<GroupId: openmls_traits::storage::traits::GroupId<VERSION>>(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_group_data, {
            group_id => to_bytes!(group_id),
            data_type => DataType::tree
        })
    }

    fn delete_confirmation_tag<GroupId: openmls_traits::storage::traits::GroupId<VERSION>>(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_group_data, {
            group_id => to_bytes!(group_id),
            data_type => DataType::confirmation_tag
        })
    }

    fn delete_group_state<GroupId: openmls_traits::storage::traits::GroupId<VERSION>>(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_group_data, {
            group_id => to_bytes!(group_id),
            data_type => DataType::group_state
        })
    }

    fn delete_context<GroupId: openmls_traits::storage::traits::GroupId<VERSION>>(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_group_data, {
            group_id => to_bytes!(group_id),
            data_type => DataType::context
        })
    }

    fn delete_interim_transcript_hash<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_group_data, {
            group_id => to_bytes!(group_id),
            data_type => DataType::interim_transcript_hash
        })
    }

    fn delete_message_secrets<GroupId: openmls_traits::storage::traits::GroupId<VERSION>>(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_group_data, {
            group_id => to_bytes!(group_id),
            data_type => DataType::message_secrets
        })
    }

    fn delete_all_resumption_psk_secrets<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_group_data, {
            group_id => to_bytes!(group_id),
            data_type => DataType::resumption_psk_store
        })
    }

    fn delete_own_leaf_index<GroupId: openmls_traits::storage::traits::GroupId<VERSION>>(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_group_data, {
            group_id => to_bytes!(group_id),
            data_type => DataType::own_leaf_index
        })
    }

    fn delete_group_epoch_secrets<GroupId: openmls_traits::storage::traits::GroupId<VERSION>>(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_group_data, {
            group_id => to_bytes!(group_id),
            data_type => DataType::group_epoch_secrets
        })
    }

    fn clear_proposal_queue<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        ProposalRef: openmls_traits::storage::traits::ProposalRef<VERSION>,
    >(
        &self,
        group_id: &GroupId,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_proposals, {
            group_id => to_bytes!(group_id),
        })
    }

    fn delete_signature_key_pair<
        SignaturePublicKey: openmls_traits::storage::traits::SignaturePublicKey<VERSION>,
    >(
        &self,
        public_key: &SignaturePublicKey,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_signature_keys, {
            public_key => to_bytes!(public_key)
        })
    }

    fn delete_encryption_key_pair<
        EncryptionKey: openmls_traits::storage::traits::EncryptionKey<VERSION>,
    >(
        &self,
        public_key: &EncryptionKey,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_encryption_keys, {
            public_key => to_bytes!(public_key)
        })
    }

    fn delete_encryption_epoch_key_pairs<
        GroupId: openmls_traits::storage::traits::GroupId<VERSION>,
        EpochKey: openmls_traits::storage::traits::EpochKey<VERSION>,
    >(
        &self,
        group_id: &GroupId,
        epoch: &EpochKey,
        leaf_index: u32,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_epoch_keys_pairs, {
            group_id => to_bytes!(group_id),
            epoch_id => to_bytes!(epoch),
            leaf_index => leaf_index as i32
        })
    }

    fn delete_key_package<
        KeyPackageRef: openmls_traits::storage::traits::HashReference<VERSION>,
    >(
        &self,
        hash_ref: &KeyPackageRef,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_key_packages, {
            key_package_ref => to_bytes!(hash_ref)
        })
    }

    fn delete_psk<PskKey: openmls_traits::storage::traits::PskId<VERSION>>(
        &self,
        psk_id: &PskKey,
    ) -> Result<(), Self::Error> {
        generic_delete!(self, openmls_psks, {
            psk_id => to_bytes!(psk_id)
        })
    }
}
