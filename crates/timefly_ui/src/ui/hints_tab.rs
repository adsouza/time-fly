//! The tab at the right edge of the screen, beside the key strip, that puts the hints away (owner,
//! 2026-12-25): tapped, they fly into it one after the other, and out of it to their places when it
//! is tapped again. The choice is kept in the player's settings.
//!
//! While they are away the HUD has their room (`super::hud_rows`).
use bevy::prelude::*;
use bevy::ui::{UiGlobalTransform, UiSystems};

use super::climb_buttons::set_display;
use super::hud_rows::laid_rect;
use super::key_strip::{KeyStrip, StripHint};
use super::throttle::{Direction, chevron};
use super::{BlocksCamera, GUTTER_PX, HUD_READOUT_COLOR, TEXT_COLOR};
use crate::settings::{Settings, SettingsStore};

/// What shows of the tab: no wider than the gutter, so it lies over no hint, and as tall as the hints
/// (owner, 2026-12-25).
const TAB_WIDTH_PX: f32 = 14.0;
/// The room to its left, above and below it that takes a tap, short of the time slider.
const REACH_LEFT_PX: f32 = 18.0;
const REACH_UP_PX: f32 = 14.0;
const REACH_DOWN_PX: f32 = 2.0;
const CHEVRON_PX: f32 = 6.0;
/// All of the hints are in or out in this long (s)...
const FLIGHT_S: f32 = 0.45;
/// ...and each takes this share of it, the rest being the wait for its turn.
const EACH: f32 = 0.6;

/// Whether the hints are away or on their way there, and how far.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct HintsAway {
    pub(super) away: bool,
    /// 0 in their places, 1 in the tab.
    gone: f32,
}

impl HintsAway {
    /// All of them are in the tab.
    pub(super) fn all_gone(self) -> bool {
        self.gone >= 1.0
    }

    /// How far (0 to 1) the hint `turn` (0 the first to go, 1 the last) is on its way.
    fn way(self, turn: f32) -> f32 {
        let t = ((self.gone - turn * (1.0 - EACH)) / EACH).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

#[derive(Component)]
pub(super) struct HintsTab;

/// The tab's arrow while the hints are out, or while they are away.
#[derive(Component)]
struct Arrow {
    away: bool,
}

pub(super) struct HintsTabPlugin;

impl Plugin for HintsTabPlugin {
    #[tracing::instrument(name = "HintsTabPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<HintsAway>()
            .add_systems(Startup, (remember, spawn_tab))
            .add_systems(
                PostUpdate,
                (
                    (fly, place_tab)
                        .chain()
                        .after(super::hud_rows::keep_off_the_strip),
                    show_arrow,
                )
                    .before(UiSystems::Prepare),
            );
    }
}

/// As the player left them.
fn remember(settings: Option<Res<Settings>>, mut hints: ResMut<HintsAway>) {
    if settings.is_some_and(|settings| !settings.hints) {
        *hints = HintsAway {
            away: true,
            gone: 1.0,
        };
    }
}

fn spawn_tab(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Hints tab"),
            HintsTab,
            BlocksCamera,
            Pickable::default(),
            Node {
                position_type: PositionType::Absolute,
                right: px(0),
                padding: UiRect::new(px(REACH_LEFT_PX), px(0), px(REACH_UP_PX), px(REACH_DOWN_PX)),
                display: Display::None,
                ..default()
            },
            GlobalZIndex(10),
        ))
        .with_children(|tab| {
            tab.spawn((
                Node {
                    width: px(TAB_WIDTH_PX),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::left(px(7)),
                    ..default()
                },
                BackgroundColor(HUD_READOUT_COLOR),
                Pickable::IGNORE,
            ))
            .with_children(|pill| {
                for (away, direction) in [(false, Direction::Right), (true, Direction::Left)] {
                    let node = Node {
                        display: Display::None,
                        ..default()
                    };
                    pill.spawn((Arrow { away }, node, Pickable::IGNORE))
                        .with_child(chevron(direction, CHEVRON_PX, TEXT_COLOR));
                }
            });
        })
        .observe(tap);
}

fn tap(
    _: On<PointerClick>,
    mut hints: ResMut<HintsAway>,
    settings: Option<ResMut<Settings>>,
    store: Option<Res<SettingsStore>>,
) {
    hints.away = !hints.away;
    let Some(mut settings) = settings else {
        return;
    };
    settings.hints = !hints.away;
    if let Some(store) = store
        && let Err(e) = store.save(&settings)
    {
        warn!(settings = %store.describe(), error = %e, "hints: the choice was not saved");
    }
}

fn show_arrow(hints: Res<HintsAway>, mut arrows: Query<(&Arrow, &mut Node)>) {
    for (arrow, mut node) in &mut arrows {
        set_display(&mut node, arrow.away == hints.away);
    }
}

/// Moves the hints on their way, the rightmost first.
fn fly(
    time: Res<Time<Real>>,
    mut hints: ResMut<HintsAway>,
    strip: Query<(&ComputedNode, &UiGlobalTransform, &Children), With<KeyStrip>>,
    mut nodes: Query<(&ComputedNode, &UiGlobalTransform, &mut UiTransform), With<StripHint>>,
) {
    let step = time.delta_secs() / FLIGHT_S;
    let gone = if hints.away {
        (hints.gone + step).min(1.0)
    } else {
        (hints.gone - step).max(0.0)
    };
    if hints.gone != gone {
        hints.gone = gone;
    }
    let Ok((laid, at, children)) = strip.single() else {
        return;
    };
    let strip = laid_rect(laid, at);
    let tab = Vec2::new(
        strip.max.x + GUTTER_PX - TAB_WIDTH_PX * 0.5,
        strip.center().y,
    );
    for hint in children {
        let Ok((laid, at, mut transform)) = nodes.get_mut(*hint) else {
            continue;
        };
        // Its place, without what this moved it by.
        let moved = match transform.translation {
            Val2 {
                x: Val::Px(x),
                y: Val::Px(y),
            } => Vec2::new(x, y),
            _ => Vec2::ZERO,
        };
        let place = at.translation * laid.inverse_scale_factor - moved;
        let turn = ((strip.max.x - place.x) / strip.width().max(1.0)).clamp(0.0, 1.0);
        let way = hints.way(turn);
        let by = (tab - place) * way;
        let next = UiTransform {
            translation: Val2::px(by.x, by.y),
            // Small enough at the end to go behind the tab.
            scale: Vec2::splat(1.0 - 0.95 * way),
            ..default()
        };
        if *transform != next {
            *transform = next;
        }
    }
}

type Strip = (With<KeyStrip>, Without<HintsTab>);

/// Beside the strip, wherever that shows or would show without the player's choice.
fn place_tab(
    hints: Res<HintsAway>,
    strip: Query<(&Node, &ComputedNode, &Visibility), Strip>,
    mut tab: Single<&mut Node, With<HintsTab>>,
) {
    let Ok((strip, laid, visibility)) = strip.single() else {
        return;
    };
    let shows = *visibility != Visibility::Hidden || hints.all_gone();
    set_display(&mut tab, shows && strip.display != Display::None);
    // The hints keep their size while they are away.
    let height = laid.size.y * laid.inverse_scale_factor;
    let Val::Px(bottom) = strip.bottom else {
        return;
    };
    let place = (
        px(bottom - REACH_DOWN_PX),
        px(height + REACH_UP_PX + REACH_DOWN_PX),
    );
    if height > 0.0 && (tab.bottom, tab.height) != place {
        (tab.bottom, tab.height) = place;
    }
}
