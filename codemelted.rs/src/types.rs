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

use crate::json::{self, CObject};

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

pub type CModuleRequest = json::CObject;

pub type CModuleFnSupportedSignature = fn(id: CModuleId) -> bool;

pub type CModuleFnRequestSignature = fn(
  id: CModuleId,
  data: CModuleRequest
) -> CModuleResponse;


#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CModuleId {
  Test = 1000,
}
impl CModuleId {
  const ALL: [Self; 1] = [
    Self::Test,
  ];

  pub fn from_id(val: u32) -> Option<Self> {
    Self::ALL.into_iter().find(|&variant| variant as u32 == val)
  }
}

#[derive(Clone, Debug)]
pub struct CModuleResponse {
  id: CModuleId,
  error: Option<String>,
  value: Option<CObject>,
}
impl CModuleResponse {
  pub fn ok(id: CModuleId, value: Option<CObject>) -> Self {
    Self { id, error: None, value }
  }

  pub fn err(id: CModuleId, error: impl Into<String>) -> Self {
    Self { id, error: Some(error.into()), value: None }
  }

  pub fn error(&self) -> Option<&str> {
    self.error.as_deref()
  }

  pub fn id(&self) -> CModuleId {
    self.id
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
      "id": self.id as u32,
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