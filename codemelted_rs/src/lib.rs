// ============================================================================
//! # FEATURES
//!
//! `codemelted` is a modular, asynchronous runtime engine built in Rust to
//! power cross-platform system and domain operations through a unified,
//! JSON-driven request/response architecture. Rather than rewriting core
//! business logic and background concurrency for every desktop shell,
//! automation script, or application framework, you implement the capability
//! once in Rust and expose it cleanly through three entry points:
//!
//! - **Native Rust API ([`init`], [`request`], [`shutdown`]):** Direct,
//!   zero-overhead integration for Rust applications, keeping caller threads
//!   responsive while bounded background workers handle execution.
//! - **Universal C-ABI FFI ([`ffi`]):** Compiles as a portable dynamic library
//!   (`.dll`, `.so`, `.dylib`) with a minimal C-compatible surface, allowing you
//!   to plug the exact same functionality directly into **PowerShell**, C#,
//!   Python, or any language capable of loading native libraries.
//! - **Tauri v2 IPC (`tauri`):** Optional feature-gated `#[tauri::command]`
//!   wrappers bridging desktop and mobile WebViews to the background worker
//!   pool via Tauri events.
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
//! Rust, [`ffi::CModuleFfiCB`] across the FFI boundary, or Tauri's event
//! emitter) and spins up a bounded background worker pool. Subsequent calls to
//! [`request`] / [`ffi::codemelted_request`] / `tauri::codemelted_request`
//! validate the self-describing [`CModuleRequest`] envelope upfront—immediately
//! returning a [`CModuleErrorCode`] on invalid inputs or backpressure—while
//! dispatching valid jobs onto the worker queue without blocking the caller.
//! Worker threads execute domain handlers inside a panic-safe boundary,
//! routing every completed or recovered result back to the host until
//! [`shutdown`] drains all in-flight tasks and releases resources.
//!
//! ```mermaid
//! sequenceDiagram
//!   autonumber
//!   actor Host as Host App (Rust / FFI / Tauri)
//!   participant Lib as lib.rs (API / FFI / Tauri)
//!   participant Async as async_io.rs (Pool)
//!   participant Mod as Domain Module
//!
//!   %% 1. INITIALIZATION
//!   rect rgba(46, 125, 50, 0.12)
//!     Note over Host,Async: 1. Initialization
//!     Host->>Lib: init(cb, n) / ffi::codemelted_init(cb, n) / tauri::codemelted_init(n)
//!     alt FFI callback is null
//!       Lib-->>Host: ModuleRequestNull
//!     else Already initialized
//!       Lib-->>Host: ModuleAlreadyInitialized
//!     else Valid initialization
//!       Lib->>Async: init(cb / bridge_cb, thread_count)
//!       Async-->>Async: Spawn worker thread pool & bounded sync_channel
//!       Async-->>Lib: Success
//!       Lib-->>Host: Success
//!     end
//!   end
//!
//!   %% 2. REQUEST & ASYNC RESPONSE
//!   rect rgba(21, 101, 192, 0.12)
//!     Note over Host,Mod: 2. Request & Asynchronous Response
//!     Host->>Lib: request(req) / ffi::codemelted_request(data) / tauri::codemelted_request(req)
//!     alt Null / malformed JSON / parse error
//!       Lib-->>Host: ModuleRequestNull / Malformed / ParseError
//!     else Empty or unsupported module_request in MODULES
//!       Lib-->>Host: RequestIdInvalid
//!     else Valid request
//!       Lib->>Async: request(handler, req)
//!       alt Pool uninitialized or channel full
//!         Async-->>Lib: ModuleNotInitialized / ModuleBusy
//!         Lib-->>Host: ModuleNotInitialized / ModuleBusy
//!       else Job queued
//!         Async-->>Lib: Success
//!         Lib-->>Host: Success (scheduled)
//!         Async->>Mod: handler(req) inside catch_unwind
//!         alt Handler succeeds
//!           Mod-->>Async: CModuleResponse::ok(module_request, ...)
//!         else Handler panics
//!           Mod--xAsync: Panic caught
//!           Async-->>Async: Build CModuleResponse::err(module_request, msg)
//!         end
//!         Async->>Lib: cb(response) / bridge_cb(response)
//!         Lib-->>Host: Deliver response (CModuleResponse / *const c_char / Event)
//!       end
//!     end
//!   end
//!
//!   %% 3. SHUTDOWN
//!   rect rgba(198, 40, 40, 0.12)
//!     Note over Host,Async: 3. Shutdown & Cleanup
//!     Host->>Lib: shutdown() / ffi::codemelted_shutdown() / tauri::codemelted_shutdown()
//!     Lib->>Async: shutdown()
//!     Async-->>Async: Drop sender, drain queue & join workers
//!     Async-->>Lib: Success
//!     Lib-->>Lib: Clear FFI / Tauri bridge slot
//!     Lib-->>Host: Success
//!   end
//! ```
//!
//! ## Domain Modules & Requests
//!
//! <center>
//!
//! | Domain  | Request Type        | Description                                  |
//! |---------|---------------------|----------------------------------------------|
//! | Console | [`CConsoleRequest`] | User interaction via STDIN / STDOUT / STDERR |
//!
//! </center>
//!
//! <div class="warning">
//!
//! 1. [`CModuleRequest`] is a self-describing JSON envelope carrying
//!    `"module_request"` and `"data"`.
//! 2. Click a domain request link above to inspect its supported
//!    `module_request` variants and payload schemas.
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

use crate::types::{
  CModuleFnRequestSignature,
  CModuleFnSupportedSignature
};

// ============================================================================
// [DATA IMPLEMENTATION] ======================================================
// ============================================================================

/// Defines a tuple construct pairing a module's supported-request predicate
/// and request handler for entries in the [`MODULES`] array.
type CModuleEntry = (CModuleFnSupportedSignature, CModuleFnRequestSignature);

/// Utilized by the [`request`] function to find the domain use case module
/// that supports a specified `module_request` identifier.
const MODULES: &[CModuleEntry] = &[
  // Register module handlers here:
  (console::supports, console::request)
];

// [PUBLIC API DATA] ----------------------------------------------------------

pub use console::CConsoleRequest;
pub use json::CObject;
pub use types::{
  CModuleCB,
  CModuleErrorCode,
  CModuleRequest,
  CModuleResponse,
  IModuleRequest,
};

// ============================================================================
// [CRATE PUBLIC API] =========================================================
// ============================================================================

/// Registers a [`CModuleCB`] with this crate and initializes the bounded
/// worker thread pool. This is required in order for [`request`] to be
/// handled.
///
/// Passing `None` (or `0`) auto-calculates the pool size from available
/// hardware parallelism (falling back to `4`). Explicit values are clamped to
/// `1..=256`.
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
/// // Auto-sized worker pool
/// assert_eq!(
///   codemelted::init(my_response, None),
///   CModuleErrorCode::Success
/// );
///
/// // Or explicitly sized worker pool
/// // assert_eq!(
/// //   codemelted::init(my_response, 32),
/// //   CModuleErrorCode::Success
/// // );
/// ```
pub fn init(
  cb: CModuleCB,
  thread_count: impl Into<Option<usize>>,
) -> CModuleErrorCode {
  async_io::init(cb, thread_count.into())
}

/// Carries out requests by inspecting the self-describing [`CModuleRequest`]
/// envelope and routing it to the supporting domain module. The response is
/// handed back via the [`CModuleCB`] specified on initialization.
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
///   IModuleRequest
/// };
///
/// let req = CConsoleRequest::ConsoleAlert {
///   message: "Successfully carried out request!".into(),
/// };
/// let code = codemelted::request(req.to_request());
/// assert_eq!(code, CModuleErrorCode::Success);
/// ```
pub fn request(req: CModuleRequest) -> CModuleErrorCode {
  if req.module_request.trim().is_empty() {
    return CModuleErrorCode::RequestIdInvalid;
  }
  let Some((_, handler)) = MODULES.iter()
      .find(|(supports, _)| supports(req.module_request.as_str())) else {
    return CModuleErrorCode::RequestIdInvalid;
  };
  async_io::request(*handler, req)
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
// [FFI PUBLIC API] ===========================================================
// ============================================================================

/// C-ABI Foreign Function Interface boundary for PowerShell Core, C#, Python,
/// and native C dynamic library consumers.
pub mod ffi {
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

  use crate::{
    CModuleErrorCode,
    CModuleRequest,
    CModuleResponse,
    json
  };

  /// Defines the FFI compliant callback to be passed via the
  /// [`codemelted_init`] function.
  pub type CModuleFfiCB = extern "C" fn(response: *const c_char);

  /// Mutex lock to safely execute the FFI callback if this is being used
  /// via a dynamic library.
  static FFI_CB: OnceLock<Mutex<Option<CModuleFfiCB>>> = OnceLock::new();

  fn ffi_cb_slot() -> &'static Mutex<Option<CModuleFfiCB>> {
    FFI_CB.get_or_init(|| Mutex::new(None))
  }

  fn ffi_bridge_cb(response: CModuleResponse) {
    let Some(cb) = *ffi_cb_slot().lock().unwrap_or_else(
        |e| e.into_inner()) else {
      return;
    };

    let sanitized = response.stringify().replace('\0', "");
    if let Ok(c_str) = CString::new(sanitized) {
      cb(c_str.as_ptr());
    }
  }

  /// Registers a C-ABI compliant [`CModuleFfiCB`] callback pointer and
  /// initializes the runtime via [`crate::init`].
  ///
  /// Pass `0` for `thread_count` to auto-calculate the worker pool size from
  /// available parallelism, or a positive count (clamped to `1..=256`).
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
  #[unsafe(no_mangle)]
  pub extern "C" fn codemelted_init(
    cb: Option<CModuleFfiCB>,
    thread_count: usize,
  ) -> u32 {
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

    let requested_threads = (thread_count > 0).then_some(thread_count);
    let status = crate::init(ffi_bridge_cb, requested_threads);
    if status != CModuleErrorCode::Success
      && let Ok(mut guard) = ffi_cb_slot().lock()
    {
      *guard = None;
    }
    status as u32
  }

  /// Submits a request across the FFI boundary by parsing the null-terminated
  /// UTF-8 JSON `data` string into a self-describing [`CModuleRequest`]
  /// envelope before delegating to [`crate::request`].
  ///
  /// Returns a [`CModuleErrorCode`] cast as a `u32`.
  ///
  /// # Safety / Lifetime Notes
  ///
  /// - `data` must be a valid, non-null pointer to a null-terminated UTF-8
  ///   JSON string containing `"module_request"` and `"data"`.
  #[unsafe(no_mangle)]
  pub extern "C" fn codemelted_request(data: *const c_char) -> u32 {
    if data.is_null() {
      return CModuleErrorCode::ModuleRequestNull as u32;
    }
    let Ok(raw_str) = (unsafe { CStr::from_ptr(data) }).to_str() else {
      return CModuleErrorCode::ModuleRequestMalformed as u32;
    };
    let Some(req) = json::parse_as::<CModuleRequest>(raw_str) else {
      return CModuleErrorCode::ModuleRequestParseError as u32;
    };

    crate::request(req) as u32
  }

  /// Shuts down the runtime by draining all pending requests via
  /// [`crate::shutdown`] and clearing the registered [`CModuleFfiCB`]
  /// callback pointer.
  ///
  /// Returns a [`CModuleErrorCode`] cast as a `u32`.
  #[unsafe(no_mangle)]
  pub extern "C" fn codemelted_shutdown() -> u32 {
    let status = crate::shutdown();
    if let Ok(mut guard) = ffi_cb_slot().lock() {
      *guard = None;
    }
    status as u32
  }
}

// ============================================================================
// [TAURI PUBLIC API] =========================================================
// ============================================================================

/// Tauri v2 IPC command boundary for desktop and mobile WebView applications.
///
/// <div class="warning">
///
/// **Feature Flag Required:** This module is only compiled when the `tauri`
/// feature is enabled in `Cargo.toml`
/// (`codemelted = { ..., features = ["tauri"] }`).
///
/// </div>
///
/// Completed worker responses are emitted to the WebView on the
/// `"codemelted://response"` event channel as serialized JSON strings.
#[cfg(feature = "tauri")]
#[cfg_attr(docsrs, doc(cfg(feature = "tauri")))]
pub mod tauri {
  use std::sync::{
    Mutex,
    OnceLock
  };

  use ::tauri::{
    AppHandle,
    Emitter,
    Runtime
  };

  use crate::{
    CModuleErrorCode,
    CModuleRequest,
    CModuleResponse
  };

  type TauriEmitFn = Box<dyn Fn(String) + Send + Sync>;

  static TAURI_EMITTER: OnceLock<Mutex<Option<TauriEmitFn>>> = OnceLock::new();

  fn tauri_emitter_slot() -> &'static Mutex<Option<TauriEmitFn>> {
    TAURI_EMITTER.get_or_init(|| Mutex::new(None))
  }

  fn tauri_bridge_cb(response: CModuleResponse) {
    let Ok(guard) = tauri_emitter_slot().lock() else {
      return;
    };
    if let Some(emit) = guard.as_ref() {
      emit(response.stringify());
    }
  }

  /// Initializes the CodeMelted worker pool from a Tauri `setup` hook or IPC
  /// command and binds response delivery to the `"codemelted://response"`
  /// WebView event.
  ///
  /// Pass `None` (or `0`) for `thread_count` to auto-calculate the worker pool
  /// size from available hardware parallelism, or a positive count (clamped to
  /// `1..=256`).
  #[::tauri::command]
  pub fn codemelted_init<R: Runtime>(
    app: AppHandle<R>,
    thread_count: Option<usize>,
  ) -> u32 {
    let Ok(mut guard) = tauri_emitter_slot().lock() else {
      return CModuleErrorCode::ModuleBusy as u32;
    };
    if guard.is_some() {
      return CModuleErrorCode::ModuleAlreadyInitialized as u32;
    }

    *guard = Some(Box::new(move |payload: String| {
      let _ = app.emit("codemelted://response", payload);
    }));
    drop(guard);

    let status = crate::init(tauri_bridge_cb, thread_count);
    if status != CModuleErrorCode::Success
      && let Ok(mut guard) = tauri_emitter_slot().lock()
    {
      *guard = None;
    }
    status as u32
  }

  /// Submits a [`crate::CModuleRequest`] from the Tauri WebView into the
  /// background worker pool, immediately returning a [`crate::CModuleErrorCode`]
  /// as `u32`.
  #[::tauri::command]
  pub fn codemelted_request(req: CModuleRequest) -> u32 {
    crate::request(req) as u32
  }

  /// Shuts down the CodeMelted worker pool and releases the Tauri emitter.
  #[::tauri::command]
  pub fn codemelted_shutdown() -> u32 {
    let status = crate::shutdown();
    if let Ok(mut guard) = tauri_emitter_slot().lock() {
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