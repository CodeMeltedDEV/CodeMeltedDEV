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
// =============================================================================
// [DATA IMPLEMENTATION] =======================================================
// =============================================================================

/**
 * Identifies the event handled via the fired {@link CProtocolEvent} handled
 * via the {@link CProtocolEventHandler} callback when a protocol is opened.
 * @readonly
 * @enum {string}
 * @property {string} Close Signifies an onclose listener received an
 * CloseEvent.
 * @property {string} Error Signifies an onerror listener received an
 * ErrorEvent.
 * @property {string} Message Signifies a onmessage listener received a
 * MessageEvent that contains received data via its data property
 * @property {string} MessageError Signifies a onmessageerror listener
 * received MessageEvent containing an error accessible via its data
 * property.
 * @property {string} ModuleError Signifies an unhandled error occurred
 * where one was not expected. It will be treated as a ModuleError as it
 * should not occur with the protocols and either means developer is not
 * doing something properly within the protocol or a bug exists with the
 * module itself that requires a GitHub Issue to be filed.
 * @property {string} Open Signifies a {@link CProtocol} has opened a
 * connection to a distant system.
 */
export const PROTOCOL_EVENT = Object.freeze({
  Close: "close",
  Error: "error",
  Message: "message",
  MessageError: "message_error",
  ModuleError: "module_error",
  Open: "open",
});

/**
 * Provides the different asynchronous {@link CProtocol} that can be created
 * via the codemelted modules.
 * @readonly
 * @enum {string}
 * @property {string} Audio
 * @property {string} BroadcastChannel
 * @property {string} Bluetooth
 * @property {string} EventSource
 * @property {string} Gamepad
 * @property {string} MIDI
 * @property {string} Orientation
 * @property {string} Timer Supports the creation of the
 *  {@link CTimerProtocol}
 * @property {string} SerialPort
 * @property {string} TextToSpeech
 * @property {string} USB
 * @property {string} WebSocket
 * @property {string} WebRTC
 * @property {string} WebTransport
 * @property {string} Worker Supports the creation of the
 *  {@link CWorkerProtocol}
 */
export const PROTOCOL_TYPE = Object.freeze({
  Audio: "audio",
  Bluetooth: "bluetooth",
  BroadcastChannel: "broadcast_channel",
  EventSource: "event_source",
  Gamepad: "gamepad",
  MIDI: "midi",
  Orientation: "orientation",
  Timer: "timer",
  SerialPort: "serial_port",
  TextToSpeech: "text_to_speech",
  USB: "usb",
  WebSocket: "web_socket",
  WebRTC: "web_rtc",
  WebTransport: "web_transport",
  Worker: "worker",
});

/**
 * Class that represents any codemelted.js API violations or caught exceptions
 * that were not handled properly as this module is intended to never throw
 * so any "unknown / unhandled" exception is either an API violation or an
 * exception not properly handled by this module.
 */
export class CModuleError extends Error {
  /**
   * Identifies a misuse of the module API.
   * @readonly
   * @type {string}
   */
  static get MISUSE() { return "Module logic was not used properly!"; }

  /**
   * Identifies a not implemented feature of the module.
   * @readonly
   * @type {string}
   */
  static get NOT_IMPLEMENTED() { return "NOT IMPLEMENTED!"; }

  /**
   * Identifies an unexpected parameter type with a module function call.
   * @readonly
   * @type {string}
   */
  static get TYPE_VIOLATION() { return "Data was not an expected data type!"; }

  /**
   * Identifies an unsupported JavaScript runtime was called with a public
   * function.
   * @readonly
   * @type {string}
   */
  static get UNSUPPORTED_RUNTIME() {return "Unsupported JavaScript Runtime!"; }

  /**
   * Utility function to chain together a stack trace of module API failures.
   * @param {any} err The error caught to log and rethrow.
   */
  static handle_error(err) {
    console.error("codemelted.js module error encountered.", err);
  }

  static check_runtime() {
    const valid_runtime = "HTMLElement" in globalThis ||
      "WorkerGlobalScope" in globalThis;
    if (!valid_runtime) {
      throw new CModuleError(CModuleError.UNSUPPORTED_RUNTIME);
    }
  }

  /**
   * Provides custom printout of the module error providing the name, message,
   * and stack_trace to chain together the call failure sequence.
   * @override
   * @returns {string}
   */
  toString() {
    const name = this.name ? this.name : "UnknownError";
    const msg = this.message ? this.message : "unknown message";
    const stack_trace = this.stack ? this.stack : "no stack trace";
    return `${name}: ${msg}\n${stack_trace}`;
  }

  /**
   * Constructor for the module error.
   * @param {string} message The module API violation.
   * @param {any} [cause] Capture a chaining of failure detections to create
   * a stack trace for debugging.
   */
  constructor(message, cause) {
    super(message, cause ? {cause: cause} : undefined);
    if ("captureStackTrace" in Error) {
      // @ts-ignore Check above ensures this will work.
      Error.captureStackTrace(this, CModuleError);
    }
  }
}

/**
 * Provides a result where either the value or the error can be signaled for
 * later usage. A better construct then throwing exceptions and is adapted
 * from Rust programming concepts.
 * @template T The data type that will be held by the value().
 */
export class CResult {
  /** @type {string | Error | null} */
  #error;
  /** @type {T?} */
  #value;

  /**
   * Holds any error message associated with a failed transaction request.
   * @returns {string | Error | null}
   */
  error() { return this.#error; }

  /**
   * Signals whether an error was captured or not.
   * @returns {boolean}
   */
  is_error() { return this.error() != null; }

  /**
   * Signals the transaction completed with no errors.
   * @returns {boolean}
   */
  is_ok() { return !this.is_error(); }

  /**
   * Hold the value of the given result or nothing if the CResult is
   * being used to signal there was no error.
   * @returns {T?}
   */
  value() { return this.#value; }

  /**
   * Constructor for the class.
   * @param {object} params The named parameters for the object.
   * @param {T?} [params.value] The value associated with the result.
   * @param {any} [params.error] The error associated with the result.
   */
  constructor({value = null, error = null} = {}) {
    try {
      if (value && error) {
        throw new CModuleError(CModuleError.MISUSE);
      }
      this.#value = value;
      if (error instanceof Error || typeof error === "string") {
        this.#error = error;
      } else if (typeof error === "object" && error != null) {
        this.#error = JSON.stringify(error);
      } else {
        // Assumed to be null at this point
        this.#error = error;
      }
    } catch (err) {
      CModuleError.handle_error(err);
      throw new CModuleError("CLogRecord construction error.", err);
    }
  }
}

// [PROTOCOL BASE DEFINITION] -------------------------------------------------

/**
 * An event handled by a currently opened {@link CProtocol}. The event is
 * handled via the {@link CProtocolEventHandler}.
 * @template T The event objects a protocol is working with.
 */
export class CProtocolEvent {
  /** @type {CProtocol<T>} */
  #protocol;
  /** @type {T} */
  #data;
  /** @type {PROTOCOL_EVENT} */
  #event_fired;

  /**
   * Identification of the protocol. Utilized for logging purposes.
   * @returns {CProtocol<T>}
   */
  protocol() { return this.#protocol; }

  /**
   * The data received by the event. Utilize the as_xxx() functions to
   * retrieve a specific data type for the given protocol_type().
   * @returns {T}
   */
  data() {return this.#data; }

  /**
   * Retrieves the event that was fired with the open protocol.
   * @returns {PROTOCOL_EVENT}
   */
  event_fired() { return this.#event_fired; }

  /**
   * Constructor for the event.
   * @param {object} params The named parameters.
   * @param {CProtocol<T>} params.protocol The protocol associated with the
   * event.
   * @param {any} params.data The data handled by the protocol.
   * @param {PROTOCOL_EVENT} params.event_fired The event that was handled.
   */
  constructor({protocol, data, event_fired}) {
    try {
      if (!(protocol instanceof CProtocol)) {
        throw new CModuleError(CModuleError.TYPE_VIOLATION);
      // @ts-ignore We are double checking value is assigned properly
      } else if (!Object.values(PROTOCOL_EVENT).includes(event_fired)) {
        throw new CModuleError(CModuleError.TYPE_VIOLATION);
      }
      this.#protocol = protocol;
      this.#data = data;
      this.#event_fired = event_fired;
    } catch (err) {
      CModuleError.handle_error(err);
      throw new CModuleError("CProtocolEvent construction error.", err);
    }
  }
}

/**
 * @template T The event objects the protocol event wraps.
 * @public
 * @callback CProtocolEventHandler  Supports the {@link CProtocol} for data
 * received as part of a protocol.
 * @param {CProtocolEvent<T>} evt The event handled by an open protocol.
 */

/**
 * Defines the "rules" for objects that will setup a protocol that directly
 * exchanges data with an external item, will continuously run until
 * terminated, requires the ability to know it is running, and get any
 * errors that have occurred during its run.
 * @template T
 */
export class CProtocol {
  /** @type {string} */
  #name;
  /** @type {CProtocolEventHandler<T>} */
  #rx_handler;
  /** @type {PROTOCOL_TYPE} */
  #type;

  /**
   * Helper function for the implementing protocols to report events.
   * @protected
   * @param {object} params The named parameters.
   * @param {PROTOCOL_EVENT} params.event_fired The event handled by the
   * protocol.
   * @param {any} params.data The data associated with the given event.
   */
  report({event_fired, data}) {
    const evt = new CProtocolEvent({
      protocol: this,
      data: data,
      event_fired: event_fired,
    });
    this.#rx_handler(evt);
  }

  /**
   * A log identification.
   * @returns {string}
   */
  name() { return this.#name; }

  /**
   * Identifies the type of protocol.
   * @returns {PROTOCOL_TYPE}
   */
  type() { return this.#type; }

  /**
   * Posts a given message to the given implementing protocol.
   * @param {any} [data] The data to post for the given protocol.
   * @returns {void}
   */
  post_message(data) {
    throw new CModuleError(`${CModuleError.NOT_IMPLEMENTED} - ${data}`);
  }

  /**
   * Terminates the given protocol.
   * @returns {void}
   */
  terminate() {
    throw new CModuleError(CModuleError.NOT_IMPLEMENTED);
  }

  /**
   * Constructor for the class.
   * @param {object} params The named parameters.
   * @param {string} params.name The name to associate with the
   * protocol for logging purposes.
   * @param {CProtocolEventHandler<T>} params.rx_handler The callback for
   * received data.
   * @param {PROTOCOL_TYPE} params.type The type of protocol.
   */
  constructor({name, rx_handler, type}) {
    try {
      if (typeof name !== "string" || typeof type !== "string" ||
          typeof rx_handler !== "function") {
        throw new CModuleError(CModuleError.TYPE_VIOLATION)
      }
      this.#name = name;
      this.#rx_handler = rx_handler;
      this.#type = type;
    } catch (err) {
      CModuleError.handle_error(err);
      throw new CModuleError("CProtocol construction error.", err);
    }
  }
}
