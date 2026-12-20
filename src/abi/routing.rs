use std::sync::Arc;
use tokio::sync::mpsc;

use crate::{
    abi::{Params, Yaml, abi_types::SignUpParams, called_ops::multi_op::{setup, signup}}, responses::{errors::InternalError, to_string_result}, types::{Conn, GLOBAL_STORE},
};

pub async fn router(mut receiver: mpsc::Receiver<(u64, String)>, sqlite_conn: Arc<Conn>) {
    while let Some(input) = receiver.recv().await {
        let result = route(input.1, sqlite_conn.clone()).await;

        match result {
            Ok(k) => GLOBAL_STORE.insert(input.0, k),
            Err(e) => GLOBAL_STORE.insert(input.0, e),
        };
    }
}

async fn route(input: String, sqlite_conn: Arc<Conn>) -> Result<String, String> {
    let input_obj: Yaml = input.try_into()?;

    return match input_obj.FunctionName.as_str() {
        "Setup" => to_string_result(setup(&sqlite_conn).await),
        "Signup" => to_string_result(signup(&sqlite_conn, Params::try_from(&input_obj)?).await),
        "Shutdown" => InternalError::FnNotFound.into(),
        _ => InternalError::FnNotFound.into(),
    };
}