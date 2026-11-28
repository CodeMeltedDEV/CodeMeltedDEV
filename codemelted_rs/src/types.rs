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

use serde::{
  Deserialize,
  Serialize,
  de::DeserializeOwned
};

use crate::json::{
  self,
  CObject
};

// ============================================================================
// [DATA DEFINITION] ==========================================================
// ============================================================================

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CModuleErrorCode {
  Success = 0,
  RequestIdInvalid = 1,
  ModuleRequestNull = 2,
  ModuleRequestMalformed = 3,
  ModuleRequestParseError = 4,
  ModuleBusy = 5,
  ModuleNotInitialized = 6,
  ModuleAlreadyInitialized = 7,
}

pub type CModuleCB = fn(response: CModuleResponse);

/// Universal self-describing request envelope routed across native Rust and
/// C-ABI FFI boundaries.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CModuleRequest {
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub request_id: Option<String>,
  pub module_request: String,
  pub data: CObject,
}

/// Internal contract implemented by all strongly-typed domain request enums.
///
/// Domain types tagged with `#[serde(tag = "module_request", content = "data")]`
/// only need to derive `Serialize` and `Deserialize` and write an empty
/// `impl IModuleRequest for MyRequest {}` block to inherit envelope conversion.
pub trait IModuleRequest: Serialize + DeserializeOwned {
  /// Deserializes a [`CModuleRequest`] envelope into this concrete domain type.
  fn from_request(req: CModuleRequest) -> Option<Self> {
    let value = json::to_value(&req)?;
    json::from_value(value)
  }

  /// Serializes this domain request into a [`CModuleRequest`] envelope.
  fn to_request(&self) -> CModuleRequest {
    json::to_value(self)
      .and_then(json::from_value)
      .unwrap_or_else(|| CModuleRequest {
        request_id: None,
        module_request: String::new(),
        data: CObject::Null,
      })
  }
}

pub type CModuleFnSupportedSignature = fn(module_request: &str) -> bool;

pub type CModuleFnRequestSignature = fn(req: CModuleRequest) -> CModuleResponse;

#[derive(Clone, Debug)]
pub struct CModuleResponse {
  request_id: Option<String>,
  module_request: String,
  error: Option<String>,
  value: Option<CObject>,
} impl CModuleResponse {
  pub fn ok(module_request: impl Into<String>, value: Option<CObject>) -> Self {
    Self {
      request_id: None,
      module_request: module_request.into(),
      error: None,
      value,
    }
  }

  pub fn err(module_request: impl Into<String>, error: impl Into<String>) -> Self {
    Self {
      request_id: None,
      module_request: module_request.into(),
      error: Some(error.into()),
      value: None,
    }
  }

  pub(crate) fn set_request_id(&mut self, request_id: Option<String>) {
    self.request_id = request_id;
  }

  pub fn request_id(&self) -> Option<&str> {
    self.request_id.as_deref()
  }

  pub fn error(&self) -> Option<&str> {
    self.error.as_deref()
  }

  pub fn module_request(&self) -> &str {
    self.module_request.as_str()
  }

  pub fn is_error(&self) -> bool {
    self.error.is_some()
  }

  pub fn is_ok(&self) -> bool {
    self.value.is_some()
  }

  pub fn value(&self) -> Option<&CObject> {
    self.value.as_ref()
  }

  pub fn stringify(&self) -> String {
    let obj = json::create!({
      "request_id": self.request_id,
      "module_request": self.module_request,
      "is_error": self.error.is_some(),
      "error": self.error,
      "is_ok": self.value.is_some(),
      "value": self.value
    });
    json::stringify(&obj)
  }
}

// ============================================================================
// [UNIT TEST DEFINITIONS] ====================================================
// ============================================================================

#[cfg(test)]
mod tests {

}