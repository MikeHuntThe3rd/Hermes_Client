use crate::{
    abi::{
        Params,
        abi_types::{SignUpData, SignUpParams},
    },
    responses::{envelope::ResponseEnvelope, errors::InternalError},
    types::{SQLITE_CONNECTION, State},
};

pub async fn setup() -> Result<ResponseEnvelope<()>, InternalError> {
    let _conn = SQLITE_CONNECTION.lock().await;
    return Ok(ResponseEnvelope {
        success: false,
        msg: String::new(),
        data: None,
    });
}

pub async fn signup(
    state: State,
    prms: Params<SignUpParams>,
) -> Result<ResponseEnvelope<SignUpData>, InternalError> {
    return Ok(ResponseEnvelope {
        success: false,
        msg: String::new(),
        data: None,
    });
}
