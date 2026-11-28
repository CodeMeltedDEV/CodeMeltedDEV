// @ts-check
// ============================================================================
/**
 * @module
 * @author [Mark Shaffer](mailto:mark.shaffer@codemelted.com)
 * <h4>License</h4>
 * MIT
 *
 * © 2025 - Pres. Mark Shaffer. All Rights Reserved
 *
 * Permission is hereby granted, free of charge, to any person obtaining a
 * copy of this software and associated documentation files (the 'Software'),
 * to deal in the Software without restriction, including without limitation
 * the rights to use, copy, modify, merge,  publish, distribute, sublicense,
 * and/or sell copies of the Software, and to permit persons to whom the
 * Software is furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included
 * in all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED 'AS IS', WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
 * THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
 * FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
 * IN THE SOFTWARE.
 */
// ============================================================================
// [MODULE IMPORTS] ===========================================================
// ============================================================================

import { json_check_type } from "./json.js";
import { CModuleError } from "./types.js";

// ============================================================================
// [DATA IMPLEMENTATION] ======================================================
// ============================================================================

/**
 * Mirrors Rust's `CModuleResponse` from `types.rs`, initialized from the JSON
 * payload emitted over Tauri's `"codemelted://response"` event channel.
 */
export class CModuleResponse {
  /** @type {string | null} */
  #request_id;
  /** @type {string} */
  #module_request;
  /** @type {string | null} */
  #error;
  /** @type {any} */
  #value;

  /**
   * Constructs a {@link CModuleResponse} from a JSON string or parsed response
   * object emitted by `codemelted.rs`.
   * @param {string | object} payload Raw JSON string or parsed object
   * containing `request_id`, `module_request`, `error`, and `value`.
   */
  constructor(payload) {
    try {
      const obj = typeof payload === "string" ? JSON.parse(payload) : payload;
      json_check_type({ type: "object", data: obj, should_throw: true });

      this.#request_id = typeof obj.request_id === "string"
        ? obj.request_id
        : null;
      this.#module_request = typeof obj.module_request === "string"
        ? obj.module_request
        : "";
      this.#error = typeof obj.error === "string" ? obj.error : null;
      this.#value = obj.value !== undefined ? obj.value : null;
    } catch (err) {
      CModuleError.handle_error(err);
      throw new CModuleError("CModuleResponse construction error.", err);
    }
  }

  /**
   * Retrieves the error message if the module request failed, or `null`.
   * @returns {string | null}
   */
  error() { return this.#error; }

  /**
   * Indicates whether the module request resulted in an error.
   * @returns {boolean}
   */
  is_error() { return this.#error !== null; }

  /**
   * Indicates whether the module request returned a non-null value.
   * @returns {boolean}
   */
  is_ok() { return this.#value !== null; }

  /**
   * Identifies the `module_request` operation that produced this response.
   * @returns {string}
   */
  module_request() { return this.#module_request; }

  /**
   * Retrieves the client correlation identifier if present, or `null`.
   * @returns {string | null}
   */
  request_id() { return this.#request_id; }

  /**
   * Serializes this response back into the standard JSON wire envelope.
   * @returns {string}
   */
  stringify() {
    return JSON.stringify({
      ...(this.#request_id !== null ? { request_id: this.#request_id } : {}),
      module_request: this.#module_request,
      is_error: this.is_error(),
      error: this.#error,
      is_ok: this.is_ok(),
      value: this.#value,
    });
  }

  /**
   * Retrieves the returned payload value, or `null` if none / error.
   * @returns {any}
   */
  value() { return this.#value; }
}

/**
 * Callback invoked when a non-blocking or unsolicited Tauri backend response
 * arrives.
 * @callback CTauriResponseHandler
 * @param {CModuleResponse} response The parsed backend response.
 * @returns {void}
 */

/** @type {boolean} */
let is_initialized = false;

/** @type {(() => void) | null} */
let unlisten_response = null;

/** @type {CTauriResponseHandler | null} */
let event_handler = null;

/** @type {number} */
let next_request_id = 0;

/**
 * Pending blocking one-off requests keyed by unique `request_id`.
 * @type {Map<string, {resolve: (res: CModuleResponse) => void, timer_id: any}>}
 */
const pending_sync = new Map();

// ============================================================================
// [HELPER FUNCTIONS] =========================================================
// ============================================================================

/**
 * Resolves the global Tauri v2 invoke function (`withGlobalTauri: true`).
 * @returns {(cmd: string, args?: Record<string, any>) => Promise<any>}
 */
function get_tauri_invoke() {
  const invoke =
    globalThis?.__TAURI_INTERNALS__?.invoke ??
    globalThis?.__TAURI__?.core?.invoke;

  if (typeof invoke !== "function") {
    throw new CModuleError(
      `${CModuleError.UNSUPPORTED_RUNTIME}: Tauri runtime is not active.`
    );
  }
  return invoke;
}

/**
 * Resolves the global Tauri v2 event listener (`withGlobalTauri: true`).
 * @returns {(event: string, handler: (evt: any) => void) => Promise<() => void>}
 */
function get_tauri_listen() {
  const listen = globalThis?.__TAURI__?.event?.listen;
  if (typeof listen !== "function") {
    throw new CModuleError(
      `${CModuleError.UNSUPPORTED_RUNTIME}: Tauri event API is not active. Ensure 'withGlobalTauri: true' is set in tauri.conf.json.`
    );
  }
  return listen;
}

/**
 * Routes an incoming `"codemelted://response"` event payload from Rust to either
 * a matching blocking waiter (by `request_id`) or the registered `rx_handler`.
 * @param {any} evt The Tauri event object containing `evt.payload`.
 * @returns {void}
 */
function on_rust_response(evt) {
  /** @type {CModuleResponse} */
  let response;
  try {
    response = new CModuleResponse(evt?.payload);
  } catch (err) {
    response = new CModuleResponse({
      request_id: null,
      module_request: "",
      error: `Malformed Tauri response payload: ${err}`,
      value: null,
    });
  }

  const req_id = response.request_id();

  // 1. Exact correlation match for a blocking one-off caller
  if (req_id !== null && pending_sync.has(req_id)) {
    const waiter = pending_sync.get(req_id);
    pending_sync.delete(req_id);
    if (waiter) {
      if (waiter.timer_id !== null) {
        globalThis.clearTimeout(waiter.timer_id);
      }
      waiter.resolve(response);
      return;
    }
  }

  // 2. Otherwise deliver to the required rx_handler
  if (typeof event_handler === "function") {
    event_handler(response);
  }
}

// ============================================================================
// [PUBLIC API] ===============================================================
// ============================================================================

/**
 * Determines whether the ES6 module is executing inside a Tauri v2 WebView.
 * @returns {boolean} `true` if Tauri globals are detected, `false` otherwise.
 * @example
 * if (tauri_available()) {
 *   await tauri_init({ rx_handler: (res) => console.log(res.value()) });
 * }
 */
export function tauri_available() {
  return Boolean(
    typeof globalThis !== "undefined" &&
    (globalThis.__TAURI_INTERNALS__ || globalThis.__TAURI__)
  );
}

/**
 * Initializes the Tauri v2 bridge by registering the response handler,
 * subscribing to `"codemelted://response"` events, and ensuring the Rust
 * worker thread pool is active.
 * @param {object} params Named initialization parameters.
 * @param {CTauriResponseHandler} params.rx_handler Handler invoked for
 * non-blocking (`async: true`) and unsolicited backend responses.
 * @returns {Promise<void>}
 * @example
 * await tauri_init({
 *   rx_handler: (res) => {
 *     console.log("Async response:", res.module_request(), res.value());
 *   }
 * });
 */
export async function tauri_init({ rx_handler }) {
  try {
    json_check_type({ type: "function", data: rx_handler, should_throw: true });

    if (is_initialized) {
      throw new CModuleError(
        `${CModuleError.MISUSE}: tauri_init() has already been called.`
      );
    }

    const invoke = get_tauri_invoke();
    const listen = get_tauri_listen();

    event_handler = rx_handler;
    unlisten_response = await listen("codemelted://response", on_rust_response);

    // CModuleErrorCode: 0 = Success, 7 = ModuleAlreadyInitialized
    const status = await invoke("codemelted_init");
    if (status !== 0 && status !== 7) {
      event_handler = null;
      if (unlisten_response) {
        unlisten_response();
        unlisten_response = null;
      }
      throw new CModuleError(
        `tauri_init() failed with CModuleErrorCode: ${status}`
      );
    }

    is_initialized = true;
  } catch (err) {
    CModuleError.handle_error(err);
    throw new CModuleError("tauri_init() error.", err);
  }
}

/**
 * Dispatches a self-describing request (`{ request_id, module_request, data }`)
 * to the `codemelted.rs` worker pool over Tauri IPC.
 *
 * - **`async = false` (default):** Assigns a unique `request_id`, awaits the
 *   matching `"codemelted://response"` from the Rust worker pool, and resolves
 *   with a {@link CModuleResponse} without invoking `rx_handler`.
 * - **`async = true`:** Schedules the job on the Rust worker pool and
 *   resolves immediately with a scheduled {@link CModuleResponse} (`value: true`).
 *   Completion is delivered to the `rx_handler` registered in
 *   {@link tauri_init}.
 *
 * @param {object} params Named request parameters.
 * @param {string} params.module_request Target Rust domain operation identifier
 * (e.g., `"ConsoleWriteLn"`).
 * @param {any} [params.data=null] Payload object matching the target domain
 * request schema.
 * @param {boolean} [params.async=false] When `true`, returns immediately after
 * scheduling without waiting for the worker response.
 * @param {number} [params.timeout_ms=0] Optional timeout in milliseconds for
 * blocking calls (`async = false`). `0` disables timeout.
 * @param {string | null} [params.request_id=null] Optional custom correlation
 * ID (primarily useful when tracking `async = true` responses in `rx_handler`).
 * @returns {Promise<CModuleResponse>}
 * @example
 * // 1. One-off blocking-style request (exact correlation via request_id)
 * const res = await tauri_request({
 *   module_request: "ConsoleWriteLn",
 *   data: { message: "Hello from Tauri!" }
 * });
 * if (!res.is_error()) {
 *   console.log(res.value());
 * }
 *
 * // 2. Non-blocking background dispatch (delivered to rx_handler)
 * await tauri_request({
 *   module_request: "ConsoleWriteLn",
 *   data: { message: "Fire and forget!" },
 *   async: true,
 *   request_id: "job-42"
 * });
 */
export async function tauri_request({
  module_request,
  data = null,
  async: is_async = false,
  timeout_ms = 0,
  request_id = null,
}) {
  try {
    json_check_type({ type: "string", data: module_request, should_throw: true });
    json_check_type({ type: "boolean", data: is_async, should_throw: true });
    json_check_type({ type: "number", data: timeout_ms, should_throw: true });
    if (request_id !== null) {
      json_check_type({ type: "string", data: request_id, should_throw: true });
    }

    if (!is_initialized) {
      throw new CModuleError(
        `${CModuleError.MISUSE}: tauri_init() must be called before tauri_request().`
      );
    }

    const invoke = get_tauri_invoke();

    // Non-blocking fire-and-forget / event-driven mode
    if (is_async) {
      const req = {
        ...(request_id !== null ? { request_id } : {}),
        module_request,
        data,
      };
      const status = await invoke("codemelted_request", { req });
      if (status !== 0) {
        return new CModuleResponse({
          request_id,
          module_request,
          error: `codemelted_request failed with CModuleErrorCode: ${status}`,
          value: null,
        });
      }
      return new CModuleResponse({
        request_id,
        module_request,
        error: null,
        value: true,
      });
    }

    // One-off request/response mode: generate unique correlation ID and
    // register waiter BEFORE invoking IPC.
    next_request_id += 1;
    const req_id = request_id ?? `tauri_${next_request_id}`;
    const req = {
      request_id: req_id,
      module_request,
      data,
    };

    return await new Promise((resolve) => {
      let timer_id = null;
      const waiter = { resolve, timer_id };

      if (timeout_ms > 0) {
        timer_id = globalThis.setTimeout(() => {
          pending_sync.delete(req_id);
          resolve(
            new CModuleResponse({
              request_id: req_id,
              module_request,
              error: `Request '${module_request}' (${req_id}) timed out after ${timeout_ms}ms.`,
              value: null,
            })
          );
        }, timeout_ms);
        waiter.timer_id = timer_id;
      }

      pending_sync.set(req_id, waiter);

      invoke("codemelted_request", { req })
        .then((status) => {
          if (status !== 0) {
            pending_sync.delete(req_id);
            if (waiter.timer_id !== null) {
              globalThis.clearTimeout(waiter.timer_id);
            }
            resolve(
              new CModuleResponse({
                request_id: req_id,
                module_request,
                error: `codemelted_request failed with CModuleErrorCode: ${status}`,
                value: null,
              })
            );
          }
        })
        .catch((err) => {
          pending_sync.delete(req_id);
          if (waiter.timer_id !== null) {
            globalThis.clearTimeout(waiter.timer_id);
          }
          resolve(
            new CModuleResponse({
              request_id: req_id,
              module_request,
              error: String(err),
              value: null,
            })
          );
        });
    });
  } catch (err) {
    CModuleError.handle_error(err);
    throw new CModuleError("tauri_request() error.", err);
  }
}

/**
 * Tears down the `"codemelted://response"` listener, resolves any pending
 * waiters with a shutdown error, and shuts down the Rust worker pool.
 * @returns {Promise<void>}
 * @example
 * await tauri_shutdown();
 */
export async function tauri_shutdown() {
  try {
    if (!is_initialized) {
      return;
    }

    if (unlisten_response) {
      unlisten_response();
      unlisten_response = null;
    }

    for (const [req_id, waiter] of pending_sync) {
      if (waiter.timer_id !== null) {
        globalThis.clearTimeout(waiter.timer_id);
      }
      waiter.resolve(
        new CModuleResponse({
          request_id: req_id,
          module_request: "",
          error: "Tauri bridge shutdown.",
          value: null,
        })
      );
    }
    pending_sync.clear();
    event_handler = null;
    is_initialized = false;

    const invoke = get_tauri_invoke();
    await invoke("codemelted_shutdown");
  } catch (err) {
    CModuleError.handle_error(err);
    throw new CModuleError("tauri_shutdown() error.", err);
  }
}