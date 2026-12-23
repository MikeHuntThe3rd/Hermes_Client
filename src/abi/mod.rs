mod called_ops;
mod mls_ops;
mod abi_types;
pub mod eps;
pub mod routing;

use std::ops::Deref;

use serde::{Deserialize, de::DeserializeOwned};
use crate::responses::errors::InternalError;


#[derive(Deserialize)]
pub struct Yaml
{
    pub FunctionName: String,
    pub Access: Option<String>,
    pub Params: String,
}

impl TryFrom<String> for Yaml {
    type Error = InternalError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        return Ok(serde_saphyr::from_str(&value).map_err(|_| InternalError::ConversionError)?);
    }
}

#[derive(Deserialize)]
pub struct Params<T>(pub T);

impl<T> Deref for Params<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        return &self.0;
    }
}

impl<T> TryFrom<Yaml> for Params<T>
where T: DeserializeOwned
{
    type Error = InternalError;

    fn try_from(value: Yaml) -> Result<Self, Self::Error> {
        let prms: T = serde_json::from_str(value.Params.as_str()).map_err(|_| InternalError::ConversionError)?;
        return Ok(Params(prms));
    }
}