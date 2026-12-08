use tokio::sync::mpsc;

use crate::{
    abi::called_ops::multi_op::initialize, responses::errors::InternalError, types::YamlObject,
};

pub async fn router(mut receiver: mpsc::Receiver<(u64, String)>) {
    while let Some(input) = receiver.recv().await {}
}

pub async fn route(input: String) -> Result<String, String> {
    let input_obj: YamlObject =
        serde_saphyr::from_str(&input).map_err(|_| InternalError::ConversionError)?;

    return match input_obj.FunctionName.as_str() {
        "Initialize" => InternalError::FnNotFound.into(),
        "Shutdown" => InternalError::FnNotFound.into(),
        _ => InternalError::FnNotFound.into(),
    };
}
