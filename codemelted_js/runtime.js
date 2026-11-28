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

import {
  json_check_type
} from "./json.js";

import {
  CModuleError
} from "./types.js";

// =============================================================================
// [DATA IMPLEMENTATION] =======================================================
// =============================================================================

/**
 * Determines if a particular object, function, or feature is available
 * within the current runtime supporting the {@link runtime_available}
 * function.
 * @readonly
 * @enum {string}
 * @property {string} AskRuntime When performing a search for a specific
 * definition on a particular object or globalThis namespace.
 * @property {string} Audio Determines if audio is available in the
 * runtime.
 * @property {string} Beacon Determines if the network_beacon is available
 * to the runtime.
 * @property {string} BroadcastChannel Determines if a BroadcastChannel
 * protocol is available.
 * @property {string} Browser Determine if the runtime is a Web Browser.
 * @property {string} Bluetooth Determines if bluetooth is available.
 * @property {string} Clipboard Determines if copy and paste are available.
 * @property {string} CookieStore Determines if cookie store is
 * available to the runtime.
 * @property {string} EventSource Determines if an EventSource protocol
 * is available.
 * @property {string} IFrame Determines if a web site is running under
 * an iframe or not.
 * @property {string} LocalStorage Determines if local storage is
 * available to the runtime.
 * @property {string} Midi Determines if MIDI devices are available.
 * @property {string} Open Determines if ui_open is available to the
 * runtime.
 * @property {string} Orientation Determines if Orientation is available
 * (i.e. GPS and 3D space device orientation.)
 * @property {string} Print Determines if the print function exists on
 * globalThis or not.
 * @property {string} Pwa Determines if the browser window represents an
 * installed Progressive Web Application.
 * @property {string} SerialPort Determines if SerialPort protocols are
 * available.
 * @property {string} SecureContext indicating whether the current context
 * is secure (true) or not (false).
 * @property {string} Share Determines if sharing is available to the
 * runtime.
 * @property {string} SessionStorage Determines if session storage is
 * available to the runtime.
 * @property {string} TextToSpeech Determines if text-to-speech is
 * available to the runtime.
 * @property {string} TouchEnabled Identifies if the browser is accessible
 * via a touch device.
 * @property {string} Usb Determines if USB is available to the runtime.
 * @property {string} Vibrate Determines if the vibrate function is
 * available to the runtime.
 * @property {string} WebRTC Determines if WebRTC is available to the
 * runtime.
 * @property {string} WebSocket Determines if WebSocket is available to the
 * runtime.
 * @property {string} WebTransport Determines if WebTransport is available to
 * the runtime.
 * @property {string} WorkerAvailable Determines if a Worker can be created
 * with the runtime.
 * @property {string} WorkerRuntime Determines if the runtime is a Worker
 * runtime.
 */
export const AVAILABILITY_REQUEST = Object.freeze({
  AskRuntime: "ask_runtime",
  Audio: "audio",
  Beacon: "beacon",
  BroadcastChannel: "broadcast_channel",
  Browser: "browser",
  Bluetooth: "bluetooth",
  Clipboard: "clipboard",
  CookieStore: "cookie_store",
  EventSource: "event_source",
  IFrame: "iframe",
  LocalStorage: "local_storage",
  Midi: "midi",
  Open: "open",
  Orientation: "orientation",
  Print: "print",
  Pwa: "pwa",
  SerialPort: "serial_port",
  SecureContext: "secure_context",
  SessionStorage: "session_storage",
  Share: "share",
  TextToSpeech: "text_to_speech",
  TouchEnabled: "touch_enabled",
  Usb: "usb",
  Vibrate: "vibrate",
  WebRTC: "web_rtc",
  WebSocket: "web_socket",
  WebTransport: "web_transport",
  WorkerAvailable: "worker_available",
  WorkerRuntime: "worker_runtime",
});

/**
 * Provides the request actions of the {@link runtime_event} function.
 * @readonly
 * @enum {string}
 * @property {string} Add Will provide ability to add event listeners.
 * @property {string} Remove Will provide the ability to remove event
 * listeners.
 */
export const EVENT_REQUEST = Object.freeze({
  Add: "add",
  Remove: "remove",
});

/**
 * Provides the request queries of the {@link runtime_query} function.
 * @readonly
 * @enum {string}
 * @property {string} CpuCount The number of CPUs available for
 * {@link CWorkerProtocol} to take advantage.
 * @property {string} Hostname The hostname running the website.
 * @property {string} Href The href of the page being hosted.
 * @property {string} Online Determines if the website has access to the
 * Internet.
 * @property {string} Search Will access any search parameters on the URL.
 */
export const QUERY_REQUEST = Object.freeze({
  CpuCount: "cpu_count",
  Hostname: "hostname",
  Href: "href",
  Online: "online",
  Search: "search",
});


/**
 * @callback CEventHandler The event handler utilized within a given
 * JavaScript runtime. This represents a global event handler that should
 * suffice any JavaScript event callback.
 * @param {Event} evt The event object that was triggered
 * @returns {void}
 */

// /**
//  * @private
//  */
// class CRuntimeBinding {

// }


// ============================================================================
// [PUBLIC API] ===============================================================
// ============================================================================

/**
 * Determines if a particular resources is available to the JavaScript runtime
 * the module was loaded into.
 * @param {object} params The named parameters.
 * @param {AVAILABILITY_REQUEST} params.request The item to query about the runtime.
 * @param {string} [params.name = ""] An additional name to aid in the query.
 * @param {object} [params.obj = globalThis] The object to check for a given
 * named feature. Only valid with the {@link AVAILABILITY_REQUEST.AskRuntime}
 * request.
 * @returns {boolean}
 * @example
 * // Determine if this is the Worker runtime
 * if (runtime_available({request AVAILABILITY_REQUEST.WorkerRuntime})) {
 *   // Do Worker related things.
 * }
 *
 * // Ask runtime about a particular thing globally
 * // Can also specify the obj property to check on a given object.
 * // NOTE: "serial" is predefined ask. Just using as an example.
 * if (runtime_available({
 *     request: AVAILABILITY_REQUEST.AskRuntime,
 *     name: "serial"})) {
 *   // Do serial things
 * }
 */
export function runtime_available({request, name="", obj = globalThis}) {
  /**
   * Internal lookup function.
   * @private
   * @param {object} params The named parameters.
   * @param {string} params.property The property to look up.
   * @param {object} [params.obj=globalThis] The object to check.
   * @returns  true if defined, false otherwise.
   */
  const is_available = ({property, obj = globalThis}) => {
    json_check_type({type: "object", data: obj, should_throw: true});
    json_check_type({type: "string", data: property, should_throw: true});
    let available = false;
    if (json_check_type({type: "object", data: obj})) {
      available = property in obj;
    }
    return available;
  };

  try {
    switch (request) {
      case AVAILABILITY_REQUEST.AskRuntime:
        return is_available({property: name, obj: obj});
      case AVAILABILITY_REQUEST.Audio:
        return is_available({property: "HTMLAudioElement"});
      case AVAILABILITY_REQUEST.Beacon:
        return is_available({
          property: "sendBeacon",
          obj: globalThis["navigator"]
        });
      case AVAILABILITY_REQUEST.Bluetooth:
        return is_available({property: "bluetooth",
                           obj: globalThis["navigator"]});
      case AVAILABILITY_REQUEST.BroadcastChannel:
        return is_available({property: "BroadcastChannel"});
      case AVAILABILITY_REQUEST.Browser:
        return is_available({property: "HTMLElement"}) &&
          !is_available({property: "process"}) &&
          !is_available({property: "WorkerGlobalScope"});
      case AVAILABILITY_REQUEST.Clipboard:
        return is_available({
          property: "clipboard",
          obj: globalThis["navigator"]
        });
      case AVAILABILITY_REQUEST.CookieStore:
        return is_available({property: "cookieStore"});
      case AVAILABILITY_REQUEST.EventSource:
        return is_available({property: "EventSource"});
      case AVAILABILITY_REQUEST.LocalStorage:
        return is_available({property: "localStorage"});
      case AVAILABILITY_REQUEST.IFrame:
        try {
          if (is_available({property: "process"}) ||
              is_available({property: "WorkerGlobalScope"}))
          {
            return false;
          }
          return globalThis.self === globalThis.top;
        } catch {
          return false;
        }
      case AVAILABILITY_REQUEST.Midi:
        return is_available({
          property: "requestMIDIAccess",
          obj: globalThis["navigator"]
        });
      case AVAILABILITY_REQUEST.Open:
        return is_available({property: "open"});
      case AVAILABILITY_REQUEST.Orientation:
        return is_available({
          property: "geolocation",
          obj: globalThis["navigator"]
        });
      case AVAILABILITY_REQUEST.Print:
        return is_available({
          property: "print"
        });
      case AVAILABILITY_REQUEST.Pwa:
        return is_available({property: "matchMedia"}) &&
          globalThis.matchMedia("(display-mode: standalone)"
        ).matches;
      case AVAILABILITY_REQUEST.SecureContext:
        return is_available({property: "isSecureContext"}) &&
          globalThis.isSecureContext;
      case AVAILABILITY_REQUEST.SerialPort:
        return is_available({
          property: "serial",
          obj: globalThis["navigator"]
        });
      case AVAILABILITY_REQUEST.SessionStorage:
        return is_available({property: "sessionStorage"});
      case AVAILABILITY_REQUEST.Share:
        return is_available({
          property: "share",
          obj: globalThis["navigator"]
        });
      case AVAILABILITY_REQUEST.TextToSpeech:
        return is_available({property: "SpeechSynthesisUtterance"});
      case AVAILABILITY_REQUEST.TouchEnabled:
        return is_available({
          property: "maxTouchPoints",
          obj: globalThis["navigator"]
        }) &&
          globalThis.navigator.maxTouchPoints > 0;
      case AVAILABILITY_REQUEST.Usb:
        return is_available({
          property: "usb",
          obj: globalThis["navigator"]
        });
      case AVAILABILITY_REQUEST.Vibrate:
        return is_available({
          property: "vibrate",
          obj: globalThis["navigator"]
        });
      case AVAILABILITY_REQUEST.WebRTC:
        return is_available({property: "RTCPeerConnection"});
      case AVAILABILITY_REQUEST.WebSocket:
        return is_available({property: "WebSocket"});
      case AVAILABILITY_REQUEST.WebTransport:
        return is_available({property: "WebTransport"});
      case AVAILABILITY_REQUEST.WorkerAvailable:
        return is_available({property: "Worker"});
      case AVAILABILITY_REQUEST.WorkerRuntime:
        return is_available({property: "WorkerGlobalScope"});
      default:
        throw new CModuleError(CModuleError.MISUSE);
    }
  } catch (err) {
    CModuleError.handle_error(err);
    throw new CModuleError("runtime_available() error.", err);
  }
}

/**
 * Adds or removes an event handler to the JavaScript runtime or
 * individual element.
 * @param {object} params The named parameters.
 * @param {EVENT_REQUEST} params.request The request to carry out.
 * @param {string} params.type The event handler identifier.
 * @param {CEventHandler} params.handler The
 * handler called when the identified event is triggered or being removed.
 * @param {EventTarget} [params.target=globalThis] The element to attach an
 * event handler to if it supports it.
 * @returns {void}
 * @example
 * // Listen for browser messages.
 * let message_handler = (evt) => {
 *   // Does something
 * };
 * runtime_event({
 *   request: EVENT_REQUEST.Add,
 *   type: "message",
 *   handler: message_handler,
 * });
 *
 * // Then on app cleanup, remove the listener
 * runtime_event({
 *   request: EVENT_REQUEST.Remove,
 *   type: "message",
 *   handler: message_handler,
 * });
 */
export function runtime_event({
  request,
  type,
  handler,
  target = globalThis,
}) {
  try {
    const supported = runtime_available({
      request: AVAILABILITY_REQUEST.AskRuntime,
      name: "addEventListener",
      obj: target
    });
    if (!supported) {
      throw new CModuleError(CModuleError.UNSUPPORTED_RUNTIME);
    }
    json_check_type({type: "string", data: type, should_throw: true});
    json_check_type({
      type: "function",
      data: handler,
      count: 1,
      should_throw: true
    });
    if (request === "add") {
      target.addEventListener(type, handler);
    } else if (request === "remove") {
      target.removeEventListener(type, handler);
    } else {
      throw new CModuleError(CModuleError.MISUSE);
    }
  } catch (err) {
    CModuleError.handle_error(err);
    throw new CModuleError("runtime_event() error.", err);
  }
}

/**
 * <mark> UNDER DEVELOPMENT </mark>
 * @param {object} params The named params
 * @param {QUERY_REQUEST} params.request The query to carry out.
 * @param {string} [params.name] Optional name associated with some queries.
 * @returns {boolean | number | string} The returned value of the query. If an
 * item cannot be determined, then the minimum valid value is returned. So for
 * boolean results, it will be false, strings will be empty string, and
 * numbers the smallest valid value is returned.
 */
export function runtime_query({request, name}) {
  try {
    switch (request) {
      case QUERY_REQUEST.CpuCount:
        return runtime_available({
          request: AVAILABILITY_REQUEST.AskRuntime,
          name: "hardwareConcurrency",
          obj: globalThis["navigator"]
        })
          ? globalThis.navigator.hardwareConcurrency
          : 1;
      case QUERY_REQUEST.Online:
        return runtime_available({
          request: AVAILABILITY_REQUEST.AskRuntime,
          name: "onLine",
          obj: globalThis["navigator"]
        })
          ? globalThis.navigator.onLine
          : false;
      case QUERY_REQUEST.Hostname:
        return runtime_available({
          request: AVAILABILITY_REQUEST.AskRuntime,
          name: "location"
        })
          ? globalThis.location.hostname
          : "";
      case QUERY_REQUEST.Href:
        return runtime_available({
          request: AVAILABILITY_REQUEST.AskRuntime,
          name: "location"
        })
          ? globalThis.location.href
          : "";
      case QUERY_REQUEST.Search:
        return (new URLSearchParams(
          globalThis.location.search)
        ).get(name ?? "") ?? "";
      default:
        throw new CModuleError(CModuleError.MISUSE);
    }
  } catch (err) {
    CModuleError.handle_error(err);
    throw new CModuleError("runtime_query() error.", err);
  }
}
