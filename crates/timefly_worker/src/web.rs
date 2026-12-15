//! The worker's entry points for `packaging/web/region-worker.js`: one [`Engine`] per worker.

use std::cell::{Cell, RefCell};

use timefly_core::worldgen::remote::FromWorker;

use wasm_bindgen::prelude::wasm_bindgen;

use super::{Engine, now_ms};

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::new(Engine::new());
    /// The wasm memory last reported to the game.
    static REPORTED: Cell<u64> = const { Cell::new(0) };
}

/// The replies plus, when the worker's wasm memory grew since the last report, a
/// [`FromWorker::Memory`] for the game's reports.
fn array(mut replies: Vec<Vec<u8>>) -> js_sys::Array {
    let bytes = core::arch::wasm32::memory_size(0) as u64 * 65_536;
    if bytes > REPORTED.get() {
        REPORTED.set(bytes);
        replies.push(FromWorker::Memory { bytes }.to_bytes());
    }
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
