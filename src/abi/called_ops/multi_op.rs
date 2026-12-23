use base64::Engine;
use diesel::{
    ExpressionMethods, RunQueryDsl,
    query_dsl::methods::{FilterDsl, SelectDsl},
};
use ed25519_dalek::SigningKey;
use http::{Method, StatusCode};
use openmls::{
    credentials::{Credential, CredentialType, CredentialWithKey},
    group::{GroupId, MlsGroup, MlsGroupCreateConfig, MlsGroupCreateConfigBuilder},
    key_packages::{KeyPackage, KeyPackageIn},
    prelude::{
        DeserializeBytes,
        tls_codec::{Deserialize, Serialize},
    },
    versions::ProtocolVersion,
};
use openmls_traits::OpenMlsProvider;
use reqwest::{Request, Url};
use uuid::Uuid;

use crate::{
    abi::{
        Params,
        abi_types::{CreateDirectMessageParams, SignUpData, SignUpParams},
        called_ops::parse_response,
    },
    db::macros::users,
    external_types::{
        CreateDevice, DeviceCredential, GroupMemberElement, KeyPkgClaimInput,
        KeyPkgsClaimElementResp, NewGroupInput, SignupCred, UserTokenObj,
    },
    https_client::RequestBuilder,
    mls::crypto::PublicED25519Wrapper,
    responses::{
        envelope::{OK_ENVELOPE, ResponseEnvelope},
        errors::InternalError::{self},
    },
    types::{B64, SELF_USER, SQLITE_CONNECTION, State},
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

    SELF_USER.set(crate::types::SelfUser {
        user_id: user_data.user_data.id,
        device_id: device_data.device_id,
        nickname: user_data.user_data.nickname.clone(),
        private_key,
    });

    let result = SignUpData {
        id: user_data.user_data.id,
        nickname: user_data.user_data.nickname,
        privilege: user_data.user_data.prv.into(),
        profile_picture: None,
        access_token: user_data.token_data.access_tkn,
        refresh_token: user_data.token_data.refresh_tkn,
    };

    return Ok(ResponseEnvelope {
        success: false,
        msg: String::new(),
        data: Some(result),
    });
}

pub async fn create_dm(
    mut state: State,
    as_jwt: String,
    ds_jwt: String,
    params: Params<CreateDirectMessageParams>,
) -> Result<ResponseEnvelope<()>, InternalError> {
    let slf = SELF_USER.get().ok_or(InternalError::SelfNotFound)?;
    let signing_key = SigningKey::from_bytes(&slf.private_key);
    let signer = PublicED25519Wrapper(signing_key.clone());

    let key_pkg_request =
        RequestBuilder::new(Method::POST, format!("{}/keypackages/claim", state.ds_url))?
            .bearer(ds_jwt)
            .set_body(KeyPkgClaimInput {
                user_id: params.memberId,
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
        memeber_hints: vec![GroupMemberElement {
            user_id: slf.user_id,
            device_id: slf.device_id,
        }],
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

    return OK_ENVELOPE;
}
