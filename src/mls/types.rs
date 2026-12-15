#![allow(warnings)]
use crate::db::macros::*;
use diesel::{prelude::Insertable, sql_types::Text, types::Enum};
use serde::Serialize;

#[derive(Debug, Enum)]
#[diesel(sql_type = Text)]
pub enum DataType {
    join_group_config,
    tree,
    interim_transcript_hash,
    context,
    confirmation_tag,
    group_state,
    message_secrets,
    resumption_psk_store,
    own_leaf_index,
    use_ratchet_tree_extension,
    group_epoch_secrets,
    application_export_tree,
}

#[derive(Insertable)]
#[diesel(table_name = openmls_group_data)]
pub struct NewGroupData<'a> {
    pub provider_version: i32,
    pub group_id: &'a [u8],
    pub data_type: &'a DataType,
    pub group_data: &'a [u8],
}

#[derive(Insertable)]
#[diesel(table_name = openmls_encryption_keys)]
pub struct NewEncryptionKey<'a> {
    pub provider_version: i32,
    pub public_key: &'a [u8],
    pub key_pair: &'a [u8],
}

#[derive(Insertable)]
#[diesel(table_name = openmls_epoch_keys_pairs)]
pub struct NewEpochKeyPairs<'a> {
    pub provider_version: i32,
    pub group_id: &'a [u8],
    pub epoch_id: &'a [u8],
    pub leaf_index: i32,
    pub key_pairs: &'a [u8],
}

#[derive(Insertable)]
#[diesel(table_name = openmls_key_packages)]
pub struct NewKeyPackage<'a> {
    pub provider_version: i32,
    pub key_package_ref: &'a [u8],
    pub key_package: &'a [u8],
}

#[derive(Insertable)]
#[diesel(table_name = openmls_own_leaf_nodes)]
pub struct NewOwnLeafNode<'a> {
    pub provider_version: i32,
    pub group_id: &'a [u8],
    pub leaf_node: &'a [u8],
}

#[derive(Insertable)]
#[diesel(table_name = openmls_proposals)]
pub struct NewProposal<'a> {
    pub provider_version: i32,
    pub group_id: &'a [u8],
    pub proposal_ref: &'a [u8],
    pub proposal: &'a [u8],
}

#[derive(Insertable)]
#[diesel(table_name = openmls_psks)]
pub struct NewPsk<'a> {
    pub provider_version: i32,
    pub psk_id: &'a [u8],
    pub psk_bundle: &'a [u8],
}

#[derive(Insertable)]
#[diesel(table_name = openmls_signature_keys)]
pub struct NewSignatureKey<'a> {
    pub provider_version: i32,
    pub public_key: &'a [u8],
    pub signature_key: &'a [u8],
}
