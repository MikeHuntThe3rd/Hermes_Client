use core::error;
use std::fmt::Display;

use crate::responses::envelope::ResponseEnvelope;

#[derive(Debug)]
pub enum InternalError {
    FnNotFound,
    BodyNotFound,
    SelfNotFound,
    MlsGroupInfoNotFound,
    SelfAlreadyExists,
    ResultNotFound,
    ConversionError,
    ReqwestReceiveError,
    ReqwestSendError,
    ReqwestPollingTimeout,
    ReqwestInputBufferFull,
    ReqwestResponseNotFound,
    SqliteExecuteError,
    RandomNumberGenerationFaliure,
    KeyPackageGenerationFaliure,
    MlsGroupCreationFaliure,
    FaliureResponse,
    RandomnessFaliure,
    KeyPackageValidationFaliure,
    InitializationFaliure,
    MlsGroupMergeFaliure,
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
            InternalError::KeyPackageGenerationFaliure => {
                resp_obj.msg = String::from("generating key package failed");
            }
            InternalError::SelfNotFound => {
                resp_obj.msg = String::from("self couldnt be found");
            }
            InternalError::MlsGroupCreationFaliure => {
                resp_obj.msg = String::from("mls group creation failed internally");
            }
            InternalError::FaliureResponse => {
                resp_obj.msg = String::from("a request resulted in a faliure");
            }
            InternalError::SelfAlreadyExists => {
                resp_obj.msg =
                    String::from("only one device is allowed to log in / sign up on this device");
            }
            InternalError::BodyNotFound => {
                resp_obj.msg = String::from("no body was found but is expected");
            }
            InternalError::RandomnessFaliure => {
                resp_obj.msg = String::from("random number generation falied internally");
            }
            InternalError::KeyPackageValidationFaliure => {
                resp_obj.msg = String::from("a keypackage falied validation");
            }
            InternalError::MlsGroupInfoNotFound => {
                resp_obj.msg = String::from("group info couldn't be found");
            }
            InternalError::InitializationFaliure => {
                resp_obj.msg = String::from("self user failed to initialize");
            }
            InternalError::MlsGroupMergeFaliure => {
                resp_obj.msg = String::from("an mls group failed to merge a pending commit");
            }
        }

        return resp_obj.into();
    }
}
