// SPDX-License-Identifier: AGPL-3.0-only

//! The only Rust module allowed to dereference native pointers.

use std::ffi::{c_char, c_void, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::slice;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use corvus_chat::Generation;

use crate::{LocalError, LocalOptions};

type Emit = extern "C" fn(*const u8, usize, *mut c_void) -> i32;
type Stop = extern "C" fn(*mut c_void) -> i32;

extern "C" {
    fn corvus_llama_abi_version() -> u32;
    fn corvus_llama_generate(
        path: *const c_char,
        prompt: *const u8,
        prompt_length: usize,
        context_tokens: u32,
        max_new_tokens: u32,
        threads: u32,
        emit: Emit,
        stop: Stop,
        user_data: *mut c_void,
    ) -> i32;
}

struct CallState<'a, F> {
    generation: &'a Generation,
    emit: Mutex<F>,
    callback_failed: AtomicBool,
}

extern "C" fn emit<F: FnMut(&[u8]) -> bool + Send>(
    data: *const u8,
    length: usize,
    user_data: *mut c_void,
) -> i32 {
    if user_data.is_null() || data.is_null() || length == 0 || length > 4096 {
        return 1;
    }
    // SAFETY: run passes a live CallState<F>; native callbacks finish before
    // it returns. The native piece is readable only during this callback.
    let state = unsafe { &*user_data.cast::<CallState<'_, F>>() };
    let result = catch_unwind(AssertUnwindSafe(|| {
        let bytes = unsafe { slice::from_raw_parts(data, length) };
        let mut callback = state.emit.lock().map_err(|_| ())?;
        Ok::<_, ()>(callback(bytes))
    }));
    match result {
        Ok(Ok(keep_going)) => i32::from(!keep_going),
        _ => {
            state.callback_failed.store(true, Ordering::Release);
            1
        }
    }
}

extern "C" fn stop<F: FnMut(&[u8]) -> bool + Send>(user_data: *mut c_void) -> i32 {
    if user_data.is_null() {
        return 1;
    }
    // SAFETY: same lifetime guarantee as emit; this callback may run on
    // native worker threads, so it only reads thread-safe shared state.
    let state = unsafe { &*user_data.cast::<CallState<'_, F>>() };
    i32::from(
        state.generation.is_stop_requested() || state.callback_failed.load(Ordering::Acquire),
    )
}

pub(crate) fn run<F: FnMut(&[u8]) -> bool + Send>(
    path: &CStr,
    prompt: &str,
    options: LocalOptions,
    generation: &Generation,
    callback: F,
) -> Result<(), LocalError> {
    // SAFETY: ABI version has no arguments and returns a scalar.
    if unsafe { corvus_llama_abi_version() } != 1 {
        return Err(LocalError::AbiMismatch);
    }
    let state = CallState {
        generation,
        emit: Mutex::new(callback),
        callback_failed: AtomicBool::new(false),
    };
    let user_data = (&state as *const CallState<'_, F>).cast_mut().cast();
    // SAFETY: C ABI matches the pinned header, inputs live until return,
    // callbacks contain panics and native code must not retain pointers.
    let status = unsafe {
        corvus_llama_generate(
            path.as_ptr(),
            prompt.as_ptr(),
            prompt.len(),
            options.context_tokens,
            options.max_new_tokens,
            options.threads,
            emit::<F>,
            stop::<F>,
            user_data,
        )
    };
    if state.callback_failed.load(Ordering::Acquire) {
        return Err(LocalError::Internal);
    }
    LocalError::from_status(status)
}
