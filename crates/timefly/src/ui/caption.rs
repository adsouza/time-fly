//! Captions from the chronology (M5 plan, D5; Task 6): one centred line in the lower third, in
//! the narrative serif, naming what happened at the place below the fly.
//!
//! The choice is the core's [`caption_step`]; this plugin is the shell. Each frame it gathers:
//!
//! - **The point and age** from [`FlyPlace`]: the ground below the fly and the era shown (the
//!   region's snapshot in a region, the globe's time on the globe). No place, no captions.
//! - **The stay count**, which goes up on every `RegionEntered` (a dive's arrival and a hop's
//!   swap) and `RegionLeft`.
//! - **The centred line**: while "Descending…" or the reconstruction line shows, or the cloud is
//!   up, captions wait ([`NavigationNotices`]).
//!
//! It then fades the text node: in over [`CAPTION_FADE_IN_S`], held for [`CAPTION_HOLD_S`], out
//! over [`CAPTION_FADE_OUT_S`] ([`caption_alpha`]), on the [`LoadClock`].
//!
//! In a region with no chronology caption showing, the line names the place's states instead; an
//! occupation's earlier occupiers follow on lines of their own, oldest first, smaller and dimmer
//! (Tony, 17 December 2026), and the block grows upward from the bottom anchor.

use bevy::prelude::*;
use timefly_core::culture::{
    CAPTION_FADE_IN_S, CAPTION_FADE_OUT_S, CAPTION_HOLD_S, CAPTION_OPACITY, CAPTION_TOTAL_S,
    CaptionChange, CaptionInput, CaptionState, Chronology, Regions, caption_step,
};
use timefly_core::deep_time::{StopCatalog, YearsBp};
use timefly_core::geo::latlon_to_geo;

use super::TEXT_COLOR;
use super::notices::{DescendingCaption, ReconstructLine};
use super::position::{FlyPlace, ShotWorld};
use crate::clock::{LoadClock, add_load_clock};
use crate::navigation::NavigationNotices;
use crate::region::{RegionEntered, RegionLeft};
use crate::scene::fonts::FontRole;

/// The caption's font size (px): a little under the dive line's 24.
pub const CAPTION_FONT_PX: f32 = 22.0;
/// Where the line sits: this far down the window, in the lower third, above the key strip.
pub const CAPTION_TOP_PERCENT: f32 = 70.0;
/// The geographic line's font size (px).
const GEOGRAPHIC_FONT_PX: f32 = 16.0;
/// The earlier occupiers' lines, against the geographic line.
const HISTORY_SCALE: f32 = 0.8;
const HISTORY_ALPHA: f32 = 0.7;

/// The caption's opacity `elapsed_s` after it started: fading in, held at [`CAPTION_OPACITY`],
/// fading out, then 0.
pub fn caption_alpha(elapsed_s: f64) -> f32 {
    let t = elapsed_s.max(0.0);
    let strength = if t < CAPTION_FADE_IN_S {
        t / CAPTION_FADE_IN_S
    } else if t < CAPTION_FADE_IN_S + CAPTION_HOLD_S {
        1.0
    } else {
        (1.0 - (t - CAPTION_FADE_IN_S - CAPTION_HOLD_S) / CAPTION_FADE_OUT_S).max(0.0)
    };
    CAPTION_OPACITY * strength as f32
}

/// The caption line's node.
#[derive(Component)]
pub struct CaptionLine;

/// The caption line's text.
#[derive(Component)]
pub struct CaptionLineText;

/// The earlier occupiers below the geographic line, one per line.
#[derive(Component)]
pub struct CaptionHistoryText;

/// What the caption shell keeps: the core's state, the stay count, and the caption showing
/// (its text and start time).
#[derive(Resource, Clone, Debug, Default)]
pub struct Captions {
    pub state: Option<CaptionState>,
    pub stay: u32,
    pub showing: Option<(String, f64)>,
    /// What the place was, but for where, when a caption was last looked for, and when that was.
    looked: Option<(Looked, f64)>,
}

/// The age, the stay, whether a centred line is up, and the world.
type Looked = (u64, u32, bool, ShotWorld);

/// How often (s) a place where nothing shows is asked for a caption: the search goes through every
/// landmark, wall and canal, and a fly takes minutes to cross a region.
const LOOK_EVERY_S: f64 = 0.25;

impl Captions {
    /// Whether to look for a caption now: always when more than the position has changed.
    fn looks(&mut self, now: Looked, now_s: f64) -> bool {
        let waits = self.showing.is_none()
            && self.looked.is_some_and(|(then, at)| {
                then == now && (0.0..LOOK_EVERY_S).contains(&(now_s - at))
            });
        if !waits {
            self.looked = Some((now, now_s));
        }
        !waits
    }
}

pub struct CaptionUiPlugin;

impl Plugin for CaptionUiPlugin {
    #[tracing::instrument(name = "CaptionUiPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        add_load_clock(app);
        app.add_message::<RegionEntered>()
            .add_message::<RegionLeft>()
            .init_resource::<Captions>()
            .init_resource::<FlyPlace>()
            .add_systems(Startup, spawn_caption)
            // After the worlds write the fly's place (`Update`).
            .add_systems(
                PostUpdate,
                update_caption.after(crate::globe::political::PoliticalCaptionUpdate),
            );
    }
}

fn spawn_caption(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Caption line"),
            CaptionLine,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(CAPTION_TOP_PERCENT),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|line| {
            line.spawn((
                CaptionLineText,
                BackgroundColor(Color::NONE),
                Text::new(""),
                FontRole::Narrative.text_font(CAPTION_FONT_PX),
                TextColor(TEXT_COLOR.with_alpha(0.0)),
                Pickable::IGNORE,
            ));
            line.spawn((
                CaptionHistoryText,
                Node {
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(super::HUD_READOUT_COLOR),
                Text::new(""),
                crate::scene::fonts::map_font(GEOGRAPHIC_FONT_PX * HISTORY_SCALE),
                TextLayout::justify(Justify::Center),
                TextColor(TEXT_COLOR.with_alpha(HISTORY_ALPHA)),
                Pickable::IGNORE,
            ));
        });
}

// A wrapped control strip can reach above the nominal 70% anchor.
// Use the previous layout's logical dimensions, including a multi-line caption.
fn caption_top(viewport: f32, bottom: f32, strip: f32, line: f32) -> f32 {
    (viewport * CAPTION_TOP_PERCENT / 100.)
        .min(viewport - bottom - strip - line - 8.)
        .max(0.)
}

type Controls = (
    With<super::key_strip::KeyStrip>,
    Without<CaptionLine>,
    Without<CaptionHistoryText>,
);
type BusyLine = (
    Or<(With<DescendingCaption>, With<ReconstructLine>)>,
    Without<CaptionLine>,
    Without<CaptionHistoryText>,
);
type LineNode = (With<CaptionLine>, Without<CaptionHistoryText>);
type HistoryText = (
    With<CaptionHistoryText>,
    Without<CaptionLine>,
    Without<CaptionLineText>,
);

fn step_chronology(
    captions: &mut Captions,
    place: Option<super::position::Place>,
    busy: bool,
    now_s: f64,
    wall: &crate::landmarks::wall_scene::WallData,
) {
    if let Some(place) = place {
        let age = YearsBp(place.era_years);
        let stay = captions.stay;
        if !captions.looks((place.era_years.to_bits(), stay, busy, place.world), now_s) {
            return;
        }
        let state = captions
            .state
            .take()
            .unwrap_or_else(|| CaptionState::new(age, stay));
        let input = CaptionInput {
            chron: Chronology::shipped(),
            regions: Regions::shipped(),
            stops: StopCatalog::shipped(),
            geo: latlon_to_geo(place.lat_deg, place.lon_deg),
            age,
            stay,
            in_region: place.world == ShotWorld::Region,
            centred_line_busy: busy,
            now_s,
            wall: wall.sections(),
            canals: Some(crate::region::canals::courses()),
        };
        let (change, next) = caption_step(&input, &state);
        captions.state = Some(next);
        match change {
            CaptionChange::Show(c) => captions.showing = Some((c.text, now_s)),
            CaptionChange::Cancel => captions.showing = None,
            CaptionChange::None => {}
        }
    } else {
        captions.showing = None;
    }

    if captions
        .showing
        .as_ref()
        .is_some_and(|(_, start)| now_s - start >= CAPTION_TOTAL_S)
    {
        captions.showing = None;
    }
}

fn shown_strip_bottom(style: &Node, target: &bevy::ui::ComputedUiRenderTargetInfo) -> Option<f32> {
    if style.display == Display::None || target.logical_size().y <= 0. {
        return None;
    }
    Some(if let Val::Px(v) = style.bottom { v } else { 0. })
}

fn caption_node_top(
    controls: Option<(&Node, &ComputedNode, &bevy::ui::ComputedUiRenderTargetInfo)>,
    layout: &ComputedNode,
) -> Val {
    let Some((style, strip, target)) = controls else {
        return percent(CAPTION_TOP_PERCENT);
    };
    let Some(bottom) = shown_strip_bottom(style, target) else {
        return percent(CAPTION_TOP_PERCENT);
    };
    px(caption_top(
        target.logical_size().y,
        bottom,
        strip.size.y * strip.inverse_scale_factor,
        (layout.size.y * layout.inverse_scale_factor).max(CAPTION_FONT_PX * 1.3),
    ))
}

fn sync_caption_history(node: &mut Node, text: &mut Text, earlier: &[String]) {
    let display = if earlier.is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    if node.display != display {
        node.display = display;
    }
    if text.0.lines().ne(earlier.iter().map(String::as_str)) {
        text.0 = earlier.join("\n");
    }
}

fn sync_caption_text(
    t: &mut Text,
    color: &mut TextColor,
    font: &mut TextFont,
    back: &mut BackgroundColor,
    line: &str,
    geographic: bool,
    alpha: f32,
) {
    if geographic != (back.0 != Color::NONE) {
        *font = if geographic {
            crate::scene::fonts::map_font(GEOGRAPHIC_FONT_PX)
        } else {
            FontRole::Narrative.text_font(CAPTION_FONT_PX)
        };
        back.0 = if geographic {
            super::HUD_READOUT_COLOR
        } else {
            Color::NONE
        };
    }
    if t.0 != line {
        t.0.clear();
        t.0.push_str(line);
    }
    let want = TEXT_COLOR.with_alpha(if geographic { 1. } else { alpha });
    if color.0 != want {
        color.0 = want;
    }
}

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
fn update_caption(
    place: Res<FlyPlace>,
    geography: Option<Res<crate::globe::political::FlightCaption>>,
    clock: Res<LoadClock>,
    notices: Option<Res<NavigationNotices>>,
    mut entered: MessageReader<RegionEntered>,
    mut left: MessageReader<RegionLeft>,
    lines: Query<&Node, BusyLine>,
    mut captions: ResMut<Captions>,
    controls: Query<(&Node, &ComputedNode, &bevy::ui::ComputedUiRenderTargetInfo), Controls>,
    mut node: Query<(&mut Node, &ComputedNode), LineNode>,
    mut history: Query<(&mut Node, &mut Text), HistoryText>,
    mut text: Query<
        (
            &mut Text,
            &mut TextColor,
            &mut TextFont,
            &mut BackgroundColor,
        ),
        With<CaptionLineText>,
    >,
    wall: crate::landmarks::wall_scene::WallData,
) {
    let moves = entered.read().count() + left.read().count();
    captions.stay = captions.stay.wrapping_add(moves as u32);
    let now_s = clock.elapsed_s;

    let busy =
        notices.is_some_and(|n| n.clouded) || lines.iter().any(|n| n.display != Display::None);
    step_chronology(&mut captions, place.0, busy, now_s, &wall);

    let alpha = captions
        .showing
        .as_ref()
        .map_or(0.0, |(_, start)| caption_alpha(now_s - start));
    let region = geography.as_ref().filter(|g| {
        !busy
            && !g.jurisdictions.is_empty()
            && place.0.is_some_and(|p| p.world == ShotWorld::Region)
    });
    let earlier = region
        .filter(|_| captions.showing.is_none())
        .map_or(&[][..], |g| g.history.as_slice());
    let region = region.map(|g| g.jurisdictions.as_str());
    let line = captions
        .showing
        .as_ref()
        .map(|(s, _)| s.as_str())
        .or(region);
    let geographic = captions.showing.is_none() && region.is_some();
    if let Ok((mut node, layout)) = node.single_mut() {
        let top = caption_node_top(controls.single().ok(), layout);
        if node.top != top {
            node.top = top;
        }
        let display = if line.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
    }
    if let Ok((mut node, mut t)) = history.single_mut() {
        sync_caption_history(&mut node, &mut t, earlier);
    }
    if let (Ok((mut t, mut color, mut font, mut back)), Some(line)) = (text.single_mut(), line) {
        sync_caption_text(
            &mut t, &mut color, &mut font, &mut back, line, geographic, alpha,
        );
    }
}

#[cfg(test)]
mod tests;
