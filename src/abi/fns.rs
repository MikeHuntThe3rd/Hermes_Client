use crate::abi::eps::router;
use crate::types::InternalStringBuffer;
use core::slice;
use std::{panic::catch_unwind, ptr};

#[unsafe(no_mangle)]
pub unsafe extern "C" fn call_function(
    input_ptr: *const u8,
    input_len: usize,
) -> InternalStringBuffer {
    let input = catch_unwind(|| {
        let bytes = if input_ptr.is_null() {
            &[][..]
        } else {
            unsafe { slice::from_raw_parts(input_ptr, input_len) }
        };

        String::from_utf8_lossy(bytes).to_string()
    });

    return match input {
        Ok(k) => {
            let output = match router(k) {
                Ok(kk) => kk.into_bytes().into_boxed_slice(),
                Err(e) => e.into_bytes().into_boxed_slice(),
            };

            let len = output.len();
            let ptr = Box::into_raw(output) as *mut u8;
            InternalStringBuffer { ptr, len }
        }
        Err(_) => InternalStringBuffer {
            ptr: ptr::null_mut(),
            len: 0,
        },
    };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_buffer(buf: InternalStringBuffer) {
    if !buf.ptr.is_null() {
        drop(unsafe { Box::from_raw(slice::from_raw_parts_mut(buf.ptr, buf.len)) });
    }
}
