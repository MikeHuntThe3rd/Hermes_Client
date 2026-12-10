use diesel::SqliteConnection;
use tokio::sync::Mutex;

use crate::responses::{envelope::ResponseEnvelope, errors::InternalError};

pub async fn setup(conn: &Mutex<SqliteConnection>) -> Result<ResponseEnvelope<()>, InternalError> {
    let guard = conn.lock().await;
    return Ok(ResponseEnvelope {
        success: false,
        msg: String::new(),
        data: None,
    });
}
