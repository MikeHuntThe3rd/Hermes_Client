use openmls_traits::OpenMlsProvider;

use crate::{
    mls::{crypto::MlsCrypto, rand::MlsRand, storage::MlsStorage},
    types::Conn,
};

pub struct MlsProvider {
    rng: MlsRand,
    crypto: MlsCrypto,
    storage: MlsStorage,
}

impl MlsProvider {
    pub fn new(conn: &'static Conn) -> Self {
        return MlsProvider {
            rng: MlsRand::new(),
            crypto: MlsCrypto::new(),
            storage: MlsStorage::new(conn),
        };
    }
}

impl OpenMlsProvider for MlsProvider {
    type RandProvider = MlsRand;
    type CryptoProvider = MlsCrypto;
    type StorageProvider = MlsStorage;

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
