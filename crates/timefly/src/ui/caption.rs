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
use crate::region::navigate::NavigationNotices;
use crate::region::{RegionEntered, RegionLeft};
use crate::scene::fonts::FontRole;

/// The caption's font size (px): a little under the dive line's 24.
pub const CAPTION_FONT_PX: f32 = 22.0;
/// Where the line sits: this far down the window, in the lower third, above the key strip.
pub const CAPTION_TOP_PERCENT: f32 = 70.0;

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

/// What the caption shell keeps: the core's state, the stay count, and the caption showing
/// (its text and start time).
#[derive(Resource, Clone, Debug, Default)]
pub struct Captions {
    pub state: Option<CaptionState>,
    pub stay: u32,
    pub showing: Option<(String, f64)>,
}

pub struct CaptionUiPlugin;

impl Plugin for CaptionUiPlugin {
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
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_child((
            CaptionLineText,
            BackgroundColor(Color::NONE),
            Text::new(""),
            FontRole::Narrative.text_font(CAPTION_FONT_PX),
            TextColor(TEXT_COLOR.with_alpha(0.0)),
            Pickable::IGNORE,
        ));
}

// A wrapped control strip can reach above the nominal 70% anchor.
// Use the previous layout's logical dimensions, including a multi-line caption.
fn caption_top(viewport: f32, bottom: f32, strip: f32, line: f32) -> f32 {
    (viewport * CAPTION_TOP_PERCENT / 100.)
        .min(viewport - bottom - strip - line - 8.)
        .max(0.)
}

type Controls = (With<super::key_strip::KeyStrip>, Without<CaptionLine>);
type BusyLine = (
    Or<(With<DescendingCaption>, With<ReconstructLine>)>,
    Without<CaptionLine>,
);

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
    mut node: Query<(&mut Node, &ComputedNode), With<CaptionLine>>,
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
    if let Some(place) = place.0 {
        let age = YearsBp(place.era_years);
        let stay = captions.stay;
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
    let alpha = captions
        .showing
        .as_ref()
        .map_or(0.0, |(_, start)| caption_alpha(now_s - start));
    let region = geography
        .as_ref()
        .filter(|g| {
            !busy
                && !g.jurisdictions.is_empty()
                && place.0.is_some_and(|p| p.world == ShotWorld::Region)
        })
        .map(|g| g.jurisdictions.as_str());
    let line = captions
        .showing
        .as_ref()
        .map(|(s, _)| s.as_str())
        .or(region);
    let geographic = captions.showing.is_none() && region.is_some();
    let shown = line.is_some();
    if let Ok((mut node, layout)) = node.single_mut() {
        let top = match controls.single() {
            Ok((style, strip, target))
                if style.display != Display::None && target.logical_size().y > 0. =>
            {
                let bottom = if let Val::Px(v) = style.bottom { v } else { 0. };
                px(caption_top(
                    target.logical_size().y,
                    bottom,
                    strip.size.y * strip.inverse_scale_factor,
                    (layout.size.y * layout.inverse_scale_factor).max(CAPTION_FONT_PX * 1.3),
                ))
            }
            _ => percent(CAPTION_TOP_PERCENT),
        };
        if node.top != top {
            node.top = top;
        }

        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    if let (Ok((mut t, mut color, mut font, mut back)), Some(line)) = (text.single_mut(), line) {
        if geographic != (back.0 != Color::NONE) {
            *font = if geographic {
                crate::scene::fonts::map_font(16.)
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
}

#[cfg(test)]
mod tests;
