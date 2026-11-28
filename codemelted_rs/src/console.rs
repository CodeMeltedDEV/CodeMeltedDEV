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
  self,
  Write,
  stdin
};

use crate::{
  CModuleRequest,
  CModuleResponse,
  json::{
    self,
    Deserialize,
    Serialize
  },
  types::IModuleRequest
};

// ============================================================================
// [DATA DEFINITION] ==========================================================
// ============================================================================

/// Represents all console operations supported across native Rust and FFI
/// boundaries.
///
/// # JSON Wire Format (Tauri / PowerShell / FFI Bindings)
/// ```json
/// {
///   "module_request": "ConsoleChoose",
///   "data": {
///     "message": "Select an environment",
///     "choices": ["dev", "staging", "prod"]
///   }
/// }
/// ```
///
/// # Rust Usage
/// ```no_run
/// use codemelted::{CConsoleRequest, IModuleRequest};
///
/// let req = CConsoleRequest::ConsoleChoose {
///   message: "Select an environment".into(),
///   choices: vec!["dev".into(), "staging".into(), "prod".into()],
/// };
/// let payload = req.to_request();
///
/// // Reconstruct from an incoming module request
/// let parsed = CConsoleRequest::from_request(payload)
///   .expect("valid console request");
/// ```
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "module_request", content = "data")]
pub enum CConsoleRequest {
  /// Displays a message and waits for the user to press Enter.
  ConsoleAlert { message: String },
  /// Prompts the user for a yes/no confirmation.
  ConsoleConfirm { message: String },
  /// Prompts the user to select one item from a list of choices.
  ConsoleChoose { message: String, choices: Vec<String> },
  /// Prompts the user for masked/hidden password input.
  ConsolePassword { message: String },
  /// Prompts the user for free-form text input.
  ConsolePrompt { message: String },
  /// Writes a line of text to stderr/stdout without waiting for input.
  ConsoleWriteLn { message: String },
} impl IModuleRequest for CConsoleRequest {
  // Inherits default from_request / to_request via serde
}

// ============================================================================
// [HELPER FUNCTIONS] =========================================================
// ============================================================================

/// Evaluates common affirmative responses for [`CConsoleRequest::ConsoleConfirm`].
fn is_truthy(data: &str) -> bool {
  matches!(
    data.trim().to_lowercase().as_str(),
    "true" | "1" | "t" | "y" | "yes" | "yeah" | "yup" | "certainly" | "uh-huh"
  )
}

/// Utility function to read a line from stdin with a specified prompt on stderr.
fn console_read(prompt: &str) -> Result<String, io::Error> {
  let mut answer = String::new();
  eprint!("{prompt}");
  io::stderr().flush()?;
  let bytes = stdin().read_line(&mut answer)?;
  if bytes == 0 {
    return Err(io::Error::new(
      io::ErrorKind::UnexpectedEof,
      "EOF encountered while reading console input",
    ));
  }
  Ok(answer.trim().to_string())
}

/// Reads a line from stdin with terminal echo disabled, automatically
/// restoring echo when dropped.
#[cfg(unix)]
fn console_read_secret(prompt: &str) -> Result<String, io::Error> {
  struct EchoGuard;
  impl Drop for EchoGuard {
    fn drop(&mut self) {
      let _ = std::process::Command::new("stty").arg("echo").status();
    }
  }

  let _ = std::process::Command::new("stty").arg("-echo").status();
  let _guard = EchoGuard;
  let result = console_read(prompt);
  eprintln!();
  result
}

/// Reads a line from stdin with Windows console echo disabled, automatically
/// restoring the prior console mode when dropped.
#[cfg(windows)]
fn console_read_secret(prompt: &str) -> Result<String, io::Error> {
  use std::os::windows::io::AsRawHandle;

  const ENABLE_ECHO_INPUT: u32 = 0x0004;

  unsafe extern "system" {
    fn GetConsoleMode(hConsoleHandle: *mut core::ffi::c_void, lpMode: *mut u32) -> i32;
    fn SetConsoleMode(hConsoleHandle: *mut core::ffi::c_void, dwMode: u32) -> i32;
  }

  struct WinEchoGuard {
    handle: *mut core::ffi::c_void,
    original_mode: u32,
  }
  impl Drop for WinEchoGuard {
    fn drop(&mut self) {
      unsafe {
        SetConsoleMode(self.handle, self.original_mode);
      }
    }
  }

  let handle = stdin().as_raw_handle();
  let mut mode: u32 = 0;
  let has_mode = unsafe { GetConsoleMode(handle, &mut mode) } != 0;
  let _guard = if has_mode {
    unsafe {
      SetConsoleMode(handle, mode & !ENABLE_ECHO_INPUT);
    }
    Some(WinEchoGuard {
      handle,
      original_mode: mode,
    })
  } else {
    None
  };

  let result = console_read(prompt);
  eprintln!();
  result
}

#[cfg(not(any(unix, windows)))]
fn console_read_secret(prompt: &str) -> Result<String, io::Error> {
  console_read(prompt)
}

// ============================================================================
// [PUBLIC API] ===============================================================
// ============================================================================

pub fn supports(module_request: &str) -> bool {
  if cfg!(any(target_os = "ios", target_os = "android")) {
    return false;
  }

  matches!(
    module_request,
    "ConsoleAlert"
      | "ConsoleConfirm"
      | "ConsoleChoose"
      | "ConsolePassword"
      | "ConsolePrompt"
      | "ConsoleWriteLn"
  )
}

pub fn request(req: CModuleRequest) -> CModuleResponse {
  let module_request = req.module_request.clone();
  let Some(console_req) = CConsoleRequest::from_request(req) else {
    return CModuleResponse::err(module_request, "Invalid console request payload");
  };

  match console_req {
    CConsoleRequest::ConsoleAlert { message } => {
      let prompt = if message.is_empty() {
        "[ENTER]: ".to_string()
      } else {
        format!("{message} [ENTER]: ")
      };
      match console_read(&prompt) {
        Ok(_) => CModuleResponse::ok(module_request, None),
        Err(why) => CModuleResponse::err(module_request, why.to_string()),
      }
    }
    CConsoleRequest::ConsoleConfirm { message } => {
      let prompt = if message.is_empty() {
        "CONFIRM [y/N]: ".to_string()
      } else {
        format!("{message} CONFIRM [y/N]: ")
      };
      match console_read(&prompt) {
        Ok(answer) => {
          let confirmed = is_truthy(&answer);
          CModuleResponse::ok(module_request, json::to_value(&confirmed))
        }
        Err(why) => CModuleResponse::err(module_request, why.to_string()),
      }
    }
    CConsoleRequest::ConsoleChoose { message, choices } => {
      if choices.is_empty() {
        return CModuleResponse::err(
          module_request,
          "ConsoleChoose requires at least one choice",
        );
      }

      let header = if message.is_empty() { "CHOOSE" } else { message.as_str() };
      let divider = "-".repeat(header.chars().count());

      loop {
        eprintln!("{divider}");
        eprintln!("{header}");
        eprintln!("{divider}");
        for (idx, option) in choices.iter().enumerate() {
          eprintln!("{idx}. {option}");
        }
        eprintln!();

        match console_read("Make a Selection: ") {
          Ok(selection) => {
            if let Ok(n) = selection.parse::<usize>()
              && n < choices.len()
            {
              return CModuleResponse::ok(module_request, json::to_value(&(n as u32)));
            }
            eprintln!("\nERROR: Invalid selection, please try again.\n");
          }
          Err(why) => return CModuleResponse::err(module_request, why.to_string()),
        }
      }
    }
    CConsoleRequest::ConsolePassword { message } => {
      let prompt = if message.is_empty() {
        "PASSWORD: ".to_string()
      } else {
        format!("{message}: ")
      };
      match console_read_secret(&prompt) {
        Ok(password) => CModuleResponse::ok(module_request, json::to_value(&password)),
        Err(why) => CModuleResponse::err(module_request, why.to_string()),
      }
    }
    CConsoleRequest::ConsolePrompt { message } => {
      let prompt = if message.is_empty() {
        "PROMPT: ".to_string()
      } else {
        format!("{message}: ")
      };
      match console_read(&prompt) {
        Ok(answer) => CModuleResponse::ok(module_request, json::to_value(&answer)),
        Err(why) => CModuleResponse::err(module_request, why.to_string()),
      }
    }
    CConsoleRequest::ConsoleWriteLn { message } => {
      println!("{message}");
      CModuleResponse::ok(module_request, None)
    }
  }
}

// ============================================================================
// [UNIT TEST DEFINITIONS] ====================================================
// ============================================================================

#[cfg(test)]
mod tests {

}