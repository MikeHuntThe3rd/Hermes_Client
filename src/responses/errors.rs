use core::error;
use std::fmt::Display;

use crate::responses::envelope::ResponseEnvelope;

#[derive(Debug)]
pub enum InternalError {
    FnNotFound,
    ResultNotFound,
    ConversionError,
    ReqwestReceiveError,
    ReqwestSendError,
    ReqwestPollingTimeout,
    ReqwestInputBufferFull,
    ReqwestResponseNotFound,
    SqliteExecuteError,
    RandomNumberGenerationFaliure,
}

impl<K> From<InternalError> for Result<K, String> {
    fn from(value: InternalError) -> Self {
        Err(value.into())
    }
}

impl Display for InternalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

impl error::Error for InternalError {}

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

            InternalError::ReqwestSendError => {
                resp_obj.msg =
                    String::from("an error occured during reqwest's https send operation");
            }
            InternalError::ReqwestReceiveError => {
                resp_obj.msg =
                    String::from("an error occured during reqwest's https receive operation");
            }
            InternalError::ReqwestResponseNotFound => {
                resp_obj.msg = String::from("a provied key wasnt found in the response store");
            }
            InternalError::ReqwestInputBufferFull => {
                resp_obj.msg = String::from(
                    "sending the https request faild because the input buffer of the client is full",
                );
            }
            InternalError::ReqwestPollingTimeout => {
                resp_obj.msg = String::from("polling the output buffer timed out");
            }
            InternalError::ResultNotFound => {
                resp_obj.msg = String::from("there was no result found for this key");
            }
            InternalError::SqliteExecuteError => {
                resp_obj.msg = String::from("sqlite failed to execute an internal query");
            }
            InternalError::RandomNumberGenerationFaliure => {
                resp_obj.msg = String::from("random numnber generation failed");
            }
        }

        return resp_obj.into();
    }
}
