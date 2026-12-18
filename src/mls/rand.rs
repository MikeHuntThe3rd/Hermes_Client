use std::convert::Infallible;

use openmls::prelude::OpenMlsRand;
use rand_chacha::ChaCha20Rng;
use rand_core::{Rng, SeedableRng, TryCryptoRng, TryRng};

use crate::responses::errors::InternalError;

pub struct MlsRand;

impl MlsRand {
    pub fn new() -> Self {
        return MlsRand {};
    }
}

impl OpenMlsRand for MlsRand {
    type Error = InternalError;

    fn random_array<const N: usize>(&self) -> Result<[u8; N], Self::Error> {
        let mut dest = [0u8; N];
        getrandom::fill(&mut dest).map_err(|_| InternalError::RandomNumberGenerationFaliure)?;
        return Ok(dest);
    }

    fn random_vec(&self, len: usize) -> Result<Vec<u8>, Self::Error> {
        let mut dest = vec![0u8; len];
        getrandom::fill(&mut dest).map_err(|_| InternalError::RandomNumberGenerationFaliure)?;
        return Ok(dest);
    }
}

pub struct RngCrypto {
    rng: ChaCha20Rng,
}

impl RngCrypto {
    pub fn new() -> Result<Self, InternalError> {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).map_err(|_| InternalError::RandomNumberGenerationFaliure)?;

        let rng = ChaCha20Rng::from_seed(seed);
        return Ok(RngCrypto { rng });
    }
}

impl TryRng for RngCrypto {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        return Ok(self.rng.next_u32());
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        return Ok(self.rng.next_u64());
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
        self.rng.fill_bytes(dst);
        return Ok(());
    }
}

impl TryCryptoRng for RngCrypto {}
