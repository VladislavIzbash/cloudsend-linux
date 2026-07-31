use core::slice;
use std::ffi::{CStr, CString, c_char, c_int, c_long, c_ulong, c_void};
use std::ptr;
use std::str::FromStr;

use crate::history::{self, History, TransferStatus};
use crate::setup::{self, Credentials, SetupParams};

#[repr(C)]
pub struct Callback<F> {
    pub data: usize,
    pub run: F,
    pub free: Option<extern "C" fn (*mut c_void)>,
}

impl<F> Drop for Callback<F> {
    fn drop(&mut self) {
        if let Some(free) = self.free {
            free(self.data as *mut c_void);
        }
    }
}

unsafe fn copy_str(ptr: *const c_char) -> String {
    unsafe { CStr::from_ptr(ptr).to_str().expect("string is not valid utf-8").to_owned() }
}

#[unsafe(no_mangle)]
pub extern "C" fn run_setup(
    base_url: *const c_char,
    device_name: *const c_char,
    auth_enabled: bool,
    username: *const c_char,
    password: *const c_char,
    on_success: Callback<extern "C" fn(*mut c_void)>,
    on_error: Callback<extern "C" fn(*mut c_void)>
) {
    let params = unsafe { 
        SetupParams {
            base_url: copy_str(base_url),
            device_name: copy_str(device_name),
            auth: if auth_enabled {
                Some(Credentials {
                    username: copy_str(username),
                    password: copy_str(password),
                })
            } else {
                None
            }
        }
    };

    crate::spawn_on_runtime_cb(setup::run_setup(params), move |res| {
        dbg!(&res);
        if res.is_ok() {
            (on_success.run)(on_success.data as *mut c_void);
        } else {
            (on_error.run)(on_error.data as *mut c_void);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn is_setup_done() -> bool {
    crate::is_set_up()
}

#[repr(C)]
pub struct TransferRecord {
    pub filename: *const c_char,
    pub path: *const c_char,
    pub success: bool,
    pub size: c_ulong,
    pub completed_at: c_ulong,
}

impl From<crate::history::TransferRecord> for TransferRecord {
    fn from(value: crate::history::TransferRecord) -> Self {
        Self {
            filename: CString::new(value.filename).unwrap().into_raw(),
            path: value.path.leak().as_os_str().as_encoded_bytes().as_ptr() as *const c_char,
            success: value.status == TransferStatus::Success,
            size: value.size,
            completed_at: value.completed_at,
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn free_str(str: *const c_char) {
    unsafe {
        drop(CString::from_raw(str.cast_mut()))
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn format_size(size: u64) -> *const c_char {
    CString::new(crate::format_size(size)).unwrap().into_raw()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn history_list(len: *mut usize) -> *mut TransferRecord {
    let vec = History::list()
        .unwrap_or_default()
        .into_iter()
        .map(TransferRecord::from)
        .collect::<Vec<_>>();

    unsafe { *len = vec.len() };

    Box::leak(vec.into_boxed_slice()).as_mut_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn transfer_record_list_free(arr: *mut TransferRecord, len: usize) {
    unsafe {
        drop(Box::from(slice::from_raw_parts_mut(arr, len)));
    }
}