use diesel::RunQueryDsl;
use diesel_migrations::MigrationHarness;
use getrandom::u64;
use serde::Deserialize;
use tokio::sync::{Mutex, mpsc};

use crate::{
    abi::routing::router,
    async_runtime::{CALL_SENDER, spawn},
    https_client::RLClient,
    mls::provider::MlsProvider,
    responses::errors::InternalError,
    types::{GLOBAL_STORE, InternalStringBuffer, MIGRATIONS, SQLITE_CONNECTION, StateData},
};
use core::slice;
use std::{panic::catch_unwind, sync::Arc};

#[derive(Deserialize)]
struct InitData {
    pub as_url: String,
    pub ds_url: String,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn init(input_ptr: *const u8, input_len: usize) -> u64 {
    let input_res = catch_unwind(|| {
        let bytes = if input_ptr.is_null() {
            &[][..]
        } else {
            unsafe { slice::from_raw_parts(input_ptr, input_len) }
        };

        String::from_utf8_lossy(bytes).to_string()
    });

    let input: InitData = match input_res {
        Ok(k) => match serde_saphyr::from_str(&k) {
            Ok(kk) => kk,
            Err(_) => {
                return 0;
            }
        },
        Err(_) => {
            return 0;
        }
    };

    let (sender, receiver) = mpsc::channel::<(u64, String)>(1000);

    let mut sqlite_conn = SQLITE_CONNECTION.blocking_lock();

    if let Err(_) = diesel::sql_query("PRAGMA foreign_keys = ON;").execute(&mut *sqlite_conn) {
        return 0;
    }

    if let Err(_) = sqlite_conn.run_pending_migrations(MIGRATIONS) {
        return 0;
    }

    spawn(router(
        receiver,
        Arc::new(StateData {
            https_client: Mutex::new(RLClient::new()),
            mls_provider: MlsProvider::new(&SQLITE_CONNECTION),
            as_url: input.as_url,
            ds_url: input.ds_url,
        }),
    ));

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

            match sender.try_send((random_number, inp)) {
                Err(_e) => return 0,
                _ => {}
            }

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
