use std::str::FromStr;

use base64::Engine;
use diesel::{
    ExpressionMethods, IntoSql, RunQueryDsl,
    query_dsl::methods::{FilterDsl, SelectDsl},
};
use ed25519_dalek::SigningKey;
use http::{HeaderValue, Method, StatusCode, header::AUTHORIZATION};
use openmls::{
    credentials::{Credential, CredentialType, CredentialWithKey},
    group::{GroupId, MlsGroup, MlsGroupCreateConfig},
    prelude::tls_codec::Serialize,
};
use openmls_traits::OpenMlsProvider;
use reqwest::{Request, Url};
use uuid::Uuid;

use crate::{
    abi::{
        Params,
        abi_types::{SignUpData, SignUpParams},
    },
    db::macros::users,
    external_types::{GroupMemberElement, NewGroupInput, SignupCred, UserTokenObj},
    mls::crypto::PublicED25519Wrapper,
    responses::{
        envelope::{OK_ENVELOPE, ResponseEnvelope},
        errors::InternalError,
    },
    types::{B64, SQLITE_CONNECTION, State},
};

pub async fn setup() -> Result<ResponseEnvelope<()>, InternalError> {
    let _conn = SQLITE_CONNECTION.lock().await;
    return OK_ENVELOPE;
}

pub async fn signup(
    state: State,
    prms: &Params<SignUpParams>,
) -> Result<ResponseEnvelope<SignUpData>, InternalError> {
    let user_data = users::table
        .select(users::private_key)
        .filter(users::private_key.is_not_null())
        .first::<Option<Vec<u8>>>(&mut *SQLITE_CONNECTION.lock().await);

    if user_data.is_ok() {
        return Err(InternalError::SelfAlreadyExists);
    }

    let url = Url::from_str(format!("{}{}", state.as_url.as_str(), "/auth/sign_up").as_str())
        .map_err(|_| InternalError::ConversionError)?;
    let bearer = format!("Bearer {}", prms.key);

    let mut request = Request::new(Method::POST, url);

    request.headers_mut().insert(
        AUTHORIZATION,
        HeaderValue::from_str(&bearer).map_err(|_| InternalError::ConversionError)?,
    );

    let body = SignupCred {
        nickname: prms.nickname.clone(),
        username: prms.username.clone(),
        password: prms.password.clone(),
    };

    *request.body_mut() = Some(
        serde_json::to_string(&body)
            .map_err(|_| InternalError::ConversionError)?
            .into(),
    );

    let response = state.https_client.lock().await.exec(request).await?;

    if response.status != StatusCode::OK {
        return Err(InternalError::AsOperationFaliure);
    }
    let data: UserTokenObj =
        serde_json::from_slice(response.body.ok_or(InternalError::BodyNotFound)?.as_ref())
            .map_err(|_| InternalError::ConversionError)?;

    let result = SignUpData {
        id: data.user_data.id,
        nickname: data.user_data.nickname.clone(),
        privilege: data.user_data.prv.into(),
        profile_picture: None,
        access_token: data.token_data.access_tkn,
        refresh_token: data.token_data.refresh_tkn,
    };
    let mut private_key = [0u8; 32];
    getrandom::fill(&mut private_key).map_err(|_| InternalError::RandomNumberGenerationFaliure)?;

    diesel::insert_into(users::table)
        .values((
            users::user_id.eq(data.user_data.id.to_string()),
            users::device_id.eq(Uuid::new_v4().to_string()),
            users::nickname.eq(data.user_data.nickname),
            users::private_key.eq(private_key),
        ))
        .execute(&mut *SQLITE_CONNECTION.lock().await)
        .map_err(|_| InternalError::SqliteExecuteError)?;

    return Ok(ResponseEnvelope {
        success: false,
        msg: String::new(),
        data: Some(result),
    });
}

pub async fn create_dm(mut state: State) -> Result<ResponseEnvelope<()>, InternalError> {
    let user_data = users::table
        .select((users::user_id, users::device_id, users::private_key))
        .filter(users::private_key.is_not_null())
        .first::<(String, String, Option<Vec<u8>>)>(&mut *SQLITE_CONNECTION.lock().await)
        .map_err(|_| InternalError::SelfNotFound)?;

    let private_key: [u8; 32] = user_data
        .2
        .ok_or(InternalError::ConversionError)?
        .try_into()
        .map_err(|_| InternalError::ConversionError)?;

    let signing_key = SigningKey::from_bytes(&private_key);
    let signer = PublicED25519Wrapper(signing_key.clone());

    let id = Uuid::new_v4();
    let group = MlsGroup::new_with_group_id(
        &state.mls_provider,
        &signer,
        &MlsGroupCreateConfig::default(),
        GroupId::from_slice(id.as_bytes()),
        CredentialWithKey {
            credential: Credential::new(CredentialType::X509, Vec::new()),
            signature_key: signing_key.verifying_key().to_bytes().to_vec().into(),
        },
    )
    .map_err(|_| InternalError::MlsGroupCreationFaliure)?;

    let info = group
        .export_group_info(state.mls_provider.crypto(), &signer, true)
        .map_err(|_| InternalError::ConversionError)?
        .tls_serialize_detached()
        .map_err(|_| InternalError::ConversionError)?;

    let mut request = Request::new(
        Method::POST,
        Url::from_str(&(state.ds_url.clone() + "/groups"))
            .map_err(|_| InternalError::ConversionError)?,
    );

    let body = NewGroupInput {
        id: id,
        group_info: B64.encode(info),
        memeber_hints: vec![GroupMemberElement {
            user_id: Uuid::from_str(user_data.0.as_str())
                .map_err(|_| InternalError::ConversionError)?,
            device_id: Uuid::from_str(user_data.1.as_str())
                .map_err(|_| InternalError::ConversionError)?,
        }],
    };

    *request.body_mut() = Some(
        serde_json::to_string(&body)
            .map_err(|_| InternalError::ConversionError)?
            .into(),
    );

    let response = state.https_client.lock().await.exec(request).await?;

    if response.status != StatusCode::CREATED {
        return Err(InternalError::FnNotFound);
    }

    return OK_ENVELOPE;
}
