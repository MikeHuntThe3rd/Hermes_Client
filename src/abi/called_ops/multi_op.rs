use std::{collections::HashSet, ops::Deref, str::FromStr, vec};

use base64::Engine;
use diesel::{
    ExpressionMethods, RunQueryDsl,
    query_dsl::methods::{FilterDsl, SelectDsl},
};
use ed25519_dalek::SigningKey;
use http::{Method, StatusCode};
use openmls::{
    credentials::{Credential, CredentialType, CredentialWithKey},
    group::{GroupId, MlsGroup, MlsGroupCreateConfigBuilder},
    key_packages::KeyPackageIn,
    prelude::tls_codec::{Deserialize, Serialize},
    versions::ProtocolVersion,
};
use openmls_traits::OpenMlsProvider;
use uuid::Uuid;

use crate::{
    abi::{
        Params,
        abi_types::{
            CreateDirectMessageData, CreateDirectMessageParams, DsTokenData, DsTokenParams,
            LoginData, LoginParams, RefreshParams, SignUpData, SignUpParams,
        },
        called_ops::parse_response,
    },
    db::macros::{dms, users},
    external_types::{
        CommitInput, CreateDevice, DeviceCredential, Devices, DsCreds, KeyPkgClaimInput,
        KeyPkgsClaimElementResp, LoginCred, NewGroupInput, SignupCred, TokenPair, UserTokenObj,
        WelcomeElement,
    },
    https_client::RequestBuilder,
    mls::crypto::PublicED25519Wrapper,
    responses::{
        envelope::{OK_ENVELOPE, ResponseEnvelope},
        errors::InternalError::{self},
    },
    types::{B64, SELF_USER, SQLITE_CONNECTION, SelfUser, State},
};

pub async fn setup() -> Result<ResponseEnvelope<()>, InternalError> {
    let _conn = SQLITE_CONNECTION.lock().await;
    return OK_ENVELOPE;
}

pub async fn signup(
    state: State,
    params: &Params<SignUpParams>,
) -> Result<ResponseEnvelope<SignUpData>, InternalError> {
    if SELF_USER.initialized() {
        return Err(InternalError::SelfAlreadyExists);
    }

    let body = SignupCred {
        nickname: params.nickname.clone(),
        username: params.username.clone(),
        password: params.password.clone(),
    };

    let user_request =
        RequestBuilder::<SignupCred>::new(Method::POST, format!("{}/auth/sign_up", state.as_url))?
            .bearer(params.key.clone())
            .set_body(body)
            .build()?;

    let user_response = state.https_client.lock().await.exec(user_request).await?;
    let user_data: UserTokenObj = parse_response(StatusCode::OK, user_response)?;

    let mut private_key = [0u8; 32];
    getrandom::fill(&mut private_key).map_err(|_| InternalError::RandomNumberGenerationFaliure)?;
    let signing_key = SigningKey::from_bytes(&private_key);

    let device_request =
        RequestBuilder::<CreateDevice>::new(Method::POST, format!("{}/devices", state.as_url))?
            .bearer(user_data.token_data.access_tkn.clone())
            .set_body(CreateDevice {
                public_key: B64.encode(signing_key.verifying_key().as_bytes()),
                device_name: String::from("placeholder name"),
            })
            .build()?;

    let device_response = state.https_client.lock().await.exec(device_request).await?;
    //TODO: use the credential from this later
    let device_data: DeviceCredential = parse_response(StatusCode::CREATED, device_response)?;

    diesel::insert_into(users::table)
        .values((
            users::user_id.eq(user_data.user_data.id.to_string()),
            users::device_id.eq(device_data.device_id.to_string()),
            users::nickname.eq(user_data.user_data.nickname.clone()),
        ))
        .execute(&mut *SQLITE_CONNECTION.lock().await)
        .map_err(|_| InternalError::SqliteExecuteError)?;

    SELF_USER
        .set(SelfUser {
            user_id: user_data.user_data.id,
            device_id: device_data.device_id,
            nickname: user_data.user_data.nickname.clone(),
            private_key,
            certificate: B64
                .decode(device_data.credential.clone())
                .map_err(|_| InternalError::ConversionError)?,
        })
        .map_err(|_| InternalError::InitializationFaliure)?;
    let result = SignUpData {
        id: user_data.user_data.id,
        nickname: user_data.user_data.nickname,
        privilege: user_data.user_data.prv.into(),
        profile_picture: None,
        access_token: user_data.token_data.access_tkn,
        refresh_token: user_data.token_data.refresh_tkn,
        private_key: B64.encode(private_key),
        certificate: device_data.credential,
    };

    return Ok(ResponseEnvelope {
        success: false,
        msg: String::new(),
        data: Some(result),
    });
}

pub async fn refresh(
    state: State,
    params: &Params<RefreshParams>,
) -> Result<ResponseEnvelope<TokenPair>, InternalError> {
    let refresh_request = RequestBuilder::<RefreshParams>::new(
        Method::POST,
        format!("{}/auth/refresh", state.as_url),
    )?
    .set_body(params.deref().clone())
    .build()?;
    let refresh_response = state
        .https_client
        .lock()
        .await
        .exec(refresh_request)
        .await?;
    let refresh_data: TokenPair = parse_response(StatusCode::OK, refresh_response)?;

    return Ok(ResponseEnvelope {
        success: true,
        msg: String::new(),
        data: Some(refresh_data),
    });
}

pub async fn mint_ds_token(
    state: State,
    params: &Params<DsTokenParams>,
) -> Result<ResponseEnvelope<DsTokenData>, InternalError> {
    let ds_token_request =
        RequestBuilder::<DsCreds>::new(Method::POST, format!("{}/auth/ds-token", state.as_url))?
            .bearer(params.access.clone())
            .set_body(DsCreds {
                ds_id: params.ds_id,
                device_id: params.device_id,
            })
            .build()?;
    let ds_token_response = state
        .https_client
        .lock()
        .await
        .exec(ds_token_request)
        .await?;
    let ds_token_data: DsTokenData = parse_response(StatusCode::OK, ds_token_response)?;

    return Ok(ResponseEnvelope {
        success: true,
        msg: String::new(),
        data: Some(ds_token_data),
    });
}
pub async fn login(
    state: State,
    params: &Params<LoginParams>,
) -> Result<ResponseEnvelope<LoginData>, InternalError> {
    if SELF_USER.initialized() {
        return Err(InternalError::SelfAlreadyExists);
    }

    let body = LoginCred {
        username: params.username.clone(),
        password: params.password.clone(),
    };

    let user_request =
        RequestBuilder::<LoginCred>::new(Method::POST, format!("{}/auth/login", state.as_url))?
            .set_body(body)
            .build()?;

    let user_response = state.https_client.lock().await.exec(user_request).await?;
    let user_data: UserTokenObj = parse_response(StatusCode::OK, user_response)?;

    let parsed_private_key: [u8; 32] = B64
        .decode(params.private_key.deref())
        .map_err(|_| InternalError::ConversionError)?
        .try_into()
        .map_err(|_| InternalError::ConversionError)?;

    let signing_key = SigningKey::from_bytes(&parsed_private_key);

    let users_devices_request =
        RequestBuilder::<()>::new(Method::GET, format!("{}/device/all", state.as_url))?
            .bearer(user_data.token_data.access_tkn.clone())
            .build()?;

    let user_devices_response = state
        .https_client
        .lock()
        .await
        .exec(users_devices_request)
        .await?;
    let user_devices: Vec<Devices> = parse_response(StatusCode::OK, user_devices_response)?;

    let local_devices_vec = users::table
        .select(users::device_id)
        .filter(users::user_id.eq(user_data.user_data.id.to_string()))
        .load::<String>(&mut *SQLITE_CONNECTION.lock().await)
        .map_err(|_| InternalError::SqliteExecuteError)?;

    let remote_devices: HashSet<String> = user_devices
        .into_iter()
        .map(|d| d.device_id.to_string())
        .collect();
    let local_devices: HashSet<String> = local_devices_vec.into_iter().map(|d| d).collect();

    let same_devices: Vec<&String> = remote_devices.intersection(&local_devices).collect();

    let (device_id, cert) = if let Some(same_device) = same_devices.into_iter().next() {
        (
            Uuid::from_str(same_device).map_err(|_| InternalError::ConversionError)?,
            None,
        )
    } else {
        let device_request =
            RequestBuilder::<CreateDevice>::new(Method::POST, format!("{}/devices", state.as_url))?
                .bearer(user_data.token_data.access_tkn.clone())
                .set_body(CreateDevice {
                    public_key: B64.encode(signing_key.verifying_key().as_bytes()),
                    device_name: String::from("placeholder name"),
                })
                .build()?;

        let device_response = state.https_client.lock().await.exec(device_request).await?;
        let device_data: DeviceCredential = parse_response(StatusCode::CREATED, device_response)?;

        (device_data.device_id, Some(device_data.credential))
    };

    let certificate = if let Some(crt) = cert {
        crt
    } else {
        params.certificate.clone()
    };

    SELF_USER
        .set(SelfUser {
            user_id: user_data.user_data.id,
            device_id: device_id,
            nickname: user_data.user_data.nickname.clone(),
            private_key: parsed_private_key,
            certificate: B64
                .decode(params.certificate.deref())
                .map_err(|_| InternalError::ConversionError)?,
        })
        .map_err(|_| InternalError::BodyNotFound)?;

    let result = LoginData {
        id: user_data.user_data.id,
        nickname: user_data.user_data.nickname,
        privilege: user_data.user_data.prv.into(),
        profile_picture: None,
        access_token: user_data.token_data.access_tkn,
        refresh_token: user_data.token_data.refresh_tkn,
        certificate,
    };

    return Ok(ResponseEnvelope {
        success: false,
        msg: String::new(),
        data: Some(result),
    });
}

pub async fn create_dm(
    state: State,
    as_jwt: String,
    ds_jwt: String,
    params: Params<CreateDirectMessageParams>,
) -> Result<ResponseEnvelope<CreateDirectMessageData>, InternalError> {
    let slf = SELF_USER.get().ok_or(InternalError::SelfNotFound)?;
    let signing_key = SigningKey::from_bytes(&slf.private_key);
    let signer = PublicED25519Wrapper(signing_key.clone());

    let key_pkg_request =
        RequestBuilder::new(Method::POST, format!("{}/keypackages/claim", state.ds_url))?
            .bearer(ds_jwt.clone())
            .set_body(KeyPkgClaimInput {
                user_id: params.member_id,
            })
            .build()?;

    let key_pkg_id = state
        .https_client
        .lock()
        .await
        .send(key_pkg_request)
        .await?;

    let id = Uuid::new_v4();
    let group_config = MlsGroupCreateConfigBuilder::default()
        .use_ratchet_tree_extension(true)
        .build();
    let mut group = MlsGroup::new_with_group_id(
        &state.mls_provider,
        &signer,
        &group_config,
        GroupId::from_slice(id.as_bytes()),
        CredentialWithKey {
            credential: Credential::new(CredentialType::X509, Vec::new()),
            signature_key: signing_key.verifying_key().to_bytes().to_vec().into(),
        },
    )
    .map_err(|_| InternalError::MlsGroupCreationFaliure)?;

    let new_group_info = group
        .export_group_info(state.mls_provider.crypto(), &signer, true)
        .map_err(|_| InternalError::ConversionError)?
        .tls_serialize_detached()
        .map_err(|_| InternalError::ConversionError)?;

    let body = NewGroupInput {
        id: id,
        group_info: B64.encode(new_group_info),
    };

    let group_create_request = RequestBuilder::<NewGroupInput>::new(
        Method::POST,
        format!("{} + /groups", state.ds_url.clone()),
    )?
    .bearer(as_jwt)
    .set_body(body)
    .build()?;

    let group_create_response = state
        .https_client
        .lock()
        .await
        .exec(group_create_request)
        .await?;

    if group_create_response.status != StatusCode::CREATED {
        return Err(InternalError::FnNotFound);
    }

    let key_pkg_data: KeyPkgsClaimElementResp = parse_response(
        StatusCode::OK,
        state.https_client.lock().await.recv(key_pkg_id).await?,
    )?;

    let key_pkg_bytes = B64
        .decode(key_pkg_data.key_package)
        .map_err(|_| InternalError::ConversionError)?;

    let key_pkg_input = KeyPackageIn::tls_deserialize_exact(key_pkg_bytes)
        .map_err(|_| InternalError::ConversionError)?;

    let key_pkg = key_pkg_input
        .validate(state.mls_provider.crypto(), ProtocolVersion::Mls10)
        .map_err(|_| InternalError::KeyPackageGenerationFaliure)?;

    let (commit, welcome, post_commit_info) = group
        .add_members(
            &state.mls_provider,
            &PublicED25519Wrapper(signing_key),
            &[key_pkg],
        )
        .map_err(|_| InternalError::BodyNotFound)?;

    let commit_body = CommitInput {
        epoch: group.epoch().as_u64() as i64,
        commit: B64.encode(
            commit
                .to_bytes()
                .map_err(|_| InternalError::ConversionError)?,
        ),
        group_info: B64.encode(
            post_commit_info
                .ok_or(InternalError::MlsGroupInfoNotFound)?
                .tls_serialize_detached()
                .map_err(|_| InternalError::ConversionError)?,
        ),
        welcomes: vec![WelcomeElement {
            recipient_user: params.member_id,
            recipient_device: None,
            welcome: B64.encode(
                welcome
                    .to_bytes()
                    .map_err(|_| InternalError::ConversionError)?,
            ),
        }],
    };

    let commit_request = RequestBuilder::<CommitInput>::new(
        Method::POST,
        format!("{}/groups/{}/commits", state.as_url, id),
    )?
    .bearer(ds_jwt)
    .set_body(commit_body)
    .build()?;
    let commit_response = state.https_client.lock().await.exec(commit_request).await?;
    if commit_response.status != StatusCode::CREATED {
        return Err(InternalError::FaliureResponse);
    }

    group
        .merge_pending_commit(&state.mls_provider)
        .map_err(|_| InternalError::MlsGroupMergeFaliure)?;

    diesel::insert_into(dms::table)
        .values(dms::user_a.eq(slf.user_id.to_string()))
        .execute(&mut *SQLITE_CONNECTION.lock().await)
        .map_err(|_| InternalError::SqliteExecuteError)?;

    let result = CreateDirectMessageData { group_id: id };
    return Ok(ResponseEnvelope {
        success: true,
        msg: String::new(),
        data: Some(result),
    });
}
