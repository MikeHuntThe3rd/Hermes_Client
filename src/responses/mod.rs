use crate::responses::errors::InternalError;

pub mod envelope;
pub mod errors;

pub fn to_string_result<T, E>(value: Result<T, E>) -> Result<String, String>
where
    T: Into<String>,
    E: Into<String>,
{
    return match value {
        Ok(k) => Ok(k.into()),
        Err(e) => Err(e.into()),
    };
}
