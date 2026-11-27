use crate::responses::envelope::ResponseEnvelope;

pub enum InternalError {
    FnNotFound,
    ConversionError,
}

impl<K> From<InternalError> for Result<K, String> {
    fn from(value: InternalError) -> Self {
        Err(value.into())
    }
}

impl From<InternalError> for String {
    fn from(value: InternalError) -> Self {
        let mut resp_obj: ResponseEnvelope<()> = ResponseEnvelope {
            success: false,
            msg: String::new(),
            data: None,
        };

        match value {
            InternalError::FnNotFound => {
                resp_obj.msg = String::from("no such function found");
            }
            InternalError::ConversionError => {
                resp_obj.msg = String::from("an error occured during data conversion");
            }
        }

        let resp_str = if let Some(resp) = serde_json::to_string(&resp_obj).ok() {
            resp
        } else {
            String::from("serialization faliure")
        };

        return resp_str;
    }
}
