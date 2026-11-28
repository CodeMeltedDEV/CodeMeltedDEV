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
// [DATA DEFINITION] ==========================================================
// ============================================================================

pub type CObject = serde_json::Value;
pub use serde::{de::DeserializeOwned, Deserialize, Serialize};

// ============================================================================
// [PUBLIC API] ===============================================================
// ============================================================================

macro_rules! create {
  ($($json:tt)+) => {
    serde_json::json!($($json)+)
  };
}
pub(crate) use create;

pub fn parse(data: &str) -> Option<CObject> {
  serde_json::from_str(data).ok()
}

pub fn parse_as<T: DeserializeOwned>(data: &str) -> Option<T> {
  serde_json::from_str(data).ok()
}

pub fn stringify(obj: &CObject) -> String {
  obj.to_string()
}

pub fn from_value<T: DeserializeOwned>(data: CObject) -> Option<T> {
  serde_json::from_value(data).ok()
}

pub fn to_value<T: Serialize>(data: &T) -> Option<CObject> {
  serde_json::to_value(data).ok()
}

// ============================================================================
// [UNIT TEST DEFINITIONS] ====================================================
// ============================================================================

#[cfg(test)]
mod tests {

}