use serde::{Deserialize, Serialize};

use crate::responses::errors::InternalError;

#[derive(Serialize, Deserialize)]
pub struct ResponseEnvelope<T>
where
    T: Serialize,
{
    pub success: bool,
    pub msg: String,
    pub data: Option<T>,
}

pub const OK_ENVELOPE: Result<ResponseEnvelope<()>, InternalError> = Ok(ResponseEnvelope {
    success: true,
    msg: String::new(),
    data: None,
});

impl<T> From<ResponseEnvelope<T>> for String
where
    T: Serialize,
{
    fn from(value: ResponseEnvelope<T>) -> Self {
        let serialized_value = serde_json::to_string(&value);
        match serialized_value {
            Ok(k) => {
                return k;
            }
            Err(_) => {
                return String::from(
                    r#"{
                      "success": false,
                      "msg": "envelope failed to serialize",
                      "data": null,
                    }"#,
                );
            }
        }
    }
}
