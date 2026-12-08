#![allow(warnings)]

use core::alloc;
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub static GLOBAL_STORE: LazyLock<DashMap<u64, String>> = LazyLock::new(|| DashMap::new());

#[repr(C)]
pub struct InternalStringBuffer {
    pub ptr: *mut u8,
    pub len: usize,
}

#[derive(Deserialize)]
pub struct YamlObject {
    pub FunctionName: String,
    pub Params: String,
}

pub struct RawResponse {
    pub status: http::StatusCode,
    pub headers: http::HeaderMap,
    pub body: Option<bytes::Bytes>,
}
