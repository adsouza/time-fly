//! The location button (owner, 2026-12-22): a small target in the top-left column that flies the
//! player to where they are in the real world (`session::own_place`).
//!
//! - **When it shows:** on the web, over the globe, and only at dates when the continents were
//!   still in roughly the same place ([`OwnPlaceGate`]). It leaves its place in the column when
//!   hidden, above the minimap.
//! - **A press** asks the browser where the device is ([`Geolocator`]). The browser asks the
//!   player's permission the first time. The target turns blue until there is an answer.
//! - **The toast** says why nothing happened if the browser refuses or finds nothing, and how
//!   rough the place is when the fly will stay high above it.
use bevy::prelude::*;
use timefly_core::flight::locate::Fix;
use timefly_flow::RestoreStage;

use super::altitude::HudColumn;
use super::bug_shot::ShotToast;
use super::hud_rows::HudRow;
use super::position::spawn_position;
use super::{BlocksCamera, PANEL_COLOR, TEXT_COLOR};
use crate::geolocation::{Geolocator, LocationError};
use crate::session::own_place::{OwnPlaceFlight, OwnPlaceGate};
use crate::session::snapshot::{RestoreKind, ShotRestore};

/// The button's side (px): larger than the corner's buttons, for a thumb.
const BUTTON_PX: f32 = 32.0;
/// The target's ring (px across).
const RING_PX: f32 = 14.0;
const DOT_PX: f32 = 4.0;
/// The target's four ticks (px long), standing out from the ring.
const TICK_PX: f32 = 4.0;
const STROKE_PX: f32 = 1.5;
/// The target while the device looks for itself.
const ASKING_COLOR: Color = Color::srgb(0.53, 0.78, 0.96);

pub(crate) const DENIED_TEXT: &str =
    "The browser did not share your location: allow it for this site, then try again";
pub(crate) const UNAVAILABLE_TEXT: &str = "Your device could not tell where it is";
pub(crate) const TIMED_OUT_TEXT: &str = "Finding your location took too long: try again";
pub(crate) const FAILED_TEXT: &str = "The land around you could not be loaded";

/// Why a press led nowhere.
fn error_text(error: LocationError) -> &'static str {
    match error {
        LocationError::Denied => DENIED_TEXT,
        LocationError::Unavailable => UNAVAILABLE_TEXT,
        LocationError::TimedOut => TIMED_OUT_TEXT,
    }
}

/// Why the fly stays high over `fix`, when it does because the place is rough.
pub(crate) fn rough_text(fix: &Fix) -> Option<String> {
    if !fix.is_rough() {
        return None;
    }
    let km = fix.accuracy_m() / 1_000.0;
    Some(if km.is_finite() {
        format!("Your device only knows where you are to within about {km:.0} km")
    } else {
        "Your device only knows roughly where you are".to_string()
    })
}

#[derive(Component)]
struct OwnPlaceButton;

/// A part of the button's drawing, by what colours it: every UI node has both a border and a
/// fill, so the parts can't be told apart by their components.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum TargetPart {
    Outline,
    Fill,
}

/// The location button, on the web.
pub(super) struct OwnPlacePlugin {
    pub(super) button: bool,
}

impl Plugin for OwnPlacePlugin {
    #[tracing::instrument(name = "OwnPlacePlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        if !self.button {
            return;
        }
        app.init_resource::<Geolocator>()
            .add_systems(
                Startup,
                spawn_button
                    .after(spawn_position)
                    .before(super::minimap::spawn_minimap),
            )
            .add_systems(
                Update,
                (
                    set_off,
                    show_button,
                    report_failure.run_if(resource_exists::<ShotRestore>),
                )
                    .chain(),
            );
    }
}

/// A target drawn from boxes (the UI font has no such glyph): a ring, a dot and four ticks.
fn spawn_button(mut commands: Commands, column: Single<Entity, With<HudColumn>>) {
    let color = TEXT_COLOR.with_alpha(0.85);
    // A part `size` across, its centre `offset` from the button's.
    let part = |size: Vec2, offset: Vec2| Node {
        position_type: PositionType::Absolute,
        left: px((BUTTON_PX - size.x) / 2.0 + offset.x),
        top: px((BUTTON_PX - size.y) / 2.0 + offset.y),
        width: px(size.x),
        height: px(size.y),
        ..default()
    };
    let button = commands
        .spawn((
            Name::new("Location button"),
            OwnPlaceButton,
            HudRow::Location,
            BlocksCamera,
            Node {
                display: Display::None,
                width: px(BUTTON_PX),
                height: px(BUTTON_PX),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(PANEL_COLOR),
        ))
        .with_children(|b| {
            b.spawn((
                TargetPart::Outline,
                Node {
                    border: UiRect::all(px(STROKE_PX)),
                    border_radius: BorderRadius::MAX,
                    ..part(Vec2::splat(RING_PX), Vec2::ZERO)
                },
                BorderColor::all(color),
                Pickable::IGNORE,
            ));
            b.spawn((
                TargetPart::Fill,
                Node {
                    border_radius: BorderRadius::MAX,
                    ..part(Vec2::splat(DOT_PX), Vec2::ZERO)
                },
                BackgroundColor(color),
                Pickable::IGNORE,
            ));
            let out = (RING_PX + TICK_PX) / 2.0;
            for along in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let size = along.abs() * TICK_PX + along.yx().abs() * STROKE_PX;
                b.spawn((
                    TargetPart::Fill,
                    part(size, along * out),
                    BackgroundColor(color),
                    Pickable::IGNORE,
                ));
            }
        })
        .observe(
            |_: On<PointerClick>, gate: OwnPlaceGate, mut geolocator: ResMut<Geolocator>| {
                if gate.stop().is_some() {
                    geolocator.ask();
                }
            },
        )
        .id();
    commands.entity(*column).add_child(button);
}

/// Sets off once the device has answered, or says why not. A player who has dived or gone further
/// back in the meantime has moved on: the answer is dropped.
fn set_off(
    mut geolocator: ResMut<Geolocator>,
    mut flight: OwnPlaceFlight,
    mut toast: ResMut<ShotToast>,
    time: Res<Time<Real>>,
) {
    if !geolocator.asking() {
        return;
    }
    let Some(answer) = geolocator.answer() else {
        return;
    };
    let text = match answer {
        Ok(fix) => {
            // Never the place itself: logs go into bug reports.
            info!(accuracy_m = fix.accuracy_m(), "the device was located");
            let off = flight.begin(fix);
            rough_text(&fix).filter(|_| off)
        }
        Err(error) => {
            warn!(%error, "the device was not located");
            Some(error_text(error).to_string())
        }
    };
    if let Some(text) = text {
        toast.show(text, time.elapsed_secs_f64());
    }
}

/// Shows the button while there is a flight to offer, and turns its target blue while the device
/// looks for itself.
fn show_button(
    gate: OwnPlaceGate,
    geolocator: Res<Geolocator>,
    mut button: Single<&mut Node, With<OwnPlaceButton>>,
    mut parts: Query<(&TargetPart, &mut BorderColor, &mut BackgroundColor)>,
    mut tinted: Local<bool>,
) {
    let display = if gate.stop().is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if button.display != display {
        button.display = display;
    }
    let asking = geolocator.asking();
    if *tinted == asking {
        return;
    }
    *tinted = asking;
    let color = if asking {
        ASKING_COLOR
    } else {
        TEXT_COLOR.with_alpha(0.85)
    };
    for (part, mut border, mut fill) in &mut parts {
        match part {
            TargetPart::Outline => *border = BorderColor::all(color),
            TargetPart::Fill => fill.0 = color,
        }
    }
}

/// Says so if the land around the player would not load.
fn report_failure(
    restore: Res<ShotRestore>,
    mut last: Local<Option<RestoreStage>>,
    mut toast: ResMut<ShotToast>,
    time: Res<Time<Real>>,
) {
    let stage = (restore.kind == RestoreKind::OwnPlace).then_some(restore.stage);
    if stage == *last {
        return;
    }
    *last = stage;
    if stage == Some(RestoreStage::GaveUp) {
        toast.show(FAILED_TEXT.to_string(), time.elapsed_secs_f64());
    }
}

#[cfg(test)]
#[path = "tests/own_place.rs"]
mod tests;
