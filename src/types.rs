#![allow(warnings)]

use dashmap::DashMap;
use diesel::SqliteConnection;
use diesel_migrations::{EmbeddedMigrations, embed_migrations};
use std::sync::LazyLock;
use tokio::sync::Mutex;

pub static GLOBAL_STORE: LazyLock<DashMap<u64, String>> = LazyLock::new(|| DashMap::new());

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

pub type Conn = Mutex<SqliteConnection>;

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

pub struct State {
    pub sqlite_conn: Conn,
    pub as_url: String,
    pub ds_url: String,
}
