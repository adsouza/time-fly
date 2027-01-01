//! Single `wasm-bindgen` binding module for `/src/web_startup.js`, ensuring one ES module
//! instance (and shared startup state) across `timefly_shell`, `timefly_ui`, and `timefly`.

#[wasm_bindgen::prelude::wasm_bindgen(module = "/src/web_startup.js")]
extern "C" {
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = advanceStartup)]
    pub fn advance_startup(stage: &str, message: &str);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = finishEngineStartup)]
    pub fn finish_engine_startup() -> js_sys::Promise;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = waitForStartupPaint)]
    pub fn wait_for_startup_paint() -> js_sys::Promise;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = handoffStartup)]
    pub fn handoff_startup();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = stopStartup)]
    pub fn stop_startup();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = updateGlobeStartup)]
    pub fn update_globe_startup(message: &str, loaded: usize, total: usize);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = showGlobe)]
    pub fn show_globe();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = endLoadingMusic)]
    pub fn end_loading_music();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = countUsage)]
    pub fn count_usage(name: &str, title: &str);
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = failStartup)]
    pub fn fail_startup();
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = memoryWaitsForGraphics)]
    pub fn memory_waits_for_graphics() -> bool;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = fetchTable)]
    pub fn fetch_table(
        url: &str,
        reload: bool,
        priority: &str,
        on_bytes: &wasm_bindgen::JsValue,
    ) -> js_sys::Promise;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = smoothsEdgesAfter)]
    pub fn smooths_edges_after(webgl: bool) -> bool;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = capMobileWebGlDpr)]
    pub fn cap_mobile_webgl_dpr(max_dpr: f32) -> bool;
    #[wasm_bindgen::prelude::wasm_bindgen(js_name = installOpaqueWebGlContext)]
    pub fn install_opaque_webgl_context() -> bool;
}
