use openmls::prelude::OpenMlsRand;

use crate::responses::errors::InternalError;

pub struct MlsRand {}

impl MlsRand {
    fn new() -> Self {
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
