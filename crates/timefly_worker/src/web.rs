//! The worker's entry points for `packaging/web/region-worker.js`: one [`Engine`] per worker.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicUsize, Ordering};

use timefly_worldgen::remote::FromWorker;

use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

use super::{Disk, Engine, now_ms};

#[wasm_bindgen]
extern "C" {
    /// The worker's own clock: milliseconds since it started.
    #[wasm_bindgen(js_namespace = performance, js_name = now)]
    pub fn performance_now() -> f64;

    /// A file of the site's own on the player's disk, open in this worker alone.
    #[wasm_bindgen(js_name = FileSystemSyncAccessHandle)]
    pub type File;
    /// Both give how many bytes they moved, starting at `options.at`.
    #[wasm_bindgen(method, catch)]
    fn write(this: &File, bytes: &[u8], options: &JsValue) -> Result<f64, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn read(this: &File, bytes: &mut [u8], options: &JsValue) -> Result<f64, JsValue>;
    #[wasm_bindgen(method, catch)]
    fn truncate(this: &File, size: f64) -> Result<(), JsValue>;
}

/// The disk the script opened: a file for each slot.
struct Files {
    slots: Vec<File>,
    /// `{ at: 0 }`
    from_the_start: JsValue,
    /// Reusable `{ at: offset }` options object for streaming writes.
    at_options: JsValue,
}

impl Disk for Files {
    fn slots(&self) -> usize {
        self.slots.len()
    }

    fn write(&mut self, slot: usize, bytes: &[u8]) -> bool {
        // It throws when the browser's allowance is used up.
        self.slots[slot]
            .write(bytes, &self.from_the_start)
            .is_ok_and(|n| n == bytes.len() as f64)
    }

    fn write_at(&mut self, slot: usize, offset: usize, bytes: &[u8]) -> bool {
        let _ = js_sys::Reflect::set(&self.at_options, &"at".into(), &(offset as f64).into());
        self.slots[slot]
            .write(bytes, &self.at_options)
            .is_ok_and(|n| n == bytes.len() as f64)
    }

    fn read(&mut self, slot: usize, len: usize) -> Option<Vec<u8>> {
        let mut bytes = vec![0; len];
        let read = self.slots[slot].read(&mut bytes, &self.from_the_start);
        read.is_ok_and(|n| n == len as f64).then_some(bytes)
    }

    fn clear(&mut self, slot: usize) {
        // What stays is written over, or goes with the next visit.
        let _ = self.slots[slot].truncate(0.0);
    }
}

/// The worker's allocator, counting the bytes allocated now and their peak, so its memory
/// reports say what its wasm memory holds (wasm memory never shrinks, so it can't).
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

fn grew(by: usize) {
    let live = LIVE.fetch_add(by, Ordering::Relaxed) + by;
    PEAK.fetch_max(live, Ordering::Relaxed);
}

// SAFETY: every call goes straight to `System`; the counters only watch.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's layout, passed on.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's layout, passed on.
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: the caller's pointer and layout, passed on.
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller's pointer, layout and size, passed on.
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if !p.is_null() {
            if new_size >= layout.size() {
                grew(new_size - layout.size());
            } else {
                LIVE.fetch_sub(layout.size() - new_size, Ordering::Relaxed);
            }
        }
        p
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

thread_local! {
    static ENGINE: RefCell<Engine> = RefCell::new(Engine::new());
    /// The wasm memory last reported to the game.
    static REPORTED: Cell<u64> = const { Cell::new(0) };
    /// The engine's finished passes and regions at the last report.
    static FINISHED: Cell<u64> = const { Cell::new(0) };
}

/// The replies plus, when the worker's wasm memory grew or it finished a pass or region since
/// the last report, a [`FromWorker::Memory`] for the game's reports.
fn array(engine: &Engine, mut replies: Vec<Vec<u8>>) -> js_sys::Array {
    let bytes = core::arch::wasm32::memory_size(0) as u64 * 65_536;
    if bytes > REPORTED.get() || engine.finished() > FINISHED.get() {
        REPORTED.set(bytes.max(REPORTED.get()));
        FINISHED.set(engine.finished());
        let live = LIVE.load(Ordering::Relaxed);
        replies.push(
            FromWorker::Memory {
                bytes,
                live: live as u64,
                peak: PEAK.swap(live, Ordering::Relaxed) as u64,
                after: engine.last().to_owned(),
            }
            .to_bytes(),
        );
    }
    replies
        .into_iter()
        .map(|r| js_sys::Uint8Array::from(r.as_slice()))
        .collect()
}

/// Where this build of the game looks for the site's ready rivers, from its asset root. For the
/// site's build, which puts them there (`tools/dev/rivers-folder.mjs`).
#[wasm_bindgen]
pub fn rivers_folder() -> String {
    timefly_worldgen::ready::folder()
}

/// Takes one message from the game; the replies to send back at once.
#[wasm_bindgen]
pub fn receive(bytes: &[u8]) -> js_sys::Array {
    ENGINE.with_borrow_mut(|e| {
        let replies = e.receive(bytes);
        array(e, replies)
    })
}

/// Takes the files to keep regions in; the replies to send at once.
#[wasm_bindgen]
pub fn open_shelf(files: Vec<File>) -> js_sys::Array {
    let start = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&start, &"at".into(), &0.into());
    ENGINE.with_borrow_mut(|e| {
        let reply = e.open_shelf(Box::new(Files {
            slots: files,
            from_the_start: start.into(),
            at_options: js_sys::Object::new().into(),
        }));
        array(e, vec![reply])
    })
}

/// Works for about `budget_ms`; the replies to send back.
#[wasm_bindgen]
pub fn run(budget_ms: f64) -> js_sys::Array {
    ENGINE.with_borrow_mut(|e| {
        let replies = e.run_for(budget_ms, &now_ms);
        array(e, replies)
    })
}

/// Whether work is queued or running.
#[wasm_bindgen]
pub fn busy() -> bool {
    ENGINE.with_borrow(Engine::busy)
}
