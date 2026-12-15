const enc = new TextEncoder();
const dec = new TextDecoder();

let wasm = null;

export async function loadWasm() {
  if (wasm) return wasm;
  const resp = await fetch('pkg/wb_wasm.wasm');
  if (!resp.ok) {
    throw new Error('WASM nicht gefunden (bitte scripts/build-wasm.sh ausführen)');
  }
  const { instance } = await WebAssembly.instantiateStreaming(resp, {});
  wasm = instance.exports;
  return wasm;
}

function readResult() {
  const ptr = wasm.wb_result_ptr();
  const len = wasm.wb_result_len();
  const bytes = new Uint8Array(wasm.memory.buffer, ptr, len);
  return JSON.parse(dec.decode(bytes));
}

function withStr(str, fn) {
  const bytes = enc.encode(str);
  const ptr = wasm.wasm_alloc(bytes.length || 1);
  if (bytes.length > 0) {
    new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
  }
  try {
    return fn(ptr, bytes.length);
  } finally {
    wasm.wasm_free(ptr, bytes.length || 1);
  }
}

export function listProviders() {
  const rc = wasm.wb_list_providers();
  const data = readResult();
  if (rc !== 0) throw new Error(data.error || 'Provider konnten nicht geladen werden');
  return data;
}

export function getCatalog(providerId) {
  const rc = withStr(providerId, (p, n) => wasm.wb_catalog(p, n));
  const data = readResult();
  if (rc !== 0) throw new Error(data.error || 'Katalogfehler');
  return data;
}

export function getDocs(providerId) {
  const rc = withStr(providerId, (p, n) => wasm.wb_docs(p, n));
  const data = readResult();
  if (rc !== 0) throw new Error(data.error || 'Dokumentationsfehler');
  return data;
}

export function lintSource(providerId, source) {
  const rc = withStr(providerId, (pp, pn) =>
    withStr(source, (sp, sn) => wasm.wb_lint(pp, pn, sp, sn))
  );
  const data = readResult();
  if (rc !== 0) throw new Error(data.error || 'Lint-Fehler');
  return data;
}

export function completeSource(providerId, source, line, col) {
  const rc = withStr(providerId, (pp, pn) =>
    withStr(source, (sp, sn) => wasm.wb_complete(pp, pn, sp, sn, line, col))
  );
  const data = readResult();
  if (rc !== 0) throw new Error(data.error || 'Vervollständigungsfehler');
  return data;
}

export function createSession(providerId, source) {
  const handle = withStr(providerId, (pp, pn) =>
    withStr(source, (sp, sn) => wasm.wb_session_create(pp, pn, sp, sn))
  );
  const state = readResult();
  if (handle === 0) throw new Error(state.error || 'Sitzung fehlgeschlagen');
  return { handle, state };
}

export function stepSession(handle, maxSteps) {
  const rc = wasm.wb_session_step(handle, maxSteps);
  const state = readResult();
  if (rc !== 0) throw new Error(state.error || 'Ausführungsfehler');
  return state;
}

export function destroySession(handle) {
  if (handle && wasm) {
    wasm.wb_session_destroy(handle);
  }
}

export function decodeSourceBytes(buf) {
  let bytes = new Uint8Array(buf);
  if (bytes.length >= 3 && bytes[0] === 0xef && bytes[1] === 0xbb && bytes[2] === 0xbf) {
    bytes = bytes.subarray(3);
  }
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  } catch {
    return new TextDecoder('windows-1252').decode(bytes);
  }
}
