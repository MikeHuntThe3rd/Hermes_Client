#![allow(warnings)]

use core::alloc;

use serde::{Deserialize, Serialize};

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
