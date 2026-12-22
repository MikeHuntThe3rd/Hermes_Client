use aead::{Aead, Nonce, Payload};
use chacha20poly1305::ChaCha20Poly1305;
use ed25519_dalek::{Signature, Signer, SigningKey};
use hkdf::Hkdf;
use hmac::{Hmac, KeyInit, Mac};
use hpke::{Deserializable, OpModeR, OpModeS, Serializable};
use openmls::prelude::{
    AeadType, Ciphersuite, CryptoError, ExporterSecret, HashType, HpkeAeadType, HpkeCiphertext,
    HpkeConfig, HpkeKdfType, HpkeKemType, HpkeKeyPair, HpkePrivateKey, OpenMlsCrypto,
    SignatureScheme,
};
use openmls_traits::signatures::SignerError;
use sha2::{Digest, Sha256};

use crate::mls::rand::RngCrypto;

pub struct MlsCrypto;

impl MlsCrypto {
    pub fn new() -> Self {
        return MlsCrypto;
    }
}

impl OpenMlsCrypto for MlsCrypto {
    fn supported_ciphersuites(&self) -> Vec<Ciphersuite> {
        return vec![Ciphersuite::MLS_128_DHKEMX25519_CHACHA20POLY1305_SHA256_Ed25519];
    }

    fn supports(&self, ciphersuite: Ciphersuite) -> Result<(), CryptoError> {
        if ciphersuite == Ciphersuite::MLS_128_DHKEMX25519_CHACHA20POLY1305_SHA256_Ed25519 {
            return Ok(());
        }

        return Err(CryptoError::UnsupportedCiphersuite);
    }

    fn hkdf_extract(
        &self,
        hash_type: HashType,
        salt: &[u8],
        ikm: &[u8],
    ) -> Result<openmls::prelude::SecretVLBytes, CryptoError> {
        if hash_type != HashType::Sha2_256 {
            return Err(CryptoError::UnsupportedHashAlgorithm);
        }

        let prk = Hkdf::<Sha256>::extract(Some(salt), ikm).0.to_vec();

        return Ok(prk.into());
    }

    fn hmac(
        &self,
        hash_type: HashType,
        key: &[u8],
        message: &[u8],
    ) -> Result<openmls::prelude::SecretVLBytes, CryptoError> {
        if hash_type != HashType::Sha2_256 {
            return Err(CryptoError::UnsupportedHashAlgorithm);
        }

        let mut mac =
            Hmac::<Sha256>::new_from_slice(key).map_err(|_| CryptoError::InvalidLength)?;

        mac.update(message);

        return Ok(mac.finalize().into_bytes().0.to_vec().into());
    }

    fn hkdf_expand(
        &self,
        hash_type: HashType,
        prk: &[u8],
        info: &[u8],
        okm_len: usize,
    ) -> Result<openmls::prelude::SecretVLBytes, CryptoError> {
        if hash_type != HashType::Sha2_256 {
            return Err(CryptoError::UnsupportedHashAlgorithm);
        }

        let hkdf = Hkdf::<Sha256>::from_prk(prk).map_err(|_| CryptoError::InvalidLength)?;
        let mut okm_buffer = vec![0u8; okm_len];

        hkdf.expand(info, &mut okm_buffer)
            .map_err(|_| CryptoError::InvalidLength)?;

        return Ok(okm_buffer.into());
    }

    fn hash(&self, hash_type: HashType, data: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if hash_type != HashType::Sha2_256 {
            return Err(CryptoError::UnsupportedHashAlgorithm);
        }

        return Ok(Sha256::digest(data).0.to_vec());
    }

    fn aead_encrypt(
        &self,
        alg: AeadType,
        key: &[u8],
        data: &[u8],
        nonce: &[u8],
        aad: &[u8],
    ) -> Result<Vec<u8>, CryptoError> {
        if alg != AeadType::ChaCha20Poly1305 {
            return Err(CryptoError::UnsupportedAeadAlgorithm);
        }

        let nnc =
            Nonce::<ChaCha20Poly1305>::try_from(nonce).map_err(|_| CryptoError::InvalidLength)?;

        let encrypted_text = ChaCha20Poly1305::new_from_slice(key)
            .map_err(|_| CryptoError::InvalidLength)?
            .encrypt(
                &nnc,
                Payload {
                    msg: data,
                    aad: aad,
                },
            )
            .map_err(|_| CryptoError::InvalidLength)?;

        return Ok(encrypted_text);
    }

    fn aead_decrypt(
        &self,
        alg: AeadType,
        key: &[u8],
        ct_tag: &[u8],
        nonce: &[u8],
        aad: &[u8],
    ) -> Result<Vec<u8>, CryptoError> {
        if alg != AeadType::ChaCha20Poly1305 {
            return Err(CryptoError::UnsupportedAeadAlgorithm);
        }

        let nnc =
            Nonce::<ChaCha20Poly1305>::try_from(nonce).map_err(|_| CryptoError::InvalidLength)?;

        let decrypted_text = ChaCha20Poly1305::new_from_slice(key)
            .map_err(|_| CryptoError::InvalidLength)?
            .decrypt(
                &nnc,
                Payload {
                    msg: ct_tag,
                    aad: aad,
                },
            )
            .map_err(|_| CryptoError::AeadDecryptionError)?;

        return Ok(decrypted_text);
    }

    fn signature_key_gen(
        &self,
        alg: openmls::prelude::SignatureScheme,
    ) -> Result<(Vec<u8>, Vec<u8>), CryptoError> {
        if alg != SignatureScheme::ED25519 {
            return Err(CryptoError::UnsupportedSignatureScheme);
        }

        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).map_err(|_| CryptoError::InsufficientRandomness)?;

        let sk = SigningKey::from_bytes(&seed);
        let private = sk.to_bytes().to_vec();
        let public = sk.verifying_key().to_bytes().to_vec();

        return Ok((private, public));
    }

    fn verify_signature(
        &self,
        alg: SignatureScheme,
        data: &[u8],
        pk: &[u8],
        signature: &[u8],
    ) -> Result<(), CryptoError> {
        if alg != SignatureScheme::ED25519 {
            return Err(CryptoError::UnsupportedSignatureScheme);
        }

        let sk = SigningKey::try_from(pk).map_err(|_| CryptoError::InvalidLength)?;
        let sig =
            Signature::from_slice(signature).map_err(|_| CryptoError::SignatureEncodingError)?;

        sk.verify_strict(data, &sig)
            .map_err(|_| CryptoError::InvalidSignature)?;

        return Ok(());
    }

    fn sign(&self, alg: SignatureScheme, data: &[u8], key: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if alg != SignatureScheme::ED25519 {
            return Err(CryptoError::UnsupportedSignatureScheme);
        }

        let sk = SigningKey::try_from(key).map_err(|_| CryptoError::InvalidLength)?;

        let sig = sk
            .try_sign(data)
            .map_err(|_| CryptoError::CryptoLibraryError)?;

        return Ok(sig.to_bytes().to_vec());
    }

    fn hpke_seal(
        &self,
        config: HpkeConfig,
        pk_r: &[u8],
        info: &[u8],
        aad: &[u8],
        ptxt: &[u8],
    ) -> Result<HpkeCiphertext, CryptoError> {
        if config.0 != HpkeKemType::DhKem25519 {
            return Err(CryptoError::CryptoLibraryError);
        }

        if config.1 != HpkeKdfType::HkdfSha256 {
            return Err(CryptoError::CryptoLibraryError);
        }

        if config.2 != HpkeAeadType::ChaCha20Poly1305 {
            return Err(CryptoError::UnsupportedAeadAlgorithm);
        }

        let mut rng = RngCrypto::new().map_err(|_| CryptoError::CryptoLibraryError)?;
        let pk_recipient = <hpke::kem::X25519HkdfSha256 as hpke::Kem>::PublicKey::from_bytes(pk_r)
            .map_err(|_| CryptoError::InvalidLength)?;

        let (enc_key, ciphertext) = hpke::single_shot_seal_with_rng::<
            hpke::aead::ChaCha20Poly1305,
            hpke::kdf::HkdfSha256,
            hpke::kem::X25519HkdfSha256,
        >(
            &hpke::OpModeS::Base,
            &pk_recipient,
            info,
            ptxt,
            aad,
            &mut rng,
        )
        .map_err(|_| CryptoError::CryptoLibraryError)?;

        return Ok(HpkeCiphertext {
            kem_output: enc_key.to_bytes().to_vec().into(),
            ciphertext: ciphertext.into(),
        });
    }

    fn hpke_open(
        &self,
        config: HpkeConfig,
        input: &HpkeCiphertext,
        sk_r: &[u8],
        info: &[u8],
        aad: &[u8],
    ) -> Result<Vec<u8>, CryptoError> {
        if config.0 != HpkeKemType::DhKem25519 {
            return Err(CryptoError::CryptoLibraryError);
        }

        if config.1 != HpkeKdfType::HkdfSha256 {
            return Err(CryptoError::CryptoLibraryError);
        }

        if config.2 != HpkeAeadType::ChaCha20Poly1305 {
            return Err(CryptoError::UnsupportedAeadAlgorithm);
        }

        let sk = <hpke::kem::X25519HkdfSha256 as hpke::Kem>::PrivateKey::from_bytes(sk_r)
            .map_err(|_| CryptoError::InvalidLength)?;
        let ek = <hpke::kem::X25519HkdfSha256 as hpke::Kem>::EncappedKey::from_bytes(
            input.kem_output.as_slice(),
        )
        .map_err(|_| CryptoError::InvalidLength)?;

        let plaintext = hpke::single_shot_open::<
            hpke::aead::ChaCha20Poly1305,
            hpke::kdf::HkdfSha256,
            hpke::kem::X25519HkdfSha256,
        >(
            &OpModeR::Base,
            &sk,
            &ek,
            info,
            input.ciphertext.as_slice(),
            aad,
        )
        .map_err(|_| CryptoError::CryptoLibraryError)?;

        return Ok(plaintext);
    }

    fn hpke_setup_sender_and_export(
        &self,
        config: HpkeConfig,
        pk_r: &[u8],
        info: &[u8],
        exporter_context: &[u8],
        exporter_length: usize,
    ) -> Result<(openmls::prelude::KemOutput, ExporterSecret), CryptoError> {
        if config.0 != HpkeKemType::DhKem25519 {
            return Err(CryptoError::CryptoLibraryError);
        }

        if config.1 != HpkeKdfType::HkdfSha256 {
            return Err(CryptoError::CryptoLibraryError);
        }

        if config.2 != HpkeAeadType::ChaCha20Poly1305 {
            return Err(CryptoError::UnsupportedAeadAlgorithm);
        }

        let mut rng = RngCrypto::new().map_err(|_| CryptoError::CryptoLibraryError)?;
        let pk_recipient = <hpke::kem::X25519HkdfSha256 as hpke::Kem>::PublicKey::from_bytes(pk_r)
            .map_err(|_| CryptoError::InvalidLength)?;

        let (encapped_key, aead) = hpke::setup_sender_with_rng::<
            hpke::aead::ChaCha20Poly1305,
            hpke::kdf::HkdfSha256,
            hpke::kem::X25519HkdfSha256,
        >(&OpModeS::Base, &pk_recipient, info, &mut rng)
        .map_err(|_| CryptoError::CryptoLibraryError)?;

        let mut secret_buffer = vec![0u8; exporter_length];
        aead.export(exporter_context, &mut secret_buffer)
            .map_err(|_| CryptoError::CryptoLibraryError)?;

        return Ok((
            encapped_key.to_bytes().to_vec(),
            ExporterSecret::from(secret_buffer),
        ));
    }

    fn hpke_setup_receiver_and_export(
        &self,
        config: HpkeConfig,
        enc: &[u8],
        sk_r: &[u8],
        info: &[u8],
        exporter_context: &[u8],
        exporter_length: usize,
    ) -> Result<ExporterSecret, CryptoError> {
        if config.0 != HpkeKemType::DhKem25519 {
            return Err(CryptoError::CryptoLibraryError);
        }

        if config.1 != HpkeKdfType::HkdfSha256 {
            return Err(CryptoError::CryptoLibraryError);
        }

        if config.2 != HpkeAeadType::ChaCha20Poly1305 {
            return Err(CryptoError::UnsupportedAeadAlgorithm);
        }

        let ek = <hpke::kem::X25519HkdfSha256 as hpke::Kem>::EncappedKey::from_bytes(enc)
            .map_err(|_| CryptoError::InvalidLength)?;
        let sk = <hpke::kem::X25519HkdfSha256 as hpke::Kem>::PrivateKey::from_bytes(sk_r)
            .map_err(|_| CryptoError::InvalidLength)?;

        let aead = hpke::setup_receiver::<
            hpke::aead::ChaCha20Poly1305,
            hpke::kdf::HkdfSha256,
            hpke::kem::X25519HkdfSha256,
        >(&OpModeR::Base, &sk, &ek, info)
        .map_err(|_| CryptoError::CryptoLibraryError)?;

        let mut secret_buffer = vec![0u8; exporter_length];
        aead.export(exporter_context, &mut secret_buffer)
            .map_err(|_| CryptoError::CryptoLibraryError)?;

        return Ok(ExporterSecret::from(secret_buffer));
    }

    fn derive_hpke_keypair(
        &self,
        config: HpkeConfig,
        ikm: &[u8],
    ) -> Result<HpkeKeyPair, CryptoError> {
        if config.0 != HpkeKemType::DhKem25519 {
            return Err(CryptoError::CryptoLibraryError);
        }

        if config.1 != HpkeKdfType::HkdfSha256 {
            return Err(CryptoError::CryptoLibraryError);
        }

        if config.2 != HpkeAeadType::ChaCha20Poly1305 {
            return Err(CryptoError::UnsupportedAeadAlgorithm);
        }

        let (private, public) = <hpke::kem::X25519HkdfSha256 as hpke::Kem>::derive_keypair(ikm);

        return Ok(HpkeKeyPair {
            private: HpkePrivateKey::from(private.to_bytes().to_vec()),
            public: public.to_bytes().to_vec(),
        });
    }
}

pub struct PublicED25519Wrapper(pub SigningKey);

impl openmls_traits::signatures::Signer for PublicED25519Wrapper {
    fn signature_scheme(&self) -> SignatureScheme {
        return SignatureScheme::ED25519;
    }

    fn sign(&self, payload: &[u8]) -> Result<Vec<u8>, SignerError> {
        return Ok(self
            .0
            .try_sign(payload)
            .map_err(|_| SignerError::SigningError)?
            .to_bytes()
            .to_vec());
    }
}
