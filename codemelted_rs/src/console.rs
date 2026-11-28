// ============================================================================
//!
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
// ============================================================================
// [MODULE USE STATEMENTS] ====================================================
// ============================================================================

use std::io::{
  Write,
  stdin
};

use crate::{
  CModuleId,
  CModuleRequest,
  CModuleResponse,
  json::{
    Deserialize,
    Serialize
  },
  types::IModuleRequest
};

// ============================================================================
// [DATA DEFINITION] ==========================================================
// ============================================================================

/// Represents a console prompt request passed across module or FFI
/// boundaries.
///
/// # JSON Wire Format (Tauri / PowerShell Bindings, etc.)
/// ```json
/// {
///   "message": "Select an environment",
///   "choices": ["dev", "staging", "prod"]
/// }
/// ```
///
/// # Rust Usage
/// ```no_run
/// use codemelted::{CConsoleRequest, IModuleRequest};
///
/// let req = CConsoleRequest::new(
///   "Continue?",
///   Some(vec!["yes".into(), "no".into()])
/// );
/// let payload = req.to_request();
///
/// // Reconstruct from an incoming module request
/// let parsed = CConsoleRequest::from_request(payload)
///   .expect("valid console request");
/// assert_eq!(parsed.message(), "Continue?");
/// ```
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CConsoleRequest {
  message: String,
  choices: Option<Vec<String>>
} impl IModuleRequest for CConsoleRequest {
  // Nothing to implement
} impl CConsoleRequest {
  /// Constructs a new CConsoleRequest. Useful when consuming the
  /// [`crate::request`] directly vs. over the [`crate::codemelted_request`]
  /// FFI option.
  pub fn new(message: impl Into<String>, choices: Option<Vec<String>>) -> Self {
    Self { message: message.into(), choices }
  }

  /// Retrieves the optional choices to suppor the
  /// [`crate::CModuleId::ConsoleChoose`] option.
  pub fn choices(&self) -> Option<&[String]> {
    self.choices.as_deref()
  }

  /// The prompt to provide to any [`crate::CModuleId`] Console option.
  pub fn message(&self) -> &str {
    self.message.as_str()
  }
}

// ============================================================================
// [HELPER FUNCTIONS] =========================================================
// ============================================================================

/// Utility function to read from stdin with a specified prompt.
fn console_read(prompt: &str) -> String {
  let mut answer = String::new();
  eprint!("{}", prompt);
  let _ = Write::flush(&mut std::io::stderr());
  let _ = stdin().read_line(&mut answer);
  String::from(answer.trim())
}

// ============================================================================
// [PUBLIC API] ===============================================================
// ============================================================================

pub fn supports(id: CModuleId) -> bool {
  match id {
    CModuleId::ConsoleAlert => true,
    CModuleId::ConsoleConfirm => true,
    CModuleId::ConsoleChoose => true,
    CModuleId::ConsolePassword => true,
    CModuleId::ConsolePrompt => true,
    CModuleId::ConsoleWriteLn => true,
    _ => false,
  }
}

pub fn request(id: CModuleId, data: CModuleRequest) -> CModuleResponse {
  let Some(request_data) = CConsoleRequest::from_request(data) else {
    return CModuleResponse::err(id, "Bad thing happen")
  };
  match id {
    CModuleId::ConsoleAlert => todo!("Implement from old code"),
    CModuleId::ConsoleConfirm => todo!("Implement from old code"),
    CModuleId::ConsoleChoose => todo!("Implement from old code"),
    CModuleId::ConsolePassword => todo!("Implement from old code"),
    CModuleId::ConsolePrompt => todo!("Implement from old code"),
    CModuleId::ConsoleWriteLn => todo!("Implement from old code"),
    _ => {
      CModuleResponse::err(id, "Unsupported CModuleId Encountered")
    },
  }
}

// ============================================================================
// [UNIT TEST DEFINITIONS] ====================================================
// ============================================================================

#[cfg(test)]
mod tests {

}