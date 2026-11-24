// ============================================================================
//! # FEATURES
//!
//! <mark>TBD</mark>
//!
//! # GETTING STARTED
//!
//! <mark>TBD</mark>
//!
//! # USAGE
//!
//! <mark>TBD</mark>
//!
//! # LICENSE
//!
//! MIT License
//!
//! © 2025-Pres. Mark Shaffer. All Rights Reserved.
//!
//! Permission is hereby granted, free of charge, to any person obtaining a
//! copy of this software and associated documentation files (the "Software"),
//! to deal in the Software without restriction, including without limitation
//! the rights to use, copy, modify, merge, publish, distribute, sublicense,
//! and/or sell copies of the Software, and to permit persons to whom the
//! Software is furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in
//! all copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
//! THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
//! FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
//! DEALINGS IN THE SOFTWARE.
#![doc(html_logo_url = "/assets/favicon/apple-touch-icon.png")]
// ============================================================================
// [MODULE USE STATEMENTS] ====================================================
// ============================================================================

mod async_io;
mod json;
mod types;

use std::{
  ffi::{
    CStr,
    CString,
    c_char
  },
  sync::{
    Mutex,
    OnceLock
  }
};

use crate::types::{
  CModuleFnRequestSignature,
  CModuleFnSupportedSignature
};

// ============================================================================
// [DATA IMPLEMENTATION] ======================================================
// ============================================================================

/// Provides the ability to export the static library API utilizing functions
/// with and without a return type.
macro_rules! ffi {
  ($(
    pub extern "C" fn $name:ident ( $($arg:tt)* ) $(-> $ret:ty)? $body:block
  )*) => {
    $(
      #[unsafe(no_mangle)]
      pub extern "C" fn $name ( $($arg)* ) $(-> $ret)? $body
    )*
  };
}

pub type CModuleFfiCB = extern "C" fn(response: *const c_char);

type CModuleEntry = (CModuleFnSupportedSignature, CModuleFnRequestSignature);

const MODULES: &[CModuleEntry] = &[
  // Register module handlers here, e.g.:
  // (test::supports, test::request),
];

static FFI_CB: OnceLock<Mutex<Option<CModuleFfiCB>>> = OnceLock::new();

fn ffi_cb_slot() -> &'static Mutex<Option<CModuleFfiCB>> {
  FFI_CB.get_or_init(|| Mutex::new(None))
}

fn ffi_bridge_cb(response: CModuleResponse) {
  let Ok(guard) = ffi_cb_slot().lock() else { return };
  let Some(cb) = *guard else { return };

  let sanitized = response.stringify().replace('\0', "");
  if let Ok(c_str) = CString::new(sanitized) {
    cb(c_str.as_ptr());
  }
}

// ============================================================================
// [CRATE PUBLIC API] =========================================================
// ============================================================================

pub use json::CObject;
pub use types::{
  CModuleCB,
  CModuleErrorCode,
  CModuleId,
  CModuleRequest,
  CModuleResponse
};

pub fn init(cb: CModuleCB) -> CModuleErrorCode {
  async_io::init(cb)
}

pub fn request(id: CModuleId, data: CModuleRequest) -> CModuleErrorCode {
  let Some((_, handler)) = MODULES.iter().find(|(supports, _)| supports(id)) else {
    return CModuleErrorCode::RequestIdInvalid;
  };
  async_io::request(*handler, id, data)
}

pub fn shutdown() -> CModuleErrorCode {
  if let Ok(mut guard) = ffi_cb_slot().lock() {
    *guard = None;
  }
  async_io::shutdown()
}

// ============================================================================
// [LIB PUBLIC API] ===========================================================
// ============================================================================

ffi! {
  pub extern "C" fn codemelted_init(cb: Option<CModuleFfiCB>) -> u32 {
    let Some(cb) = cb else {
      return CModuleErrorCode::ModuleRequestNull as u32;
    };

    let Ok(mut guard) = ffi_cb_slot().lock() else {
      return CModuleErrorCode::ModuleBusy as u32;
    };

    if guard.is_some() {
      return CModuleErrorCode::ModuleAlreadyInitialized as u32;
    }

    *guard = Some(cb);
    drop(guard);

    let status = crate::init(ffi_bridge_cb);
    if status != CModuleErrorCode::Success {
      if let Ok(mut guard) = ffi_cb_slot().lock() {
        *guard = None;
      }
    }
    status as u32
  }

  pub extern "C" fn codemelted_request(id: u32, data: *const c_char) -> u32 {
    let Some(request_id) = CModuleId::from_id(id) else {
      return CModuleErrorCode::RequestIdInvalid as u32;
    };

    if data.is_null() {
      return CModuleErrorCode::ModuleRequestNull as u32;
    }

    let Ok(raw_str) = (unsafe { CStr::from_ptr(data) }).to_str() else {
      return CModuleErrorCode::ModuleRequestMalformed as u32;
    };

    let Some(request_obj) = json::parse(raw_str) else {
      return CModuleErrorCode::ModuleRequestParseError as u32;
    };

    crate::request(request_id, request_obj) as u32
  }

  pub extern "C" fn codemelted_shutdown() -> u32 {
    crate::shutdown() as u32
  }
}

// ============================================================================
// [UNIT TEST DEFINITIONS] ====================================================
// ============================================================================

#[cfg(test)]
mod tests {

}
