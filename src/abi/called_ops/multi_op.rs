use crate::responses::{envelope::ResponseEnvelope, errors::InternalError};

pub async fn initialize() -> Result<ResponseEnvelope<()>, InternalError> {
    return Ok(ResponseEnvelope {
        success: false,
        msg: String::new(),
        data: None,
    });
}
