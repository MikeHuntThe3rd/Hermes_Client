use std::sync::Arc;
use tokio::sync::mpsc;

use crate::{
    abi::called_ops::multi_op::setup,
    responses::{errors::InternalError, to_string_result},
    types::{Conn, YamlObject},
};

pub async fn router(mut receiver: mpsc::Receiver<(u64, String)>, sqlite_conn: Arc<Conn>) {
    while let Some(input) = receiver.recv().await {
        let _result = route(input.1, sqlite_conn.clone()).await;
    }
}

pub async fn route(input: String, sqlite_conn: Arc<Conn>) -> Result<String, String> {
    let input_obj: YamlObject =
        serde_saphyr::from_str(&input).map_err(|_| InternalError::ConversionError)?;

    return match input_obj.FunctionName.as_str() {
        "Setup" => to_string_result(setup(&sqlite_conn).await),
        "Shutdown" => InternalError::FnNotFound.into(),
        _ => InternalError::FnNotFound.into(),
    };
}
