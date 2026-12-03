#![allow(warnings)]

use core::alloc;
use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::LazyLock;
#[cfg(not(target_arch = "wasm32"))]
use tokio::runtime::Runtime;

#[cfg(not(target_arch = "wasm32"))]
pub static TRT: LazyLock<Runtime> =
    LazyLock::new(|| Runtime::new().expect("the tokio runtime must run on native"));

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
