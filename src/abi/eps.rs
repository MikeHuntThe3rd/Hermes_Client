use diesel::{Connection, RunQueryDsl, SqliteConnection};
use diesel_migrations::MigrationHarness;
use getrandom::u64;
use tokio::sync::{Mutex, mpsc};

use crate::{
    abi::routing::router,
    async_runtime::{CALL_SENDER, spawn},
    responses::errors::InternalError,
    types::{GLOBAL_STORE, InternalStringBuffer, MIGRATIONS},
};
use core::slice;
use std::{panic::catch_unwind, sync::Arc};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn init() -> u64 {
    let (sender, receiver) = mpsc::channel::<(u64, String)>(1000);

    let mut sqlite_conn: SqliteConnection = match SqliteConnection::establish("file:prod.db") {
        Ok(k) => k,
        Err(_) => {
            return 0;
        }
    };

    if let Err(_) = diesel::sql_query("PRAGMA foreign_keys = ON;").execute(&mut sqlite_conn) {
        return 0;
    }

    if let Err(_) = sqlite_conn.run_pending_migrations(MIGRATIONS) {
        return 0;
    }

    spawn(router(receiver, Arc::new(Mutex::new(sqlite_conn))));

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
