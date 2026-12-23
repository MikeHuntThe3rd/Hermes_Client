#![allow(warnings)]

use dashmap::DashMap;
use diesel::{Connection, SqliteConnection};
use diesel_migrations::{EmbeddedMigrations, embed_migrations};
use uuid::Uuid;
use std::sync::{Arc, LazyLock};
use tokio::sync::{Mutex, OnceCell};

use crate::{
    https_client::RLClient,
    mls::provider::{self, MlsProvider},
};

use crate::{
    https_client::RLClient,
    mls::provider::{self, MlsProvider},
};

pub static GLOBAL_STORE: LazyLock<DashMap<u64, String>> = LazyLock::new(|| DashMap::new());

pub static SQLITE_CONNECTION: LazyLock<Mutex<SqliteConnection>> = LazyLock::new(|| {
    Mutex::new(SqliteConnection::establish("file:prod.db").expect("database connection must exist"))
});

pub static SELF_USER: OnceCell<SelfUser> = OnceCell::const_new();

pub static B64: base64::engine::general_purpose::GeneralPurpose =
    base64::engine::general_purpose::URL_SAFE_NO_PAD;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub type Conn = Mutex<SqliteConnection>;

pub type State = Arc<StateData>;

#[repr(C)]
pub struct InternalStringBuffer {
    pub ptr: *mut u8,
    pub len: usize,
}

pub struct RawResponse {
    pub status: http::StatusCode,
    pub headers: http::HeaderMap,
    pub body: Option<bytes::Bytes>,
}

pub struct StateData {
    pub https_client: Mutex<RLClient>,
    pub mls_provider: MlsProvider,
    pub as_url: String,
    pub ds_url: String,
}

pub struct SelfUser {
  pub user_id: Uuid,
  pub device_id: Uuid,
  pub nickname: String,
  pub private_key: [u8; 32],
}
