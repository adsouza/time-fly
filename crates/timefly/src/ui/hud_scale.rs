//! Scales the HUD with the browser's zoom shortcuts (`Cmd`/`Ctrl` + `+`/`=`, `-`, `0`) via
//! Bevy's [`UiScale`], remembers the choice in the player's settings (`crate::settings`), and
//! flashes the new percentage for a moment at the top centre (like [`super::sound_level`]).

use bevy::input::InputSystems;
use bevy::input::keyboard::Key;
use bevy::prelude::*;

use super::{PANEL_COLOR, TEXT_COLOR};
pub use crate::settings::{
    DEFAULT_HUD_SCALE as DEFAULT_SCALE, MAX_HUD_SCALE as MAX_SCALE, MIN_HUD_SCALE as MIN_SCALE,
    is_default_hud_scale_value as is_default, sanitize_hud_scale as sanitize,
};
use crate::settings::{Settings, SettingsStore};

/// Browser-like zoom stops, from 75% to 250%.
const STEPS: [f32; 11] = [
    0.75, 0.80, 0.90, 1.00, 1.10, 1.25, 1.50, 1.75, 2.00, 2.25, 2.50,
];

/// Floating-point tolerance when matching a scale against [`STEPS`] or [`DEFAULT_SCALE`].
const EPS: f32 = 1e-4;

/// How long the scale toast shows after a shortcut (real seconds).
const SHOWN_S: f64 = 1.6;
/// Top of the toast panel (UI logical pixels), matching [`super::sound_level`].
const TOP_PX: f32 = 54.0;

/// Primary shortcut modifiers (`Cmd` on macOS, `Ctrl` everywhere).
const PRIMARY_MODIFIERS: [KeyCode; 4] = [
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::SuperLeft,
    KeyCode::SuperRight,
];

/// `Alt`/`Option` is excluded so system combos like `Ctrl+Alt+-` do not zoom the HUD.
const ALT_MODIFIERS: [KeyCode; 2] = [KeyCode::AltLeft, KeyCode::AltRight];

/// One HUD zoom shortcut press.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ZoomAction {
    In,
    Out,
    Reset,
}

/// The next HUD scale after `action` from `current`.
pub fn step(current: f32, action: ZoomAction) -> f32 {
    let current = sanitize(current);
    match action {
        ZoomAction::Reset => DEFAULT_SCALE,
        ZoomAction::In => STEPS
            .iter()
            .copied()
            .find(|&s| s > current + EPS)
            .unwrap_or(MAX_SCALE),
        ZoomAction::Out => STEPS
            .iter()
            .rev()
            .copied()
            .find(|&s| s < current - EPS)
            .unwrap_or(MIN_SCALE),
    }
}

/// The toast text for `scale`, e.g. `"HUD 125%"`.
pub fn label(scale: f32) -> String {
    format!("HUD {}%", (sanitize(scale) * 100.0).round() as u32)
}

/// Reads a `Cmd`/`Ctrl` + `+`/`=`/`-`/`0` shortcut from the frame's physical and logical keys.
pub fn read_action(
    codes: Option<&ButtonInput<KeyCode>>,
    typed: Option<&ButtonInput<Key>>,
) -> Option<ZoomAction> {
    let codes = codes?;
    if !codes.any_pressed(PRIMARY_MODIFIERS) || codes.any_pressed(ALT_MODIFIERS) {
        return None;
    }
    let has_char = |chars: &[&str]| {
        typed.is_some_and(|t| {
            t.get_just_pressed()
                .any(|k| matches!(k, Key::Character(c) if chars.contains(&c.as_str())))
        })
    };
    if codes.any_just_pressed([KeyCode::Digit0, KeyCode::Numpad0]) || has_char(&["0"]) {
        Some(ZoomAction::Reset)
    } else if codes.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd]) || has_char(&["+", "="])
    {
        Some(ZoomAction::In)
    } else if codes.any_just_pressed([KeyCode::Minus, KeyCode::NumpadSubtract]) || has_char(&["-"])
    {
        Some(ZoomAction::Out)
    } else {
        None
    }
}

/// The effective UI scale factor (never zero or negative).
pub(super) fn ui_scale_factor(scale: Option<&UiScale>) -> f32 {
    scale.map_or(DEFAULT_SCALE, |s| sanitize(s.0))
}

#[derive(Component)]
struct HudScaleRoot;

#[derive(Component)]
struct HudScaleText;

/// When a zoom shortcut last fired (real seconds).
#[derive(Resource, Default)]
struct ShownAt(Option<f64>);

pub(super) struct HudScalePlugin;

impl Plugin for HudScalePlugin {
    #[tracing::instrument(name = "HudScalePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<UiScale>()
            .init_resource::<ShownAt>()
            .add_systems(Startup, spawn)
            .add_systems(PreUpdate, handle_zoom_keys.after(InputSystems))
            .add_systems(PostUpdate, show_toast);
    }
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        Name::new("HUD scale"),
        HudScaleRoot,
        GlobalZIndex(2),
        Node {
            position_type: PositionType::Absolute,
            top: px(TOP_PX),
            left: px(0),
            right: px(0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        children![(
            HudScaleText,
            Text::default(),
            TextFont::from_font_size(13.0),
            TextColor(TEXT_COLOR),
            Node {
                padding: UiRect::axes(px(10), px(5)),
                ..default()
            },
            BackgroundColor(PANEL_COLOR),
            Pickable::IGNORE,
        )],
    ));
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn handle_zoom_keys(
    codes: Option<Res<ButtonInput<KeyCode>>>,
    typed: Option<Res<ButtonInput<Key>>>,
    time: Res<Time<Real>>,
    mut scale: ResMut<UiScale>,
    mut shown_at: ResMut<ShownAt>,
    mut text: Query<&mut Text, With<HudScaleText>>,
    mut settings: Option<ResMut<Settings>>,
    store: Option<Res<SettingsStore>>,
) {
    let Some(action) = read_action(codes.as_deref(), typed.as_deref()) else {
        return;
    };
    let next = step(scale.0, action);
    if (scale.0 - next).abs() >= EPS {
        scale.0 = next;
        info!(hud_scale = next, "hud scale changed");
        if let Some(settings) = &mut settings {
            settings.hud_scale = next;
            if let Some(store) = &store
                && let Err(e) = store.save(settings)
            {
                warn!(settings = %store.describe(), error = %e, "hud scale: the choice was not saved");
            }
        }
    }
    // Always flash the toast on a shortcut press, even at the min/max limit.
    shown_at.0 = Some(time.elapsed_secs_f64());
    let shown = label(next);
    for mut text in &mut text {
        text.0.clone_from(&shown);
    }
}

fn show_toast(
    time: Res<Time<Real>>,
    shown_at: Res<ShownAt>,
    mut root: Query<&mut Visibility, With<HudScaleRoot>>,
) {
    let now = time.elapsed_secs_f64();
    let visible = shown_at.0.is_some_and(|at| now - at < SHOWN_S);
    for mut visibility in &mut root {
        visibility.set_if_neq(if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn stepping_follows_browser_stops_and_clamps() {
        let mut s = DEFAULT_SCALE;
        let expected_up = [1.10, 1.25, 1.50, 1.75, 2.00, 2.25, 2.50, 2.50];
        for target in expected_up {
            s = step(s, ZoomAction::In);
            assert!((s - target).abs() < EPS, "expected {target}, got {s}");
        }
        assert_eq!(step(s, ZoomAction::Reset), DEFAULT_SCALE);
        s = DEFAULT_SCALE;
        let expected_down = [0.90, 0.80, 0.75, 0.75];
        for target in expected_down {
            s = step(s, ZoomAction::Out);
            assert!((s - target).abs() < EPS, "expected {target}, got {s}");
        }
        // Custom hand-edited scale steps cleanly onto the ladder.
        assert!((step(1.35, ZoomAction::In) - 1.50).abs() < EPS);
        assert!((step(1.35, ZoomAction::Out) - 1.25).abs() < EPS);
    }

    #[test]
    fn sanitize_rejects_bad_values_and_clamps() {
        assert_eq!(sanitize(f32::NAN), DEFAULT_SCALE);
        assert_eq!(sanitize(f32::INFINITY), DEFAULT_SCALE);
        assert_eq!(sanitize(0.0), DEFAULT_SCALE);
        assert_eq!(sanitize(-2.0), DEFAULT_SCALE);
        assert_eq!(sanitize(0.2), MIN_SCALE);
        assert_eq!(sanitize(9.0), MAX_SCALE);
        assert_eq!(sanitize(1.5), 1.5);
    }

    #[test]
    fn read_action_matches_cmd_and_ctrl_browser_hotkeys() {
        let press = |mods: &[KeyCode], code: Option<KeyCode>, ch: Option<&str>| {
            let mut codes = ButtonInput::<KeyCode>::default();
            for &m in mods {
                codes.press(m);
            }
            if let Some(c) = code {
                codes.press(c);
            }
            let mut typed = ButtonInput::<Key>::default();
            if let Some(s) = ch {
                typed.press(Key::Character(s.into()));
            }
            read_action(Some(&codes), Some(&typed))
        };

        // Bare keys do not zoom (they control sound volume).
        assert_eq!(press(&[], Some(KeyCode::Equal), Some("=")), None);
        assert_eq!(press(&[], Some(KeyCode::Minus), Some("-")), None);
        assert_eq!(press(&[], Some(KeyCode::Digit0), Some("0")), None);

        // Cmd and Ctrl (including with Shift for `+`) work.
        assert_eq!(
            press(&[KeyCode::SuperLeft], Some(KeyCode::Equal), Some("=")),
            Some(ZoomAction::In)
        );
        assert_eq!(
            press(
                &[KeyCode::ControlLeft, KeyCode::ShiftLeft],
                Some(KeyCode::Equal),
                Some("+")
            ),
            Some(ZoomAction::In)
        );
        assert_eq!(
            press(&[KeyCode::ControlRight], Some(KeyCode::NumpadAdd), None),
            Some(ZoomAction::In)
        );
        assert_eq!(
            press(&[KeyCode::SuperRight], Some(KeyCode::Minus), Some("-")),
            Some(ZoomAction::Out)
        );
        assert_eq!(
            press(&[KeyCode::ControlLeft], Some(KeyCode::NumpadSubtract), None),
            Some(ZoomAction::Out)
        );
        assert_eq!(
            press(&[KeyCode::SuperLeft], Some(KeyCode::Digit0), Some("0")),
            Some(ZoomAction::Reset)
        );
        assert_eq!(
            press(&[KeyCode::ControlLeft], Some(KeyCode::Numpad0), None),
            Some(ZoomAction::Reset)
        );

        // Non-US layout where `+` is on another physical key still works via Key::Character.
        assert_eq!(
            press(
                &[KeyCode::ControlLeft],
                Some(KeyCode::BracketRight),
                Some("+")
            ),
            Some(ZoomAction::In)
        );

        // Alt+Cmd/Ctrl combos are ignored.
        assert_eq!(
            press(
                &[KeyCode::SuperLeft, KeyCode::AltLeft],
                Some(KeyCode::Equal),
                Some("=")
            ),
            None
        );
    }

    #[test]
    fn hotkey_updates_ui_scale_saves_setting_and_flashes_toast() {
        let mut app = App::new();
        let start = Instant::now();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");

        app.insert_resource(Time::<Real>::new(start))
            .init_resource::<UiScale>()
            .init_resource::<ShownAt>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<Key>>()
            .init_resource::<Settings>()
            .insert_resource(SettingsStore::File(path.clone()))
            .add_systems(Update, (handle_zoom_keys, show_toast).chain());
        let text = app.world_mut().spawn((HudScaleText, Text::default())).id();
        let root = app
            .world_mut()
            .spawn((HudScaleRoot, Visibility::Hidden))
            .id();

        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(root).unwrap(),
            Visibility::Hidden
        );

        // Press Cmd + `=` twice: 1.0 -> 1.10 -> 1.25.
        for (expected_scale, expected_text) in [(1.10, "HUD 110%"), (1.25, "HUD 125%")] {
            let mut codes = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            codes.reset_all();
            codes.press(KeyCode::SuperLeft);
            codes.press(KeyCode::Equal);
            app.update();
            assert!((app.world().resource::<UiScale>().0 - expected_scale).abs() < EPS);
            assert_eq!(app.world().get::<Text>(text).unwrap().0, expected_text);
            assert_eq!(
                *app.world().get::<Visibility>(root).unwrap(),
                Visibility::Visible
            );
        }

        // Persisted in settings.json.
        let saved = SettingsStore::File(path.clone()).load().unwrap().unwrap();
        assert!((saved.hud_scale - 1.25).abs() < EPS);

        // Toast hides after its timeout.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        let mut time = app.world_mut().resource_mut::<Time<Real>>();
        time.update_with_instant(start);
        time.update_with_instant(start + Duration::from_secs(5));
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(root).unwrap(),
            Visibility::Hidden
        );

        // Press Cmd + 0: resets to 100% and omits hud_scale from default JSON.
        {
            let mut codes = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            codes.press(KeyCode::SuperLeft);
            codes.press(KeyCode::Digit0);
        }
        app.update();
        assert!((app.world().resource::<UiScale>().0 - 1.0).abs() < EPS);
        assert_eq!(app.world().get::<Text>(text).unwrap().0, "HUD 100%");
        let saved_text = std::fs::read_to_string(&path).unwrap();
        assert!(!saved_text.contains("hud_scale"), "{saved_text}");
    }
}
