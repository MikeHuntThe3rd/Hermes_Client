use std::sync::Arc;
use tokio::sync::mpsc;

use crate::{
    abi::{Params, Yaml, called_ops::multi_op::{setup, signup}}, responses::{errors::InternalError, to_string_result}, types::{Conn, GLOBAL_STORE, State},
};

pub async fn router(mut receiver: mpsc::Receiver<(u64, String)>, state: Arc<State>) {
    while let Some(input) = receiver.recv().await {
        let result = route(input.1, state.clone()).await;

        match result {
            Ok(k) => GLOBAL_STORE.insert(input.0, k),
            Err(e) => GLOBAL_STORE.insert(input.0, e),
        };
    }
}

pub async fn route(input: String, state: Arc<State>) -> Result<String, String> {
    let input_obj: Yaml = input.try_into()?;

    return match input_obj.FunctionName.as_str() {
        "Setup" => to_string_result(setup(&state.sqlite_conn).await),
        "Signup" => to_string_result(signup(&state.sqlite_conn, Params::try_from(&input_obj)?).await),
        "Shutdown" => InternalError::FnNotFound.into(),
        _ => InternalError::FnNotFound.into(),
    };
}