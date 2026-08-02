/**
 * Throwaway probe: proves the code-scanning ruleset rule can block a pull
 * request. Deleted as soon as the gate is observed going red.
 *
 * The connection below is deliberately a plaintext ws:// URL, which trips
 * Semgrep's detect-insecure-websocket at error level.
 */
export function probeInsecureWebSocket(): WebSocket {
  return new WebSocket("ws://example.com/probe");
}
