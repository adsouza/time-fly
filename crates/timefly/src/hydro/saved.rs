//! Passes the browser worked out itself, kept for its next visit (`saved_passes.js`, the
//! browser's Cache Storage). A saved pass is this build's ([`ready::folder`]) and opens as a
//! shipped file does. The desktop game saves none: it works a pass out in 2 s.

use futures_channel::oneshot::Receiver;
use timefly_core::deep_time::YearsBp;
use timefly_core::hydrology::EraHydrology;
use timefly_worldgen::ready;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(module = "/src/hydro/saved_passes.js")]
extern "C" {
    #[wasm_bindgen(js_name = savedPass)]
    fn saved_pass(build: &str, url: &str) -> js_sys::Promise;
    #[wasm_bindgen(js_name = savePass)]
    fn save_pass(build: &str, url: &str, bytes: js_sys::Uint8Array) -> js_sys::Promise;
}

/// The build whose passes these are, and the name of the one at `age`.
fn names(age: YearsBp) -> (String, String) {
    let folder = ready::folder();
    let url = format!("{folder}/{}", ready::file_name(age));
    (folder, url)
}

/// Looks for the pass at `age`; the answer is `None` where there is none.
pub(super) fn look(age: YearsBp) -> Receiver<Option<Vec<u8>>> {
    let (sender, receiver) = futures_channel::oneshot::channel();
    let (build, url) = names(age);
    let found = saved_pass(&build, &url);
    wasm_bindgen_futures::spawn_local(async move {
        let bytes = match wasm_bindgen_futures::JsFuture::from(found).await {
            Ok(bytes) if !bytes.is_null() => Some(js_sys::Uint8Array::new(&bytes).to_vec()),
            _ => None,
        };
        let _ = sender.send(bytes);
    });
    receiver
}

/// Saves `era` in the background.
pub(super) fn keep(era: &EraHydrology) {
    let (build, url) = names(era.age);
    let bytes = js_sys::Uint8Array::from(&era.to_bytes()[..]);
    let saved = save_pass(&build, &url, bytes);
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wasm_bindgen_futures::JsFuture::from(saved).await;
    });
}
