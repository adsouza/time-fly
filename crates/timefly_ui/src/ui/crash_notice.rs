//! The in-game crash notice overlay (spec §20). Owned by `ui` so `diagnostics` never imports
//! presentation widgets.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;

use crate::diagnostics::notice::{PendingNotice, open_report_page};
use crate::diagnostics::{DiagnosticsHandle, PendingInGameNotice, Shared};
use crate::ui::copyable::{CopyableUiPlugin, copy_button, copyable_text};
use crate::ui::{BlocksCamera, FullScreenOverlay};

#[derive(Resource)]
struct InGameNotice(PendingNotice);

#[derive(Component)]
struct NoticeRoot;

/// The notice's copyable text, so a dismissal can give back a focus on it.
#[derive(Component)]
struct NoticeText;

#[derive(Clone, Copy, Debug)]
pub enum NoticeButton {
    #[cfg(not(target_arch = "wasm32"))]
    ShowLog,
    Report,
    Dismiss,
}

impl NoticeButton {
    pub fn label(self) -> &'static str {
        match self {
            #[cfg(not(target_arch = "wasm32"))]
            Self::ShowLog => "Show log",
            Self::Report => "Report problem",
            Self::Dismiss => "Dismiss",
        }
    }
}

/// Adds the in-game crash notice the diagnostics plugin found, if any. Call it after
/// `DefaultPlugins` (the notice's copyable text adds bevy's clipboard only when it is absent).
pub fn add_pending_in_game_notice(app: &mut App) {
    if let Some(PendingInGameNotice(pending)) =
        app.world_mut().remove_resource::<PendingInGameNotice>()
    {
        add_in_game_notice(app, pending);
    }
}

pub(crate) fn add_in_game_notice(app: &mut App, pending: PendingNotice) {
    // The notice's text is copyable (sizing, the Copy label's revert, the clipboard).
    if !app.is_plugin_added::<CopyableUiPlugin>() {
        app.add_plugins(CopyableUiPlugin);
    }
    app.insert_resource(InGameNotice(pending))
        .add_systems(Update, spawn_notice.run_if(resource_exists::<InGameNotice>));
}

const PANEL: Color = Color::srgb(0.12, 0.12, 0.14);
const BUTTON: Color = Color::srgb(0.24, 0.24, 0.28);
const TEXT: Color = Color::srgb(0.92, 0.92, 0.92);

/// Spawns the overlay after the first frame, with its own camera on top of the scene.
fn spawn_notice(
    mut commands: Commands,
    notice: Res<InGameNotice>,
    frames: Option<Res<bevy::diagnostic::FrameCount>>,
    mut spawned: Local<bool>,
) {
    if *spawned || frames.is_none_or(|f| f.0 < 2) {
        return;
    }
    *spawned = true;
    let camera = commands
        .spawn((
            NoticeRoot,
            Camera2d,
            Camera {
                order: 1000,
                clear_color: ClearColorConfig::None,
                ..default()
            },
        ))
        .id();
    let buttons = [
        #[cfg(not(target_arch = "wasm32"))]
        NoticeButton::ShowLog,
        NoticeButton::Report,
        NoticeButton::Dismiss,
    ];
    commands
        .spawn((
            NoticeRoot,
            // The key strip hides under it.
            FullScreenOverlay,
            // A drag that selects text must not steer the fly behind the notice.
            BlocksCamera,
            UiTargetCamera(camera),
            GlobalZIndex(1000),
            Node {
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    max_width: px(560),
                    padding: UiRect::all(px(20)),
                    row_gap: px(16),
                    flex_direction: FlexDirection::Column,
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(PANEL),
            ))
            .with_children(|panel| {
                let text = panel
                    .spawn((
                        NoticeText,
                        copyable_text(
                            &notice.0.text,
                            TextFont::from_font_size(20.0),
                            TextColor(TEXT),
                        ),
                    ))
                    .id();
                panel
                    .spawn(Node {
                        column_gap: px(10),
                        justify_content: JustifyContent::End,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(copy_button(text));
                        for kind in buttons {
                            row.spawn((
                                bevy::ui_widgets::Button,
                                Node {
                                    padding: UiRect::axes(px(14), px(8)),
                                    border_radius: BorderRadius::all(px(6)),
                                    ..default()
                                },
                                BackgroundColor(BUTTON),
                                bevy::ui_widgets::observe(
                                    move |_: On<bevy::ui_widgets::Activate>,
                                          notice: Res<InGameNotice>,
                                          handle: Res<DiagnosticsHandle>,
                                          roots: Query<Entity, With<NoticeRoot>>,
                                          texts: Query<(), With<NoticeText>>,
                                          focus: Option<ResMut<InputFocus>>,
                                          mut commands: Commands| {
                                        on_button(
                                            kind,
                                            &notice.0,
                                            &handle.0,
                                            &roots,
                                            (&texts, focus),
                                            &mut commands,
                                        );
                                    },
                                ),
                                children![(Text::new(kind.label()), TextColor(TEXT))],
                            ));
                        }
                    });
            });
        });
    info!("showing the crash notice");
}

fn on_button(
    kind: NoticeButton,
    notice: &PendingNotice,
    shared: &Shared,
    roots: &Query<Entity, With<NoticeRoot>>,
    (texts, focus): (&Query<(), With<NoticeText>>, Option<ResMut<InputFocus>>),
    commands: &mut Commands,
) {
    info!(button = ?kind, "crash notice button");
    notice.acknowledge(shared);
    match kind {
        #[cfg(not(target_arch = "wasm32"))]
        NoticeButton::ShowLog => notice.show_log(shared),
        NoticeButton::Report => open_report_page(shared, &notice.report_url()),
        NoticeButton::Dismiss => {
            // The text is despawned below; a focus left on it would keep pointing at nothing.
            if let Some(mut focus) = focus
                && focus.get().is_some_and(|entity| texts.contains(entity))
            {
                focus.clear();
            }
            for entity in roots {
                commands.entity(entity).despawn();
            }
            commands.remove_resource::<InGameNotice>();
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::diagnostics::notice::{notice_text, saved_phrase};
    use crate::diagnostics::session::store;
    use crate::diagnostics::{DiagnosticsPlugin, lock};

    fn test_shared() -> std::sync::Arc<crate::diagnostics::Shared> {
        use crate::diagnostics::session::{BuildInfo, PlatformInfo, SessionRecord, SessionStatus};
        use crate::diagnostics::{
            DiagnosticsContext, Findings, Home, NoticeRoute, Recorder, Shared,
        };
        use std::sync::atomic::AtomicBool;
        use std::sync::{Arc, Mutex};
        Arc::new(Shared {
            args: Default::default(),
            record: Mutex::new(SessionRecord {
                id: "0123abcd".into(),
                started_utc: "2026-11-22T09:33:00.123Z".into(),
                build: BuildInfo::current(),
                platform: PlatformInfo::current(),
                status: SessionStatus::Running,
                reached_first_frame: true,
                acknowledged: false,
            }),
            findings: Findings::default(),
            recorder: Mutex::new(Recorder::default()),
            context: Mutex::new(DiagnosticsContext::default()),
            home: Home::default(),
            started: bevy::platform::time::Instant::now(),
            #[cfg(target_arch = "wasm32")]
            adapter_limits: Default::default(),
            pending_notice: Mutex::new(None),
            notice_route: Mutex::new(NoticeRoute::None),
            problems: Mutex::new(Vec::new()),
            logging_ready: AtomicBool::new(true),
            #[cfg(not(target_arch = "wasm32"))]
            log_writer: None,
        })
    }

    fn a_pending_notice() -> crate::diagnostics::notice::PendingNotice {
        crate::diagnostics::notice::PendingNotice {
            session_id: "0123abcd".into(),
            platform_summary: String::new(),
            text: String::new(),
            previous_dir: Default::default(),
            log_path: Default::default(),
        }
    }
    use crate::scene::CopyableMessage;
    use crate::ui::copyable::{CopyButton, TestClipboard};
    use bevy::text::EditableText;
    use bevy::ui_widgets::{Activate, Button};

    #[test]
    fn the_crash_notice_waits_for_the_default_plugins_clipboard() {
        let shared = test_shared();
        *lock(&shared.pending_notice) = Some(a_pending_notice());
        let mut app = App::new();
        app.add_plugins(DiagnosticsPlugin {
            shared: shared.clone(),
            windowed: true,
        });
        assert!(!app.is_plugin_added::<CopyableUiPlugin>());
        assert!(app.world().contains_resource::<PendingInGameNotice>());
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::clipboard::ClipboardPlugin,
            bevy::text::TextPlugin,
        ));
        add_pending_in_game_notice(&mut app);
        assert!(app.is_plugin_added::<CopyableUiPlugin>());
        assert!(!app.world().contains_resource::<PendingInGameNotice>());
    }

    #[test]
    fn the_in_game_notice_adds_the_copyable_plugin() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        add_in_game_notice(&mut app, a_pending_notice());
        assert!(app.is_plugin_added::<CopyableUiPlugin>());
    }

    struct Fixture {
        app: App,
        dir: PathBuf,
        text: String,
    }

    impl Fixture {
        fn new(name: &str) -> Self {
            let shared = test_shared();
            let dir =
                std::env::temp_dir().join(format!("timefly-notice-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            store::write_record(&dir, &lock(&shared.record).clone()).unwrap();
            let text = notice_text(&saved_phrase("~/Logs/x/crash.txt", false));
            let pending = PendingNotice {
                session_id: "0123abcd".into(),
                platform_summary: String::new(),
                text: text.clone(),
                previous_dir: dir.clone(),
                log_path: dir.join("crash.txt"),
            };
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, CopyableUiPlugin))
                .init_resource::<InputFocus>()
                .insert_resource(DiagnosticsHandle(shared));
            add_in_game_notice(&mut app, pending);
            for _ in 0..3 {
                app.update();
            }
            Self { app, dir, text }
        }

        fn acknowledged(&self) -> bool {
            store::read_record(&self.dir).unwrap().acknowledged
        }

        fn roots(&mut self) -> usize {
            let world = self.app.world_mut();
            world
                .query_filtered::<(), With<NoticeRoot>>()
                .iter(world)
                .count()
        }

        fn message(&mut self) -> Entity {
            let world = self.app.world_mut();
            world
                .query_filtered::<Entity, With<CopyableMessage>>()
                .single(world)
                .unwrap()
        }

        fn copy_button(&mut self) -> Entity {
            let world = self.app.world_mut();
            world
                .query_filtered::<Entity, With<CopyButton>>()
                .single(world)
                .unwrap()
        }

        fn button(&mut self, label: &str) -> Entity {
            let world = self.app.world_mut();
            let mut buttons = world.query_filtered::<(Entity, &Children), With<Button>>();
            let found: Vec<Entity> = buttons
                .iter(world)
                .filter(|(_, kids)| {
                    kids.iter()
                        .any(|k| world.get::<Text>(k).is_some_and(|t| t.0 == label))
                })
                .map(|(button, _)| button)
                .collect();
            assert_eq!(found.len(), 1, "one {label} button");
            found[0]
        }

        fn press(&mut self, entity: Entity) {
            self.app.world_mut().trigger(Activate { entity });
            self.app.update();
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn the_notice_text_is_copyable() {
        let mut f = Fixture::new("text");
        let message = f.message();
        let editable = f.app.world().get::<EditableText>(message).unwrap();
        assert_eq!(editable.value().to_string(), f.text);
    }

    #[test]
    fn the_notice_is_a_full_screen_overlay_until_dismissed() {
        let mut f = Fixture::new("overlay");
        let overlays = |f: &mut Fixture| {
            let world = f.app.world_mut();
            world
                .query_filtered::<(), (With<NoticeRoot>, With<FullScreenOverlay>, With<Node>)>()
                .iter(world)
                .count()
        };
        assert_eq!(overlays(&mut f), 1);
        let dismiss = f.button(NoticeButton::Dismiss.label());
        f.press(dismiss);
        assert_eq!(overlays(&mut f), 0);
    }

    #[test]
    fn copy_leaves_the_notice_open() {
        let mut f = Fixture::new("copy");
        assert_eq!(f.roots(), 2, "camera and overlay");
        let copy = f.copy_button();
        f.press(copy);
        assert!(f.app.world().contains_resource::<InGameNotice>());
        assert_eq!(f.roots(), 2);
        assert_eq!(f.app.world().resource::<TestClipboard>().0, f.text);
        assert!(!f.acknowledged(), "Copy is not one of the three buttons");
    }

    #[test]
    fn copy_is_the_first_button_in_the_row() {
        let mut f = Fixture::new("order");
        let (copy, show, report, dismiss) = (
            f.copy_button(),
            f.button("Show log"),
            f.button("Report problem"),
            f.button("Dismiss"),
        );
        let row = f.app.world().get::<ChildOf>(copy).unwrap().parent();
        let kids: Vec<Entity> = f.app.world().get::<Children>(row).unwrap().iter().collect();
        assert_eq!(kids, [copy, show, report, dismiss]);
    }

    #[test]
    fn dismissing_clears_the_focus_on_the_text() {
        let mut f = Fixture::new("focus");
        let message = f.message();
        f.app.insert_resource(InputFocus::from_entity(message));
        let dismiss = f.button("Dismiss");
        f.press(dismiss);
        assert_eq!(f.roots(), 0);
        assert!(f.app.world().get_entity(message).is_err());
        assert_eq!(f.app.world().resource::<InputFocus>().get(), None);
        assert!(f.acknowledged());
    }

    #[test]
    fn dismissing_keeps_a_focus_elsewhere() {
        let mut f = Fixture::new("elsewhere");
        let other = f.app.world_mut().spawn_empty().id();
        f.app.insert_resource(InputFocus::from_entity(other));
        let dismiss = f.button("Dismiss");
        f.press(dismiss);
        assert_eq!(f.app.world().resource::<InputFocus>().get(), Some(other));
    }
}
