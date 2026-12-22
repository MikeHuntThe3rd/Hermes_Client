use crate::{mls::crypto::PublicED25519Wrapper, responses::errors::InternalError, types::State};
use ed25519_dalek::SigningKey;
use openmls::{
    credentials::{Credential, CredentialType, CredentialWithKey},
    key_packages::{KeyPackage, KeyPackageBundle},
};
use openmls_traits::types::Ciphersuite;

pub fn generate_key_pkg(
    state: State,
    private_key: SigningKey,
    certificate: Vec<u8>,
) -> Result<KeyPackageBundle, InternalError> {
    let pkg = KeyPackage::builder()
        .build(
            Ciphersuite::MLS_128_DHKEMX25519_CHACHA20POLY1305_SHA256_Ed25519,
            &state.mls_provider,
            &PublicED25519Wrapper(private_key.clone()),
            CredentialWithKey {
                credential: Credential::new(CredentialType::X509, certificate),
                signature_key: private_key.verifying_key().to_bytes().to_vec().into(),
            },
        )
        .map_err(|_| InternalError::KeyPackageGenerationFaliure)?;

    return Ok(pkg);
}
