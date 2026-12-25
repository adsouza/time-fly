//! Fits the HUD's column (`super::altitude`) on a phone, where the touchscreens' buttons
//! (`super::climb_buttons`) leave it too tall for the room above the key strip: held sideways, or
//! upright with the phone's text set large, which makes the page narrower and shorter.
//!
//! Sideways, the position, the `Cruise` line and the location button go to the right of the compass,
//! which stays in the corner (owner, 2026-12-25). On lower screens the key strip goes too, and on
//! the lowest the altitude joins them. Upright the column stays whole, and the key strip makes room
//! (owner, 2026-12-25).
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::altitude::HudColumn;
use super::caption::{CAPTION_GAP_PX, CaptionLine};
use super::climb_buttons::{ClimbButton, PILL_HEIGHT_PX};
use super::fps::CornerReadout;
use super::key_strip::KeyStrip;
use super::slider::TimeSlider;
use super::{GUTTER_PX, tilt_button};
use crate::device_tilt::is_sideways;

/// Between the column's lines.
pub(super) const ROW_GAP_PX: f32 = 4.0;
/// Between the column and what goes beside it, or the buttons at the top centre.
const ASIDE_GAP_PX: f32 = 8.0;
pub(super) const PLACE_MAX_WIDTH: Val = Val::Vw(55.0);

/// A line of the column. The minimap, which only a key shows, isn't one.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HudRow {
    Compass,
    /// Where the fly is, on two lines where one is too wide.
    Place,
    Cruise,
    Altitude,
    Climb,
    Location,
}

/// As wide as the widest latitude and longitude need, and as most of them do.
pub(super) const PLACE_WIDTH_PX: f32 = 146.0;
const PLACE_MIN_WIDTH_PX: f32 = 134.0;
/// The height of its two lines.
const PLACE_HEIGHT_PX: f32 = 37.0;
/// The compass's with its longest heading, so what is beside it stays put as the fly turns.
const COMPASS_WIDTH_PX: f32 = 129.0;

type RowNode = (Without<ClimbButton>, Without<KeyStrip>);
type Caption = (With<CaptionLine>, Without<KeyStrip>, Without<HudRow>);
type ColumnNode = (
    With<HudColumn>,
    Without<HudRow>,
    Without<ClimbButton>,
    Without<KeyStrip>,
    Without<CaptionLine>,
);

/// How the column fits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Fit {
    /// The position, the `Cruise` line and the location button are beside the compass.
    place_aside: bool,
    altitude_aside: bool,
    /// It takes the key strip's room.
    over_the_strip: bool,
}

/// How the rows, by their heights (0 while hidden), fit in the `room` above the key strip, or in
/// the `whole` above the time slider's track.
fn fit(height: impl Fn(HudRow) -> f32, sideways: bool, room: f32, whole: f32) -> Fit {
    // There is no gap after the last.
    let taken = |rows: &[HudRow]| rows.iter().map(|&row| height(row)).sum::<f32>() - ROW_GAP_PX;
    let stays = taken(&[HudRow::Compass, HudRow::Altitude, HudRow::Climb]);
    let aside = taken(&[HudRow::Place, HudRow::Cruise, HudRow::Location]);
    let mut fit = Fit::default();
    if stays + ROW_GAP_PX + aside < room {
        return fit;
    }
    // Upright there is height to spare without the strip, and no width.
    fit.place_aside = sideways;
    if sideways && stays < room {
        return fit;
    }
    fit.over_the_strip = true;
    fit.altitude_aside = sideways && stays >= whole;
    fit
}

/// Where a node was last laid out (logical px).
pub(super) fn laid_rect(laid: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    let scale = laid.inverse_scale_factor;
    Rect::from_center_size(at.translation * scale, laid.size * scale)
}

/// The widest the place's lines may be with the touchscreens' buttons on `window`, starting `at`: up
/// to the ones at the top centre, or on a phone held upright up to the `corner`'s readouts.
fn place_width(window: &Window, at: Vec2, corner: impl Iterator<Item = Rect>) -> f32 {
    let (end, least) = if is_sideways(window) {
        let tilt = (window.width() - tilt_button::WIDTH_PX) * 0.5;
        (tilt - ASIDE_GAP_PX, PLACE_WIDTH_PX)
    } else {
        // Those beside one line of the place, or two.
        let end = corner
            .filter(|readout| {
                let beside = readout.min.y < at.y + PLACE_HEIGHT_PX && readout.max.y > at.y;
                beside && !readout.is_empty()
            })
            .map(|readout| readout.min.x - ROW_GAP_PX)
            .fold(f32::INFINITY, f32::min);
        (end, PLACE_MIN_WIDTH_PX)
    };
    (end - at.x).min(window.width() * 0.55).max(least)
}

type StripParts = (
    &'static Node,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static mut Visibility,
);
type CornerParts = (
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static InheritedVisibility,
);

#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn keep_off_the_strip(
    window: Query<&Window, With<PrimaryWindow>>,
    buttons: Query<&Node, With<ClimbButton>>,
    corner: Query<CornerParts, With<CornerReadout>>,
    caption: Query<(&Node, &ComputedNode), Caption>,
    track: Query<(&ComputedNode, &UiGlobalTransform), With<TimeSlider>>,
    mut strip: Query<StripParts, With<KeyStrip>>,
    mut rows: Query<(&HudRow, &mut Node, &ComputedNode), RowNode>,
    mut column: Query<&mut Node, ColumnNode>,
) {
    let buttons = buttons.iter().filter(|n| n.display != Display::None);
    let buttons = buttons.count() as f32;
    let window = window.single().ok().filter(|_| buttons > 0.0);
    // Everything as last laid out.
    let size = |row: HudRow| {
        let laid = rows
            .iter()
            .filter(|(kind, node, _)| **kind == row && node.display != Display::None)
            .map(|(_, _, laid)| laid.size.max(laid.content_size) * laid.inverse_scale_factor)
            .filter(|size| size.y > 0.0);
        laid.fold((0.0, 0.0_f32), |(height, width), size| {
            (height + size.y + ROW_GAP_PX, width.max(size.x))
        })
    };
    let buttons_px = buttons * (PILL_HEIGHT_PX + ROW_GAP_PX);
    let height = |row| {
        size(row).0
            + if row == HudRow::Climb {
                buttons_px
            } else {
                0.0
            }
    };
    let mut fits = Fit::default();
    for (node, laid, at, mut visibility) in &mut strip {
        let strip = laid_rect(laid, at);
        if let Some(window) = window.filter(|_| node.display != Display::None)
            && strip.height() > 0.0
        {
            let sideways = is_sideways(window);
            // Upright the caption goes between the column and the strip, sideways beside the
            // column.
            let caption = caption
                .iter()
                .filter(|(node, _)| !sideways && node.display != Display::None)
                .map(|(_, laid)| laid.size.y.max(laid.content_size.y) * laid.inverse_scale_factor)
                .map(|height| height + CAPTION_GAP_PX);
            let room = strip.min.y - GUTTER_PX - caption.sum::<f32>();
            let track = track.iter().map(|(laid, at)| laid_rect(laid, at).min.y);
            let whole = track.fold(strip.max.y, f32::max) - GUTTER_PX;
            fits = fit(height, sideways, room, whole);
        }
        visibility.set_if_neq(if fits.over_the_strip {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }

    // Beside the compass, and the lines under it.
    let mut left = COMPASS_WIDTH_PX.max(size(HudRow::Climb).1);
    if !fits.altitude_aside {
        left = left.max(size(HudRow::Altitude).1);
    }
    left += ASIDE_GAP_PX;
    let compass = size(HudRow::Compass).0;
    let cruise = size(HudRow::Place).0;
    let under = compass.max(cruise + size(HudRow::Cruise).0);
    let location = if fits.altitude_aside {
        left + size(HudRow::Altitude).1 + ASIDE_GAP_PX
    } else {
        left
    };
    let place_at = if fits.place_aside {
        vec2(left, 0.0)
    } else {
        vec2(0.0, compass)
    };
    let place_px = window.map(|window| {
        let corner = corner.iter().filter(|(.., seen)| seen.get());
        let corner = corner.map(|(laid, at, _)| laid_rect(laid, at));
        place_width(window, place_at + GUTTER_PX, corner)
    });
    let max_width = place_px.map_or(PLACE_MAX_WIDTH, px);
    // A line set aside would wrap in the width of those left in the column.
    let min_width = place_px
        .filter(|_| fits.place_aside)
        .map_or(auto(), |width| px(left + width));
    for mut column in &mut column {
        if column.min_width != min_width {
            column.min_width = min_width;
        }
    }

    let aside = |left: f32, top: f32| (PositionType::Absolute, px(left), px(top));
    for (&row, mut node, _) in &mut rows {
        let place = match row {
            HudRow::Place if fits.place_aside => aside(left, 0.0),
            HudRow::Cruise if fits.place_aside => aside(left, cruise),
            HudRow::Altitude if fits.altitude_aside => aside(left, under),
            HudRow::Location if fits.place_aside => aside(location, under),
            _ => (PositionType::Relative, auto(), auto()),
        };
        if (node.position_type, node.left, node.top) != place {
            (node.position_type, node.left, node.top) = place;
        }
        if row == HudRow::Place && node.max_width != max_width {
            node.max_width = max_width;
        }
    }
}
