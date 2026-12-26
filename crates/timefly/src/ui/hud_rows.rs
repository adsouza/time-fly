//! Fits the HUD's column (`super::altitude`) on a phone, where the touchscreens' buttons
//! (`super::climb_buttons`) leave it too tall for the room above the key strip: held sideways, or
//! upright with the phone's text set large, which makes the page narrower and shorter.
//!
//! Sideways, the position, the `Cruise` line and the location button are to the right of the compass,
//! which stays in the corner. On low screens the compass goes, the altitude takes its corner and
//! the hints stay (owner, 2026-12-25), on the lowest to the right of the buttons. Upright the column
//! stays whole, and the key strip makes room (owner, 2026-12-25).
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use super::altitude::HudColumn;
use super::caption::{CAPTION_GAP_PX, CaptionLine};
use super::climb_buttons::{ClimbButton, PILL_HEIGHT_PX, PILL_PX};
use super::fps::CornerReadout;
use super::hints_tab::HintsAway;
use super::hud_scale::ui_scale_factor;
use super::key_strip::{FullHeight, KeyStrip};
use super::{GUTTER_PX, sound_panel, tilt_button};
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

/// Where the key strip's hints go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Hints {
    #[default]
    Below,
    /// To the right of the last button, which reaches down beside them.
    BesideTheLastButton,
    BesideTheColumn,
    Hidden,
}

impl Hints {
    /// How far in from the left they start, beside lines `lines_px` wide.
    fn start_px(self, lines_px: f32) -> f32 {
        match self {
            Hints::Below | Hints::Hidden => 0.0,
            Hints::BesideTheLastButton => PILL_PX.x + ASIDE_GAP_PX,
            Hints::BesideTheColumn => lines_px + ASIDE_GAP_PX,
        }
    }
}

/// How the column fits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Fit {
    /// The position, the `Cruise` line and the location button are to the right of the first line.
    place_aside: bool,
    no_compass: bool,
    hints: Hints,
}

/// How the rows, by their heights (0 while hidden), fit in the `room` above the key strip.
fn fit(height: impl Fn(HudRow) -> f32, sideways: bool, room: f32) -> Fit {
    // There is no gap after the last.
    let taken = |rows: &[HudRow]| rows.iter().map(|&row| height(row)).sum::<f32>() - ROW_GAP_PX;
    let low = taken(&[HudRow::Altitude, HudRow::Climb]);
    let stays = low + height(HudRow::Compass);
    let mut fit = Fit::default();
    if !sideways {
        // Upright there is height to spare without the strip, and no width.
        let rest = taken(&[HudRow::Place, HudRow::Cruise, HudRow::Location]);
        if stays + ROW_GAP_PX + rest >= room {
            fit.hints = Hints::Hidden;
        }
        return fit;
    }
    // However high the screen is (owner, 2026-12-25).
    fit.place_aside = true;
    fit.no_compass = stays >= room;
    fit.hints = if GUTTER_PX + room <= sound_panel::ENDS_PX {
        Hints::Hidden
    } else if low < room {
        Hints::Below
    } else if low - PILL_HEIGHT_PX - ROW_GAP_PX < room {
        Hints::BesideTheLastButton
    } else {
        Hints::BesideTheColumn
    };
    fit
}

/// Where a node was last laid out (logical px).
pub(super) fn laid_rect(laid: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    let scale = laid.inverse_scale_factor;
    Rect::from_center_size(at.translation * scale, laid.size * scale)
}

/// The widest the place's lines may be with the touchscreens' buttons on `window`, starting `at`: up
/// to the ones at the top centre, or on a phone held upright up to the `corner`'s readouts.
fn place_width(
    window: &Window,
    ui_scale: f32,
    at: Vec2,
    corner: impl Iterator<Item = Rect>,
) -> f32 {
    let width = window.width() / ui_scale;
    let (end, least) = if is_sideways(window) {
        let tilt = (width - tilt_button::WIDTH_PX) * 0.5;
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
    (end - at.x).min(width * 0.55).max(least)
}

type StripParts = (
    &'static mut Node,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static FullHeight,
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
    scale: Option<Res<UiScale>>,
    buttons: Query<&Node, (With<ClimbButton>, Without<KeyStrip>)>,
    corner: Query<CornerParts, With<CornerReadout>>,
    caption: Query<(&Node, &ComputedNode), Caption>,
    mut strip: Query<StripParts, With<KeyStrip>>,
    mut rows: Query<(&HudRow, &mut Node, &ComputedNode), RowNode>,
    mut column: Query<&mut Node, ColumnNode>,
    away: Option<Res<HintsAway>>,
    mut compass_px: Local<f32>,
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
    // Its height stays known while it is away.
    if size(HudRow::Compass).0 > 0.0 {
        *compass_px = size(HudRow::Compass).0;
    }
    let buttons_px = buttons * (PILL_HEIGHT_PX + ROW_GAP_PX);
    let height = |row| match row {
        HudRow::Compass => *compass_px,
        HudRow::Climb => size(row).0 + buttons_px,
        _ => size(row).0,
    };
    let lines_px = COMPASS_WIDTH_PX.max(size(HudRow::Climb).1);
    // The hints' room is the column's once they are in their tab.
    let away = away.is_some_and(|hints| hints.all_gone());
    let mut fits = Fit::default();
    for (mut node, laid, at, full, mut visibility) in &mut strip {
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
            let hints = if away { 0.0 } else { full.0 };
            let room = strip.max.y - hints - GUTTER_PX - caption.sum::<f32>();
            fits = fit(height, sideways, room);
        }
        let start = px(GUTTER_PX + fits.hints.start_px(lines_px));
        if node.left != start {
            node.left = start;
        }
        visibility.set_if_neq(if away || fits.hints == Hints::Hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }

    // Beside the compass, and the lines under it.
    let left = lines_px.max(size(HudRow::Altitude).1) + ASIDE_GAP_PX;
    let compass = *compass_px;
    let cruise = size(HudRow::Place).0;
    let location = if fits.no_compass {
        // The hints may be right under the `Cruise` line.
        vec2(left + PLACE_WIDTH_PX + ASIDE_GAP_PX, cruise)
    } else {
        vec2(left, compass.max(cruise + size(HudRow::Cruise).0))
    };
    let place_at = if fits.place_aside {
        vec2(left, 0.0)
    } else {
        vec2(0.0, compass)
    };
    let ui_scale = ui_scale_factor(scale.as_deref());
    let place_px = window.map(|window| {
        let corner = corner.iter().filter(|(.., seen)| seen.get());
        let corner = corner.map(|(laid, at, _)| laid_rect(laid, at));
        place_width(window, ui_scale, place_at + GUTTER_PX, corner)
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

    for (&row, mut node, _) in &mut rows {
        let aside = match row {
            HudRow::Place => Some(vec2(left, 0.0)),
            HudRow::Cruise => Some(vec2(left, cruise)),
            HudRow::Location => Some(location),
            HudRow::Compass | HudRow::Altitude | HudRow::Climb => None,
        };
        let aside = aside.filter(|_| fits.place_aside);
        let place = aside.map_or((PositionType::Relative, auto(), auto()), |at| {
            (PositionType::Absolute, px(at.x), px(at.y))
        });
        if (node.position_type, node.left, node.top) != place {
            (node.position_type, node.left, node.top) = place;
        }
        let display = if row == HudRow::Compass && fits.no_compass {
            Display::None
        } else {
            Display::Flex
        };
        if row == HudRow::Compass && node.display != display {
            node.display = display;
        }
        if row == HudRow::Place && node.max_width != max_width {
            node.max_width = max_width;
        }
    }
}
