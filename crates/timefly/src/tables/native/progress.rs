//! The first launch's download, shown to the player. The game's own window can't open before
//! the world tables are in (the `App` is built from them) and an event loop can't run twice in
//! one process, so a small window runs in a process of its own: this same program with
//! [`WINDOW_FLAG`]. It reads "done total" lines from its input and closes when that ends.
//! Closing it stops the download; a window that can't open changes nothing.

use bevy::{log::LogPlugin, prelude::*, winit::WinitSettings};
use std::{
    io::{BufRead, Write},
    process::{Child, Command, Stdio},
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

/// The argument that makes this program the progress window.
pub const WINDOW_FLAG: &str = "--download-progress";

/// How often the window hears of the download.
pub(super) const TICK: Duration = Duration::from_millis(100);

/// How far the download is, counted by the threads that do it.
#[derive(Default)]
pub(super) struct Progress {
    done: AtomicU64,
    /// The player closed the window: every download stops at its next piece.
    stopped: AtomicBool,
}

impl Progress {
    pub(super) fn add(&self, bytes: u64) {
        self.done.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Takes back the bytes of a try that failed.
    pub(super) fn take_back(&self, bytes: u64) {
        self.done.fetch_sub(bytes, Ordering::Relaxed);
    }

    pub(super) fn done(&self) -> u64 {
        self.done.load(Ordering::Relaxed)
    }

    pub(super) fn stop(&self) {
        self.stopped.store(true, Ordering::Relaxed);
    }

    pub(super) fn stopped(&self) -> bool {
        self.stopped.load(Ordering::Relaxed)
    }
}

/// The window's process, seen from the game.
pub(super) struct ProgressWindow(Option<Child>);

impl ProgressWindow {
    pub(super) fn open() -> Self {
        let child = std::env::current_exe().and_then(|program| {
            Command::new(program)
                .arg(WINDOW_FLAG)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
        });
        Self(child.ok())
    }

    pub(super) fn show(&mut self, done: u64, total: u64) {
        if let Some(input) = self.0.as_mut().and_then(|child| child.stdin.as_mut()) {
            // A window that is gone is noticed by `closed`.
            let _ = writeln!(input, "{done} {total}").and_then(|()| input.flush());
        }
    }

    /// Whether the player closed the window. One that failed (no graphics driver, say) was not
    /// closed by anyone, and the download goes on without it.
    pub(super) fn closed(&mut self) -> bool {
        let Some(Ok(Some(status))) = self.0.as_mut().map(Child::try_wait) else {
            return false;
        };
        self.0 = None;
        status.success()
    }
}

impl Drop for ProgressWindow {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            // The end of its input closes the window.
            drop(child.stdin.take());
            let _ = child.wait();
        }
    }
}

fn parse(line: &str) -> Option<(u64, u64)> {
    let (done, total) = line.trim().split_once(' ')?;
    Some((done.parse().ok()?, total.parse().ok()?))
}

fn caption(done: u64, total: u64) -> String {
    let mb = |bytes: u64| bytes as f64 / 1e6;
    format!(
        "Downloading the world: {:.0} of {:.0} MB",
        mb(done.min(total)),
        mb(total)
    )
}

fn percent_done(done: u64, total: u64) -> f32 {
    (done.min(total) as f64 / total.max(1) as f64 * 100.) as f32
}

/// The last line read, and whether the input has ended.
static LATEST: Mutex<(u64, u64)> = Mutex::new((0, 0));
static ENDED: AtomicBool = AtomicBool::new(false);

#[derive(Component)]
struct Caption;
#[derive(Component)]
struct Bar;

/// The progress window's whole program.
pub fn run_window() -> AppExit {
    std::thread::spawn(|| {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Some(at) = parse(&line) {
                *LATEST.lock().unwrap_or_else(PoisonError::into_inner) = at;
            }
        }
        ENDED.store(true, Ordering::Release);
    });
    let tick = bevy::winit::UpdateMode::reactive_low_power(TICK);
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Time Fly".to_owned(),
                        resolution: (460, 150).into(),
                        resizable: false,
                        ..default()
                    }),
                    ..default()
                })
                .disable::<LogPlugin>(),
        )
        .insert_resource(ClearColor(Color::srgb(0.03, 0.05, 0.09)))
        .insert_resource(WinitSettings {
            focused_mode: tick,
            unfocused_mode: tick,
        })
        .add_systems(Startup, spawn_window)
        .add_systems(Update, update_window)
        .run()
}

fn spawn_window(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands
        .spawn(Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(px(24)),
            row_gap: px(12),
            ..default()
        })
        .with_children(|column| {
            column.spawn((Caption, Text::new(""), TextFont::from_font_size(17.)));
            column
                .spawn((
                    Node {
                        width: percent(100),
                        height: px(8),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.19, 0.27)),
                ))
                .with_child((
                    Bar,
                    Node {
                        width: percent(0),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.45, 0.72, 0.95)),
                ));
            column.spawn((
                Text::new("This happens once. The game starts when it is done."),
                TextFont::from_font_size(13.),
                TextColor(Color::srgb(0.65, 0.70, 0.78)),
            ));
        });
}

fn update_window(
    mut captions: Query<&mut Text, With<Caption>>,
    mut bars: Query<&mut Node, With<Bar>>,
    mut exit: MessageWriter<AppExit>,
) {
    let (done, total) = *LATEST.lock().unwrap_or_else(PoisonError::into_inner);
    for mut text in &mut captions {
        text.set_if_neq(Text::new(caption(done, total)));
    }
    for mut bar in &mut bars {
        bar.width = percent(percent_done(done, total));
    }
    if ENDED.load(Ordering::Acquire) {
        exit.write(AppExit::Success);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_reads_what_the_game_writes() {
        assert_eq!(
            parse("23000000 111000000\n"),
            Some((23_000_000, 111_000_000))
        );
        assert_eq!(parse("half of it"), None);
        assert_eq!(
            caption(23_000_000, 111_000_000),
            "Downloading the world: 23 of 111 MB"
        );
        assert_eq!(percent_done(0, 0), 0.);
        assert_eq!(percent_done(30, 40), 75.);
        assert_eq!(percent_done(50, 40), 100.);
    }

    #[test]
    fn a_failed_try_takes_its_bytes_back() {
        let progress = Progress::default();
        progress.add(10);
        progress.add(5);
        progress.take_back(10);
        assert_eq!(progress.done(), 5);
    }
}
