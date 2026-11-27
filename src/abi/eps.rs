use crate::{responses::errors::InternalError, types::YamlObject};

pub fn router(input: String) -> Result<String, String> {
    let input_obj: YamlObject =
        serde_saphyr::from_str(&input).map_err(|_| InternalError::ConversionError)?;

    return match input_obj.FunctionName {
        _ => InternalError::FnNotFound.into(),
    };
}
