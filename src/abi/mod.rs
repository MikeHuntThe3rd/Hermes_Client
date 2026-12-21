mod called_ops;
mod mls_ops;
mod abi_types;
pub mod eps;
pub mod routing;

use serde::Deserialize;
use crate::responses::errors::InternalError;


#[derive(Deserialize)]
pub struct Yaml
{
    pub FunctionName: String,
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

impl<'de, T> TryFrom<&'de Yaml> for Params<T>
where T: Deserialize<'de>
{
    type Error = InternalError;

    fn try_from(value: &'de Yaml) -> Result<Self, Self::Error> {
        let prms: T = serde_json::from_str(value.Params.as_str()).map_err(|_| InternalError::ConversionError)?;
        return Ok(Params(prms));
    }
}