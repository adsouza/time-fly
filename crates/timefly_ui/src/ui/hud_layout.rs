//! Shared HUD layout markers, dimensions, and tiny display helpers used across `ui` plugins so
//! layout coordination does not tie every readout, button, and overlay into one import cycle.

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

use crate::flight_input::Way;

/// Space between the column's lines.
pub(super) const ROW_GAP_PX: f32 = 4.0;
/// Maximum width of the place readout.
pub(super) const PLACE_MAX_WIDTH: Val = Val::Vw(55.0);
/// As wide as the widest latitude and longitude need, and as most of them do.
pub(super) const PLACE_WIDTH_PX: f32 = 146.0;
/// Space between the caption line and the widgets above or below it.
pub(super) const CAPTION_GAP_PX: f32 = 8.0;
/// The gap (logical px) between the key strip and the slider block under it.
pub const STRIP_GAP_PX: f32 = 6.0;
/// Idle opacity of the time slider and matching key-strip chip fill.
pub const IDLE_OPACITY: f32 = 0.3;

/// What a touchscreen climb button covers of the world (px).
pub(super) const PILL_HEIGHT_PX: f32 = 28.0;
pub(super) const PILL_PX: Vec2 = Vec2::new(80.0, PILL_HEIGHT_PX);
/// Touch margin around the pill buttons (px).
pub(super) const REACH_PX: Vec2 = Vec2::new(8.0, 8.0);

/// Sound button and top-centre button-row geometry (px).
pub(super) const SOUND_BUTTON_WIDTH_PX: f32 = 44.0;
/// Where the buttons at the top centre start: high enough to end above the corner's second readout.
pub(super) const SOUND_TOP_PX: f32 = 8.0;
/// Between the button and what is above and below it.
pub(super) const SOUND_GAP_PX: f32 = 6.0;
/// Where the lower of the two buttons at the top centre ends.
pub(super) const SOUND_ENDS_PX: f32 = SOUND_TOP_PX + 2.0 * PILL_HEIGHT_PX + SOUND_GAP_PX;

/// Width of the tilt-to-steer button (px).
pub(super) const TILT_WIDTH_PX: f32 = 150.0;

/// Root marker for the left HUD column.
#[derive(Component)]
pub struct HudColumn;

/// A line of the HUD column. The minimap, which only a key shows, isn't one.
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

/// The root node of the chronology caption line.
#[derive(Component)]
pub struct CaptionLine;

/// The root node of the key strip.
#[derive(Component)]
pub struct KeyStrip;

/// How tall the hints are (logical px) with the window's whole width to themselves.
#[derive(Component, Default)]
pub struct FullHeight(pub f32);

/// One hint's node (its chips and word) in the strip.
#[derive(Component)]
pub struct StripHint;

/// Root node of the time slider.
#[derive(Component)]
pub struct SliderRoot;

/// Marker for the touchscreen sound toggle button.
#[derive(Component)]
pub(super) struct SoundButton;

/// Marker for the touchscreen sound sliders panel.
#[derive(Component)]
pub(super) struct SoundPanel;

/// Marker for the tilt-to-steer button.
#[derive(Component)]
pub(super) struct TiltButton;

/// A touchscreen climb/descend button.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(super) struct ClimbButton {
    pub(super) way: Way,
    /// 1, or less while it has nowhere to go.
    pub(super) opacity: f32,
    /// What holds it down, and since when (s).
    pub(super) press: Option<(bevy::picking::pointer::PointerId, f64)>,
}

impl ClimbButton {
    pub(super) fn new(way: Way) -> Self {
        Self {
            way,
            opacity: 1.0,
            press: None,
        }
    }
}

/// Whether the hints are away or on their way there, and how far.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct HintsAway {
    pub(super) away: bool,
    /// 0 in their places, 1 in the tab.
    pub(super) gone: f32,
}

impl HintsAway {
    /// All of them are in the tab.
    pub(super) fn all_gone(self) -> bool {
        self.gone >= 1.0
    }
}

/// The laid-out logical rectangle of a UI node.
pub(super) fn laid_rect(laid: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    let scale = laid.inverse_scale_factor;
    Rect::from_center_size(at.translation * scale, laid.size * scale)
}

/// Toggle `Display::Flex` / `Display::None` only when changed.
pub(super) fn set_display(node: &mut Mut<Node>, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}
