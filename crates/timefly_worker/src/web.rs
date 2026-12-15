//! The worker's entry points for `packaging/web/region-worker.js`: one [`Engine`] per worker.

use std::cell::RefCell;

use wasm_bindgen::prelude::wasm_bindgen;

use super::{Engine, now_ms};

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::new(Engine::new());
}

fn array(replies: Vec<Vec<u8>>) -> js_sys::Array {
    replies
        .into_iter()
        .map(|r| js_sys::Uint8Array::from(r.as_slice()))
        .collect()
}

/// Takes one message from the game; the replies to send back at once.
#[wasm_bindgen]
pub fn receive(bytes: &[u8]) -> js_sys::Array {
    array(ENGINE.with_borrow_mut(|e| e.receive(bytes)))
}

/// Works for about `budget_ms`; the replies to send back.
#[wasm_bindgen]
pub fn run(budget_ms: f64) -> js_sys::Array {
    array(ENGINE.with_borrow_mut(|e| e.run_for(budget_ms, &now_ms)))
}

/// Whether work is queued or running.
#[wasm_bindgen]
pub fn busy() -> bool {
    ENGINE.with_borrow(Engine::busy)
}
