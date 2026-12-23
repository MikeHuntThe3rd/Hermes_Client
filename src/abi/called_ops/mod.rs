use http::StatusCode;
use serde::de::DeserializeOwned;

use crate::{responses::errors::InternalError, types::RawResponse};

pub mod multi_op;

fn parse_response<T: DeserializeOwned>(
    success_status: StatusCode,
    response: RawResponse,
) -> Result<T, InternalError> {
    if success_status != response.status {
        return Err(InternalError::FaliureResponse);
    }

    let result: T = serde_json::from_slice(response.body.ok_or(InternalError::BodyNotFound)?.as_ref())
        .map_err(|_| InternalError::ConversionError)?;
    return Ok(result);
}
