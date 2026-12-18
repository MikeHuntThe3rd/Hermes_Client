use openmls_traits::OpenMlsProvider;

use crate::{
    mls::{crypto::MlsCrypto, rand::MlsRand, storage::MlsStorage},
    types::Conn,
};

pub struct MlsProvider<'c> {
    rng: MlsRand,
    crypto: MlsCrypto,
    storage: MlsStorage<'c>,
}

impl<'c> MlsProvider<'c> {
    pub fn new(conn: &'c Conn) -> Self {
        return MlsProvider {
            rng: MlsRand::new(),
            crypto: MlsCrypto::new(),
            storage: MlsStorage::new(conn),
        };
    }
}

impl<'c> OpenMlsProvider for MlsProvider<'c> {
    type RandProvider = MlsRand;
    type CryptoProvider = MlsCrypto;
    type StorageProvider = MlsStorage<'c>;

    fn rand(&self) -> &Self::RandProvider {
        return &self.rng;
    }

    fn crypto(&self) -> &Self::CryptoProvider {
        return &self.crypto;
    }

    fn storage(&self) -> &Self::StorageProvider {
        return &self.storage;
    }
}
