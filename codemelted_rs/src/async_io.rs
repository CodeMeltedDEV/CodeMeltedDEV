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

use std::panic::AssertUnwindSafe;
use std::sync::{
  mpsc,
  Arc,
  Mutex,
  OnceLock
};
use std::{
  panic,
  thread
};

use crate::types::{
  CModuleCB,
  CModuleErrorCode,
  CModuleFnRequestSignature,
  CModuleRequest,
  CModuleResponse
};

// ============================================================================
// [DATA DEFINITION] ==========================================================
// ============================================================================

struct CWorkerJob {
  handler: CModuleFnRequestSignature,
  req: CModuleRequest,
}

struct CAsyncState {
  sender: Option<mpsc::SyncSender<CWorkerJob>>,
  workers: Vec<thread::JoinHandle<()>>,
}

static STATE: OnceLock<Mutex<Option<CAsyncState>>> = OnceLock::new();

// ============================================================================
// [HELPER FUNCTIONS] =========================================================
// ============================================================================

fn state_slot() -> &'static Mutex<Option<CAsyncState>> {
  STATE.get_or_init(|| Mutex::new(None))
}

// ============================================================================
// [PUBLIC API] ===============================================================
// ============================================================================

/// Initializes the bounded worker thread pool and binds the global response callback.
pub fn init(cb: CModuleCB) -> CModuleErrorCode {
  let Ok(mut guard) = state_slot().lock() else {
    return CModuleErrorCode::ModuleBusy;
  };

  if guard.is_some() {
    return CModuleErrorCode::ModuleAlreadyInitialized;
  }

  let size = thread::available_parallelism()
    .map(|n| n.get())
    .unwrap_or(4);

  let (sender, receiver) = mpsc::sync_channel::<CWorkerJob>(size * 4);
  let receiver = Arc::new(Mutex::new(receiver));
  let mut workers = Vec::with_capacity(size);

  for _ in 0..size {
    let rx = Arc::clone(&receiver);
    let handle = thread::spawn(move || loop {
      // Lock ONLY long enough to pull a job from the queue,
      // then immediately drop the lock before executing the handler.
      let job = {
        let Ok(lock) = rx.lock() else { break };
        lock.recv()
      };

      match job {
        Ok(job) => {
          let request_id = job.req.request_id.clone();
          let module_request = job.req.module_request.clone();
          let result = panic::catch_unwind(AssertUnwindSafe(|| {
            (job.handler)(job.req)
          }));

          let mut response = match result {
            Ok(resp) => resp,
            Err(err) => {
              let msg = if let Some(s) = err.downcast_ref::<&'static str>() {
                *s
              } else if let Some(s) = err.downcast_ref::<String>() {
                s.as_str()
              } else {
                "Unknown panic payload"
              };

              CModuleResponse::err(module_request, msg.to_string())
            }
          };

          response.set_request_id(request_id);
          cb(response);
        }
        Err(_) => break,
      }
    });
    workers.push(handle);
  }

  *guard = Some(CAsyncState {
    sender: Some(sender),
    workers,
  });

  CModuleErrorCode::Success
}

/// Submits a module request to the bounded worker queue without blocking the caller.
pub fn request(
  handler: CModuleFnRequestSignature,
  req: CModuleRequest,
) -> CModuleErrorCode {
  let Ok(guard) = state_slot().lock() else {
    return CModuleErrorCode::ModuleBusy;
  };

  let Some(state) = guard.as_ref() else {
    return CModuleErrorCode::ModuleNotInitialized;
  };

  let Some(sender) = state.sender.as_ref() else {
    return CModuleErrorCode::ModuleNotInitialized;
  };

  match sender.try_send(CWorkerJob { handler, req }) {
    Ok(()) => CModuleErrorCode::Success,
    Err(mpsc::TrySendError::Full(_)) => CModuleErrorCode::ModuleBusy,
    Err(mpsc::TrySendError::Disconnected(_)) => CModuleErrorCode::ModuleNotInitialized,
  }
}

/// Gracefully drains queued jobs, closes the channel, and joins all worker threads.
pub fn shutdown() -> CModuleErrorCode {
  let state = match state_slot().lock() {
    Ok(mut guard) => guard.take(),
    Err(_) => return CModuleErrorCode::ModuleBusy,
  };

  if let Some(mut state) = state {
    // Drop sender first to close channel, waking blocked recv() calls
    drop(state.sender.take());
    for worker in state.workers.drain(..) {
      let _ = worker.join();
    }
  }

  CModuleErrorCode::Success
}

// ============================================================================
// [UNIT TEST DEFINITIONS] ====================================================
// ============================================================================

#[cfg(test)]
mod tests {

}