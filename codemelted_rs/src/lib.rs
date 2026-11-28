// ============================================================================
//! # FEATURES
//!
//! `codemelted` is a modular, asynchronous runtime engine built in Rust to
//! power cross-platform system and domain operations through a unified,
//! JSON-driven request/response architecture. Rather than rewriting core
//! business logic and background concurrency for every desktop shell,
//! automation script, or application framework, you implement the capability
//! once in Rust and expose it cleanly through two entry points:
//!
//! - **Native Rust API ([`init`], [`request`], [`shutdown`]):** Direct,
//!   zero-overhead integration for Rust applications and desktop backends such
//!   as **Tauri**, keeping UI threads responsive while bounded background
//!   workers handle execution.
//! - **Universal C-ABI FFI ([`codemelted_init`], [`codemelted_request`],
//!   [`codemelted_shutdown`]):** Compiles as a portable dynamic library
//!   (`.dll`, `.so`, `.dylib`) with a minimal C-compatible surface, allowing you
//!   to plug the exact same functionality directly into **PowerShell**, C#,
//!   Python, or any other higher-level language capable of loading native
//!   libraries and passing JSON strings.
//!
//! # GETTING STARTED
//!
//! <mark>TODO: How to utilize crate in rust project</mark><br>
//! <mark>TODO: How to access built dynamic libraries for FFI in projects</mark><br>
//! <mark>TODO: How to utilize via TAURI</mark><br>
//!
//! # USAGE
//!
//! ## Request / Response Sequence
//!
//! The crate operates as an asynchronous, message-driven pipeline decoupled
//! across three distinct stages: **Initialization**, **Request Scheduling &
//! Execution**, and **Graceful Shutdown**. During initialization, the host
//! application registers a single global response callback ([`CModuleCB`] in
//! Rust or [`CModuleFfiCB`] across the FFI boundary) and spins up a bounded
//! background worker pool. Subsequent calls to [`request`] /
//! [`codemelted_request`] validate the incoming [`CModuleId`] and JSON payload
//! upfront—immediately returning a [`CModuleErrorCode`] on invalid inputs or
//! backpressure—while dispatching valid jobs onto the worker queue without
//! blocking the caller. Worker threads execute domain handlers
//! inside a panic-safe boundary, routing every completed or recovered result
//! back to the host via the registered callback until [`shutdown`] /
//! [`codemelted_shutdown`] drains all in-flight tasks and releases
//! resources.
//!
//! ```mermaid
//! sequenceDiagram
//!   autonumber
//!   actor Host as Host App (Rust / FFI)
//!   participant Lib as lib.rs (API / FFI)
//!   participant Async as async_io.rs (Pool)
//!   participant Mod as Domain Module
//!
//!   %% 1. INITIALIZATION
//!   rect rgba(46, 125, 50, 0.12)
//!     Note over Host,Async: 1. Initialization
//!     Host->>Lib: codemelted_init(cb) / init(cb)
//!     alt FFI callback is null
//!       Lib-->>Host: ModuleRequestNull
//!     else Already initialized
//!       Lib-->>Host: ModuleAlreadyInitialized
//!     else Valid initialization
//!       Lib->>Async: init(cb / ffi_bridge_cb)
//!       Async-->>Async: Spawn worker thread pool & bounded sync_channel
//!       Async-->>Lib: Success
//!       Lib-->>Host: Success
//!     end
//!   end
//!
//!   %% 2. REQUEST & ASYNC RESPONSE
//!   rect rgba(21, 101, 192, 0.12)
//!     Note over Host,Mod: 2. Request & Asynchronous Response
//!!     Host->>Lib: codemelted_request(id, data) / request(id, data)
//!     alt Invalid ID / null / malformed JSON
//!       Lib-->>Host: RequestIdInvalid / ModuleRequestNull / Malformed / ParseError
//!     else No matching handler in MODULES
//!       Lib-->>Host: RequestIdInvalid
//!     else Valid request
//!       Lib->>Async: request(handler, id, data)
//!       alt Pool uninitialized or channel full
//!         Async-->>Lib: ModuleNotInitialized / ModuleBusy
//!         Lib-->>Host: ModuleNotInitialized / ModuleBusy
//!       else Job queued
//!         Async-->>Lib: Success
//!         Lib-->>Host: Success (scheduled)
//!         Async->>Mod: handler(id, data) inside catch_unwind
//!         alt Handler succeeds
//!           Mod-->>Async: CModuleResponse::ok(...)
//!         else Handler panics
//!           Mod--xAsync: Panic caught
//!           Async-->>Async: Build CModuleResponse::err(id, msg)
//!         end
//!         Async->>Lib: cb(response) / ffi_bridge_cb(response)
//!         Lib-->>Host: Deliver response (CModuleResponse / *const c_char)
//!       end
//!     end
//!   end
//!
//!   %% 3. SHUTDOWN
//!   rect rgba(198, 40, 40, 0.12)
//!     Note over Host,Async: 3. Shutdown & Cleanup
//!     Host->>Lib: codemelted_shutdown() / shutdown()
//!     Lib->>Async: shutdown()
//!     Async-->>Async: Drop sender, drain queue & join workers
//!     Async-->>Lib: Success
//!     Lib-->>Lib: Clear FFI_CB slot (if FFI)
//!     Lib-->>Host: Success
//!   end
//! ```
//!
//! ## Module IDs to Requests
//!
//! <center>
//!
//! | ID  | Request             | Description                                  |
//! |:---:|---------------------|----------------------------------------------|
//! |1XXX | [`CConsoleRequest`] | User interaction via STDIN / STDOUT / STDERR |
//! |2XXX | XXX                 | XXXX                                         |
//!
//! </center>
//!
//! <div class="warning">
//!
//! 1. [`CModuleId`] defines the requested service ID for a request.
//! 2. [`CModuleRequest`] is a JSON based object that holds additional info.
//! 3. The module IDs to specific request objects are defined below.
//!
//! </div>
//!
//! # SEE
//!
//! - <b><a target="_parent" href="/Domain_Use_Cases">Domain Use Cases:</a></b>
//! The design behind this project.
//! - <b><a target="_blank" href="https://crates.io/crates/serde_json">
//! serde JSON:</a></b> A JSON serialization file format.
//! - <b><a target="_blank" href="https://crates.io/crates/serde">serde:</a>
//! </b> A generic serialization / deserialization framework.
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

// Load Our Private Modules
mod async_io;
mod console;
mod json;
mod types;

// Use Statements for Consumed Crates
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

// [FFI API DATA] -------------------------------------------------------------

/// Provides the ability to export the C-ABI / dynamic library API utilizing
/// functions with and without a return type.
macro_rules! ffi {
  ($(
    $(#[$meta:meta])*
    pub extern "C" fn $name:ident ( $($arg:tt)* ) $(-> $ret:ty)? $body:block
  )*) => {
    $(
      $(#[$meta])*
      #[unsafe(no_mangle)]
      pub extern "C" fn $name ( $($arg)* ) $(-> $ret)? $body
    )*
  };
}

/// Defines the FFI compliant callback to be passed via the
/// [`codemelted_init`] function.
pub type CModuleFfiCB = extern "C" fn(response: *const c_char);

/// Defines a tuple construct pairing a module's supported-ID predicate
/// and request handler for entries in the [`MODULES`] array.
type CModuleEntry = (CModuleFnSupportedSignature, CModuleFnRequestSignature);

/// Utilized by the [`request`] function to find the domain use case module
/// that supports a specified [`CModuleId`].
const MODULES: &[CModuleEntry] = &[
  // Register module handlers here, e.g.:
  (console::supports, console::request)
];

/// Mutex lock to safely execute the FFI callback if this is being used
/// via a dynamic library.
static FFI_CB: OnceLock<Mutex<Option<CModuleFfiCB>>> = OnceLock::new();

// [PUBLIC API DATA] ----------------------------------------------------------

pub use console::CConsoleRequest;
pub use json::CObject;
pub use types::{
  CModuleCB,
  CModuleErrorCode,
  CModuleId,
  CModuleRequest,
  CModuleResponse,
  IModuleRequest,
};

// ============================================================================
// [HELPER FUNCTIONS] =========================================================
// ============================================================================

/// Holds the lock to access the [`ffi_bridge_cb`] FFI callback function to
/// report responses back from a module request.
fn ffi_cb_slot() -> &'static Mutex<Option<CModuleFfiCB>> {
  FFI_CB.get_or_init(|| Mutex::new(None))
}

/// This is the wrapper callback for the specified [`CModuleFfiCB`] so if an
/// FFI specifies a C-style callback, it can be invoked via the regular Rust
/// implementation.
fn ffi_bridge_cb(response: CModuleResponse) {
  // Get lock on the FFI callback
  let Some(cb) = *ffi_cb_slot().lock().unwrap_or_else(
      |e| e.into_inner()) else {
    return;
  };

  // Now go build the string and invoke the callback.
  let sanitized = response.stringify().replace('\0', "");
  if let Ok(c_str) = CString::new(sanitized) {
    cb(c_str.as_ptr());
  }
}

// ============================================================================
// [CRATE PUBLIC API] =========================================================
// ============================================================================

/// Registers a [`CModuleCB`] with this crate. This is required in order for
/// [`request`] to properly be handled.
///
/// # Rust Usage
///
/// ```no_run
/// use codemelted::{CModuleResponse, CModuleErrorCode};
///
/// // Define a callback to handle responses
/// fn my_response(response: CModuleResponse) {
///   // Do something with it.
/// }
///
/// assert_eq!(codemelted::init(my_response), CModuleErrorCode::Success)
/// ```
pub fn init(cb: CModuleCB) -> CModuleErrorCode {
  async_io::init(cb)
}

/// Carries out requests by taking a [`CModuleId`] of the request to carry out
/// and the [`CModuleRequest`] JSON data associated for that request. The
/// response is handed back via the [`CModuleCB`] specified on initialization.
///
/// <div class="warning">
///
/// You must handle the [`CModuleErrorCode`] to ensure the request was properly
/// scheduled.
///
/// </div>
///
/// # Rust Usage
/// ```no_run
/// use codemelted::{
///   self,
///   CConsoleRequest,
///   CModuleErrorCode,
///   CModuleId,
///   IModuleRequest
/// };
///
/// let req = CConsoleRequest::new("Successfully carried out request!", None);
/// let code = codemelted::request(CModuleId::ConsoleAlert, req.to_request());
/// assert_eq!(code, CModuleErrorCode::Success);
/// ```
pub fn request(id: CModuleId, data: CModuleRequest) -> CModuleErrorCode {
  let Some((_, handler)) = MODULES.iter()
      .find(|(supports, _)| supports(id)) else {
    return CModuleErrorCode::RequestIdInvalid;
  };
  async_io::request(*handler, id, data)
}

/// Shuts down the crate by draining outstanding requests, shutting down the
/// worker thread pool, and releasing the registered [`CModuleCB`].
///
/// # See Also
///
/// - [`init`] — Initializes the worker pool and registers the response
/// callback.
/// - [`CModuleErrorCode`] — Status code returned upon completion.
pub fn shutdown() -> CModuleErrorCode {
  async_io::shutdown()
}

// ============================================================================
// [LIB PUBLIC API] ===========================================================
// ============================================================================

ffi! {
  /// Registers a C-ABI compliant [`CModuleFfiCB`] callback pointer and
  /// initializes the runtime via [`init`].
  ///
  /// Returns a [`CModuleErrorCode`] cast as a `u32`.
  ///
  /// # Safety / Lifetime Notes
  ///
  /// - `cb` must be a valid, non-null `extern "C"` function pointer.
  /// - In managed host environments (such as PowerShell or C#), the caller
  ///   must keep the delegate alive for the lifetime of the library until
  ///   [`codemelted_shutdown`] completes.
  /// - The `*const c_char` passed to `cb` is only valid for the duration of
  ///   the callback invocation; copy the string before returning.
  ///
  /// # See Also
  ///
  /// - [`codemelted_request`] — Submits JSON-encoded requests once
  /// initialized.
  /// - [`codemelted_shutdown`] — Drains workers and clears the callback
  /// pointer.
  pub extern "C" fn codemelted_init(cb: Option<CModuleFfiCB>) -> u32 {
    // Validity check the passed pointer to ensure we can assign it.
    let Some(cb) = cb else {
      return CModuleErrorCode::ModuleRequestNull as u32;
    };
    let Ok(mut guard) = ffi_cb_slot().lock() else {
      return CModuleErrorCode::ModuleBusy as u32;
    };
    if guard.is_some() {
      return CModuleErrorCode::ModuleAlreadyInitialized as u32;
    }

    // It is good, go assign the pointer.
    *guard = Some(cb);
    drop(guard);

    // Now go initialize our crate for usage.
    let status = crate::init(ffi_bridge_cb);
    if status != CModuleErrorCode::Success {
      if let Ok(mut guard) = ffi_cb_slot().lock() {
        *guard = None;
      }
    }
    status as u32
  }

  /// Submits a request across the FFI boundary by validating the numeric
  /// [`CModuleId`] and parsing the null-terminated UTF-8 JSON `data` string
  /// before delegating to [`request`].
  ///
  /// Returns a [`CModuleErrorCode`] cast as a `u32`.
  ///
  /// # Safety / Lifetime Notes
  ///
  /// - `data` must be a valid, non-null pointer to a null-terminated UTF-8
  ///   JSON string.
  ///
  /// # See Also
  ///
  /// - [`codemelted_init`] — Must be called before submitting requests.
  /// - [`CModuleId`] — Valid numeric service identifiers.
  pub extern "C" fn codemelted_request(id: u32, data: *const c_char) -> u32 {
    // Validate the pointer and request ID to ensure we can
    // do something with it.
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

  /// Shuts down the runtime by draining all pending requests via [`shutdown`]
  /// and clearing the registered [`CModuleFfiCB`] callback pointer.
  ///
  /// Returns a [`CModuleErrorCode`] cast as a `u32`.
  ///
  /// # See Also
  ///
  /// - [`codemelted_init`] — Registers the FFI callback and initializes the
  /// runtime.
  pub extern "C" fn codemelted_shutdown() -> u32 {
    let status = crate::shutdown();
    if let Ok(mut guard) = ffi_cb_slot().lock() {
      *guard = None;
    }
    status as u32
  }
}

// ============================================================================
// [UNIT TEST DEFINITIONS] ====================================================
// ============================================================================

#[cfg(test)]
mod tests {

}
