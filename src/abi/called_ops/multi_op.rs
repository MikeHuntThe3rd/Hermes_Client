use diesel::SqliteConnection;
use tokio::sync::Mutex;

use crate::{abi::{Params, abi_types::{SignUpData, SignUpParams}}, responses::{envelope::ResponseEnvelope, errors::InternalError}};

pub async fn setup(conn: &Mutex<SqliteConnection>) -> Result<ResponseEnvelope<()>, InternalError> {
    let conn = conn.lock().await;
    return Ok(ResponseEnvelope {
        success: false,
        msg: String::new(),
        data: None,
    });
}

pub async fn signup(conn: &Mutex<SqliteConnection>, prms: Params<SignUpParams>) -> Result<ResponseEnvelope<SignUpData>, InternalError> {
    let conn = conn.lock().await;
    return Ok(ResponseEnvelope {
        success: false,
        msg: String::new(),
        data: None,
    });
}
