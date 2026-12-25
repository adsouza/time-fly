//! Fits the HUD's column (`super::altitude`) on a phone, where the touchscreens' buttons
//! (`super::climb_buttons`) leave it too tall for the room above the key strip: held sideways, or
//! upright with the phone's text set large, which makes the page narrower and shorter.
//!
//! Sideways, what doesn't fit goes beside the short lines at its foot, the compass and the location
//! button first and then the `Cruise` line, so none of it reaches the buttons at the top centre
//! however long the place's name is. If that isn't enough, the last of the place's lines go, and
//! on the lowest screens the key strip. Upright the column stays whole, the compass at its foot,
//! and the key strip makes room (owner, 2026-12-25).
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::climb_buttons::{ClimbButton, PILL_HEIGHT_PX};
use super::fps::CornerReadout;
use super::key_strip::KeyStrip;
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
    /// It stays where it is.
    Line,
    /// Where the fly is, on as many lines as that takes.
    Place,
    Cruise,
    Compass,
    Location,
}

pub(super) const PLACE_FONT_PX: f32 = 14.0;
/// One of the place's lines.
const PLACE_LINE_PX: f32 = PLACE_FONT_PX * 1.2;
/// Above and below them (`hud_readout_node`).
const PLACE_PADDING_PX: f32 = 3.0;
/// As wide as the latitude and longitude need.
const PLACE_MIN_WIDTH_PX: f32 = 134.0;

type RowNode = (Without<ClimbButton>, Without<KeyStrip>);

/// How the column fits.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Fit {
    compass_aside: bool,
    cruise_aside: bool,
    /// The most of the place's lines that there is room for.
    place_lines: Option<f32>,
    /// It takes the key strip's room too.
    over_the_strip: bool,
}

/// How the rows, by their heights (0 while hidden), fit in the `room` above the key strip, or in
/// the room there is `without_strip`.
fn fit(height: impl Fn(HudRow) -> f32, sideways: bool, room: f32, without_strip: f32) -> Fit {
    let taken = |rows: &[HudRow]| rows.iter().map(|&row| height(row)).sum::<f32>();
    let compass = taken(&[HudRow::Compass, HudRow::Location]);
    let cruise = taken(&[HudRow::Cruise]);
    let stays = taken(&[HudRow::Line, HudRow::Place]);
    let mut fit = Fit::default();
    if stays + cruise + compass <= room {
        return fit;
    }
    // Upright there is height to spare without the strip, and no width.
    let mut all = stays + cruise + compass;
    if sideways {
        fit.compass_aside = true;
        all -= compass;
        if all <= room {
            return fit;
        }
        fit.cruise_aside = true;
        all -= cruise;
        if all <= room {
            return fit;
        }
    }
    let others = all - height(HudRow::Place) + ROW_GAP_PX + PLACE_PADDING_PX;
    let lines = |room: f32| ((room - others) / PLACE_LINE_PX).floor();
    // Sideways the place's last lines go before the strip does.
    fit.over_the_strip = !sideways || lines(room) < 1.0;
    let room = if fit.over_the_strip {
        without_strip
    } else {
        room
    };
    if all > room {
        fit.place_lines = Some(lines(room).max(1.0));
    }
    fit
}

/// Where a node was last laid out (logical px).
pub(super) fn laid_rect(laid: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    let scale = laid.inverse_scale_factor;
    Rect::from_center_size(at.translation * scale, laid.size * scale)
}

/// The widest the place's lines may be with the touchscreens' buttons on `window`: up to the ones
/// at the top centre, or on a phone held upright up to the `corner`'s readouts.
fn place_width(window: &Window, corner: impl Iterator<Item = Rect>) -> f32 {
    let end = if is_sideways(window) {
        (window.width() - tilt_button::WIDTH_PX) * 0.5 - ASIDE_GAP_PX
    } else {
        // Its first readout is above the place's lines.
        corner
            .filter(|readout| readout.min.y > GUTTER_PX + 1.0 && !readout.is_empty())
            .map(|readout| readout.min.x - ROW_GAP_PX)
            .fold(f32::INFINITY, f32::min)
            .max(GUTTER_PX + PLACE_MIN_WIDTH_PX)
    };
    (end - GUTTER_PX).min(window.width() * 0.55)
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

pub(super) fn keep_off_the_strip(
    window: Query<&Window, With<PrimaryWindow>>,
    buttons: Query<&Node, With<ClimbButton>>,
    corner: Query<CornerParts, With<CornerReadout>>,
    mut strip: Query<StripParts, With<KeyStrip>>,
    mut rows: Query<(&HudRow, &mut Node, &ComputedNode), RowNode>,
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
    let height = |row| size(row).0 + if row == HudRow::Line { buttons_px } else { 0.0 };
    let mut fits = Fit::default();
    for (node, laid, at, mut visibility) in &mut strip {
        let strip = laid_rect(laid, at);
        if let Some(window) = window.filter(|_| node.display != Display::None)
            && strip.height() > 0.0
        {
            let [room, without] = [strip.min.y, strip.max.y].map(|end| end - GUTTER_PX);
            fits = fit(height, is_sideways(window), room, without);
        }
        visibility.set_if_neq(if fits.over_the_strip {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }

    let mut beside = size(HudRow::Line).1;
    if !fits.cruise_aside {
        beside = beside.max(size(HudRow::Cruise).1);
    }
    beside += ASIDE_GAP_PX;
    let (compass_height, compass_width) = size(HudRow::Compass);
    let location = beside + compass_width + ASIDE_GAP_PX;
    let max_width = window.map_or(PLACE_MAX_WIDTH, |window| {
        let corner = corner.iter().filter(|(.., seen)| seen.get());
        px(place_width(
            window,
            corner.map(|(laid, at, _)| laid_rect(laid, at)),
        ))
    });
    let max_height = fits
        .place_lines
        .map_or(auto(), |n| px(n * PLACE_LINE_PX + PLACE_PADDING_PX));

    let aside = |left: f32, bottom: f32| (PositionType::Absolute, px(left), px(bottom));
    for (&row, mut node, _) in &mut rows {
        let place = match row {
            HudRow::Compass if fits.compass_aside => aside(beside, 0.0),
            HudRow::Location if fits.compass_aside => aside(location, 0.0),
            HudRow::Cruise if fits.cruise_aside => aside(beside, compass_height),
            _ => (PositionType::Relative, auto(), auto()),
        };
        if (node.position_type, node.left, node.bottom) != place {
            (node.position_type, node.left, node.bottom) = place;
        }
        if row == HudRow::Place && (node.max_width, node.max_height) != (max_width, max_height) {
            (node.max_width, node.max_height) = (max_width, max_height);
        }
    }
}
