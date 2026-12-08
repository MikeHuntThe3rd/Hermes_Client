use getrandom::u64;
use tokio::sync::mpsc;

use crate::{
    abi::routing::router,
    async_runtime::{CALL_SENDER, spawn},
    responses::errors::InternalError,
    types::{GLOBAL_STORE, InternalStringBuffer},
};
use core::slice;
use std::panic::catch_unwind;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn init() -> u64 {
    let (sender, receiver) = mpsc::channel::<(u64, String)>(1000);

    spawn(router(receiver));

    match CALL_SENDER.set(sender) {
        Err(_) => {
            return 0;
        }
        _ => {}
    }

    return 1;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn submit_call(input_ptr: *const u8, input_len: usize) -> u64 {
    let input = catch_unwind(|| {
        let bytes = if input_ptr.is_null() {
            &[][..]
        } else {
            unsafe { slice::from_raw_parts(input_ptr, input_len) }
        };

        String::from_utf8_lossy(bytes).to_string()
    });

    let result = match input {
        Ok(inp) => {
            let random_number = match u64() {
                Ok(u) => u,
                _ => {
                    return 0u64;
                }
            };

            if random_number == 0 {
                return random_number;
            }

            let sender = match CALL_SENDER.get() {
                Some(sndr) => sndr,
                None => return 0,
            };

            let output = match sender.try_send((random_number, inp)) {
                Err(e) => return 0,
                _ => {}
            };

            1
        }
        Err(_) => 0u64,
    };

    return result;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn poll(id: u64) -> u64 {
    if GLOBAL_STORE.contains_key(&id) {
        return id;
    }
    return 0;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn take(id: u64) -> InternalStringBuffer {
    let result_data = match GLOBAL_STORE.remove(&id) {
        Some(item) => item.1,
        None => InternalError::ResultNotFound.into(),
    };

    let result = Box::new(result_data);
    let len = result.len();
    let bytes = Box::into_raw(result);

    return InternalStringBuffer {
        ptr: bytes as *mut u8,
        len: len,
    };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_buffer(buf: InternalStringBuffer) {
    if !buf.ptr.is_null() {
        drop(unsafe { Box::from_raw(slice::from_raw_parts_mut(buf.ptr, buf.len)) });
    }
}
