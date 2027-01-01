use bevy::app::AppExit;
use timefly::args::LaunchArgs;
use timefly::diagnostics;
#[cfg(not(target_arch = "wasm32"))]
use timefly::updates::{AppUpdate, data::Trial};

fn launch_args() -> LaunchArgs {
    #[cfg(not(target_arch = "wasm32"))]
    {
        timefly::args::parse_launch_args(std::env::args().skip(1))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let query = web_sys::window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default();
        timefly::args::parse_query_args(&query)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> AppExit {
    // The window that shows the first launch's download is this program again.
    if std::env::args().nth(1).as_deref() == Some(timefly::tables::native::progress::WINDOW_FLAG) {
        return timefly::tables::native::progress::run_window();
    }
    timefly_shell::usage::native::launched();
    // Diagnostics start before the App exists, so a crash during startup is still recorded.
    let session = diagnostics::start(launch_args());
    if let Some(mode) = session.probe().filter(|m| m.is_headless()) {
        return diagnostics::run_headless_probe(session, mode);
    }
    if let Some(check) = session.args().check_data.clone() {
        return timefly::check_data::run_data_check(session, &check);
    }
    // Data checks above only inspect a globe and its tiles. All other native
    // entry points can read world tables, including the headless tools.
    if let Err(error) = timefly::tables::native::prepare(&session) {
        return timefly::tables::native::stop(session, &error);
    }
    if let Some(check) = session.args().hydro_check.clone() {
        return timefly::hydro_check::run_hydro_check(session, &check);
    }
    if let Some(bake) = session.args().bake_ridged_steps.clone() {
        return timefly::ridged_bake::run_ridged_bake(session, &bake);
    }
    let gpu = timefly::gpu::probe_native();
    if !gpu.can_start() {
        return timefly::gpu::stop_without_gpu(session, &gpu);
    }
    let newer_data = Trial::start();
    let mut app = timefly::app(&session);
    if let Some(trial) = &newer_data {
        trial.watch(&mut app);
    }
    let update = app.world().get_resource::<AppUpdate>().cloned();
    let exit = app.run();
    if let Some(trial) = newer_data {
        trial.ended(&exit);
    }
    session.finish(&exit);
    // Only now: the next launch looks at how this one ended.
    if let Some(app) = update.and_then(|update| update.reopen()) {
        app.open();
    }
    exit
}

#[cfg(target_arch = "wasm32")]
use timefly::web_startup::{
    advance_startup, finish_engine_startup, handoff_startup, stop_startup, wait_for_startup_paint,
};

#[cfg(target_arch = "wasm32")]
fn main() -> AppExit {
    #[wasm_bindgen::prelude::wasm_bindgen(module = "/src/favicon.js")]
    extern "C" {
        #[wasm_bindgen::prelude::wasm_bindgen(js_name = setFavicon)]
        fn set_favicon(svg: &str);
    }
    let engine_paint = finish_engine_startup();
    // The data tables download while the session and the GPU check start.
    let tables = timefly::tables::start_loading();
    wasm_bindgen_futures::spawn_local(async move {
        let _ = wasm_bindgen_futures::JsFuture::from(engine_paint).await;
        advance_startup("diagnostics session", "Starting the game session…");
        set_favicon(include_str!(
            "../../../packaging/linux/io.github.adsouza.TimeFly.svg"
        ));
        diagnostics::start_web(launch_args(), |session| {
            wasm_bindgen_futures::spawn_local(async move {
                if let Some(mode) = session.probe().filter(|m| m.is_headless()) {
                    stop_startup();
                    diagnostics::run_headless_probe(session, mode);
                    return;
                }
                advance_startup("graphics adapter check", "Checking graphics support…");
                session.startup_stage("graphics adapter check");
                let gpu = timefly::gpu::probe_browser().await;
                if gpu.can_start() {
                    advance_startup("data tables", "Loading the world’s data…");
                    session.startup_stage("data tables");
                    let ready = match tables.finish().await {
                        Ok(ready) => ready,
                        Err(error) => {
                            stop_startup();
                            timefly::tables::stop_without_tables(session, &error);
                            return;
                        }
                    };
                    advance_startup("renderer startup", "Starting the renderer…");
                    session.startup_stage("renderer startup");
                    let _ = wasm_bindgen_futures::JsFuture::from(wait_for_startup_paint()).await;
                    let exit = timefly::app(&session, ready)
                        .add_systems(bevy::prelude::PreStartup, handoff_startup)
                        .run();
                    session.finish(&exit);
                } else {
                    stop_startup();
                    timefly::gpu::stop_without_gpu(session, &gpu);
                }
            });
        });
    });
    AppExit::Success
}
