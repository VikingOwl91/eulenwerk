//! Generische C-ABI für Eulenwerk im Browser.

use std::cell::RefCell;
use std::collections::HashMap;

use wb_core::json::{arr, esc};
use wb_core::RuntimeSession;
use wb_registry::{default_registry, ProviderRegistry};

struct Runtime {
    registry: ProviderRegistry,
    sessions: HashMap<u32, Box<dyn RuntimeSession>>,
    next_id: u32,
    result: Vec<u8>,
}

thread_local! {
    static RT: RefCell<Runtime> = RefCell::new(Runtime {
        registry: default_registry(),
        sessions: HashMap::new(),
        next_id: 1,
        result: Vec::new(),
    });
}

fn with_rt<T>(f: impl FnOnce(&mut Runtime) -> T) -> T {
    RT.with(|rt| f(&mut rt.borrow_mut()))
}

fn set_result(rt: &mut Runtime, s: String) {
    rt.result = s.into_bytes();
}

fn fail(rt: &mut Runtime, msg: &str) -> i32 {
    set_result(rt, format!("{{\"error\":{}}}", esc(msg)));
    -1
}

unsafe fn str_from<'a>(ptr: *const u8, len: usize) -> &'a str {
    if len == 0 {
        return "";
    }
    std::str::from_utf8(std::slice::from_raw_parts(ptr, len)).unwrap_or("")
}

#[no_mangle]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `ptr` und `len` müssen von einem früheren `wasm_alloc(len)` stammen.
#[no_mangle]
pub unsafe extern "C" fn wasm_free(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        drop(Vec::from_raw_parts(ptr, 0, len.max(1)));
    }
}

#[no_mangle]
pub extern "C" fn wb_result_ptr() -> *const u8 {
    with_rt(|rt| rt.result.as_ptr())
}

#[no_mangle]
pub extern "C" fn wb_result_len() -> usize {
    with_rt(|rt| rt.result.len())
}

#[no_mangle]
pub extern "C" fn wb_list_providers() -> i32 {
    with_rt(|rt| {
        let json = arr(rt.registry.list().iter().map(|i| i.to_json()));
        set_result(rt, json);
        0
    })
}

/// # Safety
/// `provider_ptr` zeigt auf `provider_len` gültige Bytes.
#[no_mangle]
pub unsafe extern "C" fn wb_catalog(provider_ptr: *const u8, provider_len: usize) -> i32 {
    let id = str_from(provider_ptr, provider_len);
    with_rt(|rt| match rt.registry.get(id).map(|p| p.catalog()) {
        Some(c) => {
            set_result(rt, arr(c.iter().map(|x| x.to_json())));
            0
        }
        None => fail(rt, &format!("Unbekannter Provider '{}'", id)),
    })
}

/// # Safety
/// `provider_ptr` zeigt auf `provider_len` gültige Bytes.
#[no_mangle]
pub unsafe extern "C" fn wb_docs(provider_ptr: *const u8, provider_len: usize) -> i32 {
    let id = str_from(provider_ptr, provider_len);
    with_rt(|rt| match rt.registry.get(id).map(|p| p.docs()) {
        Some(d) => {
            set_result(rt, d.to_json());
            0
        }
        None => fail(rt, &format!("Unbekannter Provider '{}'", id)),
    })
}

/// # Safety
/// Zeiger müssen gültige UTF-8-Bytes der jeweiligen Länge sein.
#[no_mangle]
pub unsafe extern "C" fn wb_lint(
    provider_ptr: *const u8,
    provider_len: usize,
    src_ptr: *const u8,
    src_len: usize,
) -> i32 {
    let id = str_from(provider_ptr, provider_len);
    let src = str_from(src_ptr, src_len);
    with_rt(|rt| match rt.registry.get(id).map(|p| p.parse_diagnostics(src)) {
        Some(diags) => {
            set_result(rt, arr(diags.iter().map(|d| d.to_json())));
            0
        }
        None => fail(rt, &format!("Unbekannter Provider '{}'", id)),
    })
}

/// # Safety
/// Zeiger müssen gültige UTF-8-Bytes der jeweiligen Länge sein.
#[no_mangle]
pub unsafe extern "C" fn wb_complete(
    provider_ptr: *const u8,
    provider_len: usize,
    src_ptr: *const u8,
    src_len: usize,
    line: u32,
    col: u32,
) -> i32 {
    let id = str_from(provider_ptr, provider_len);
    let src = str_from(src_ptr, src_len);
    with_rt(|rt| match rt.registry.get(id).map(|p| p.complete(src, line as usize, col as usize)) {
        Some(items) => {
            set_result(rt, arr(items.iter().map(|i| i.to_json())));
            0
        }
        None => fail(rt, &format!("Unbekannter Provider '{}'", id)),
    })
}

/// # Safety
/// Zeiger müssen gültige UTF-8-Bytes der jeweiligen Länge sein.
#[no_mangle]
pub unsafe extern "C" fn wb_session_create(
    provider_ptr: *const u8,
    provider_len: usize,
    src_ptr: *const u8,
    src_len: usize,
) -> u32 {
    let id = str_from(provider_ptr, provider_len);
    let src = str_from(src_ptr, src_len);
    with_rt(|rt| {
        let session = match rt.registry.get(id) {
            Some(p) => p.create_session(src),
            None => {
                fail(rt, &format!("Unbekannter Provider '{}'", id));
                return 0;
            }
        };
        let handle = rt.next_id;
        rt.next_id += 1;
        let json = session.state().to_json();
        rt.sessions.insert(handle, session);
        set_result(rt, json);
        handle
    })
}

#[no_mangle]
pub extern "C" fn wb_session_step(handle: u32, max_steps: u32) -> i32 {
    with_rt(|rt| {
        let json = match rt.sessions.get_mut(&handle) {
            Some(s) => s.step(max_steps as usize).to_json(),
            None => return fail(rt, "Unbekannte Sitzung"),
        };
        set_result(rt, json);
        0
    })
}

#[no_mangle]
pub extern "C" fn wb_session_state(handle: u32) -> i32 {
    with_rt(|rt| {
        let json = match rt.sessions.get(&handle) {
            Some(s) => s.state().to_json(),
            None => return fail(rt, "Unbekannte Sitzung"),
        };
        set_result(rt, json);
        0
    })
}

#[no_mangle]
pub extern "C" fn wb_session_destroy(handle: u32) -> i32 {
    with_rt(|rt| {
        if rt.sessions.remove(&handle).is_some() {
            set_result(rt, "{}".to_string());
            0
        } else {
            fail(rt, "Unbekannte Sitzung")
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result() -> String {
        with_rt(|rt| String::from_utf8(rt.result.clone()).unwrap())
    }

    #[test]
    fn abi_roundtrip() {
        assert_eq!(wb_list_providers(), 0);
        assert!(result().contains("\"id\":\"eos2\""));

        let p = b"eos2";
        assert_eq!(unsafe { wb_docs(p.as_ptr(), p.len()) }, 0);
        assert!(result().contains("\"sections\""));

        let src = b"k:Kreis\nk.radius := 4";
        assert_eq!(unsafe { wb_lint(p.as_ptr(), p.len(), src.as_ptr(), src.len()) }, 0);
        assert_eq!(result(), "[]");

        let comp_src = b"k:Kreis\nk.";
        assert_eq!(unsafe { wb_complete(p.as_ptr(), p.len(), comp_src.as_ptr(), comp_src.len(), 2, 3) }, 0);
        assert!(result().contains("radius"));

        let h = unsafe { wb_session_create(p.as_ptr(), p.len(), src.as_ptr(), src.len()) };
        assert!(h >= 1, "{}", result());
        assert_eq!(wb_session_step(h, 100), 0);
        assert!(result().contains("\"status\":\"finished\""));
        assert_eq!(wb_session_destroy(h), 0);
    }
}
