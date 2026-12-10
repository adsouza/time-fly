//! The navigation overlay (M3 design §6.1, §8 A7, Review Focus 2): "Descending...", the
//! centred reconstruction line and the fallback notice. Navigation decides which show and
//! publishes [`NavigationNotices`]; this module only draws them, so navigation imports no UI.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::TEXT_COLOR;
use super::fonts::FontRole;
use crate::region::navigate::{
    CAPTION_TEXT, FALLBACK_NOTICE_TEXT, NavigationNotices, NavigationSystems, reconstruct_text,
};

/// Spawns the overlay nodes and keeps them in step with [`NavigationNotices`].
pub struct NavNoticeUiPlugin;

impl Plugin for NavNoticeUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NavigationNotices>()
            .add_systems(Startup, spawn_notices)
            .add_systems(Update, present_notices.after(NavigationSystems));
    }
}

/// The "Descending..." caption.
#[derive(Component)]
pub struct DescendingCaption;

/// The centred "Reconstructing the world as it was …" line's node, and its text.
#[derive(Component)]
pub struct ReconstructLine;

#[derive(Component)]
pub struct ReconstructLineText;

/// The "terrain detail unavailable here" notice.
#[derive(Component)]
pub struct FallbackNotice;

/// The backing behind the centred lines: dark and mostly opaque, so the white text reads over
/// white cloud as well as over dark ground (a dark text colour alone would vanish over the
/// night side, the sea and forest).
pub const LINE_BACKING: Color = Color::srgba(0.07, 0.08, 0.11, 0.88);
/// The centred lines' text: full-strength UI white.
pub const LINE_TEXT: Color = TEXT_COLOR;
/// A soft dark edge on the glyphs, for the backing's translucent part.
const LINE_SHADOW: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

/// The style of a centred line ("Descending…" and "Reconstructing the world as it was …"):
/// narrative text on a rounded, translucent dark backing.
fn centred_line() -> impl Bundle {
    (
        FontRole::Narrative.text_font(24.0),
        TextColor(LINE_TEXT),
        TextShadow {
            offset: Vec2::splat(1.0),
            color: LINE_SHADOW,
        },
        Node {
            padding: UiRect::axes(px(16), px(6)),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(LINE_BACKING),
        Pickable::IGNORE,
    )
}

fn spawn_notices(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Descending caption"),
            DescendingCaption,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(40),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_child((Text::new(CAPTION_TEXT), centred_line()));
    // The long-hold line: where the caption is, in its style (one line at a time).
    commands
        .spawn((
            Name::new("Reconstruct line"),
            ReconstructLine,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(40),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_child((ReconstructLineText, Text::new(""), centred_line()));
    // Short and out of the way: near the top, smaller and fainter than the caption.
    commands
        .spawn((
            Name::new("Fallback notice"),
            FallbackNotice,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: percent(8),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
        ))
        .with_child((
            Text::new(FALLBACK_NOTICE_TEXT),
            TextFont::from_font_size(16.0),
            TextColor(TEXT_COLOR.with_alpha(0.7)),
            Pickable::IGNORE,
        ));
}

/// The three overlay nodes' own queries: each excludes the other two, so all can be borrowed.
type CaptionNode = (
    With<DescendingCaption>,
    Without<FallbackNotice>,
    Without<ReconstructLine>,
);
type NoticeNode = (
    With<FallbackNotice>,
    Without<DescendingCaption>,
    Without<ReconstructLine>,
);
type ReconstructNode = (
    With<ReconstructLine>,
    Without<DescendingCaption>,
    Without<FallbackNotice>,
);

/// The caption, line and notice nodes.
#[derive(SystemParam)]
struct NavUi<'w, 's> {
    caption: Query<'w, 's, &'static mut Node, CaptionNode>,
    notice: Query<'w, 's, &'static mut Node, NoticeNode>,
    reconstruct: Query<'w, 's, &'static mut Node, ReconstructNode>,
    reconstruct_text: Query<'w, 's, &'static mut Text, With<ReconstructLineText>>,
}

/// Shows or hides a UI node.
fn show_node(node: &mut Mut<Node>, shown: bool) {
    let display = if shown { Display::Flex } else { Display::None };
    if node.display != display {
        node.display = display;
    }
}

fn present_notices(notices: Res<NavigationNotices>, mut ui: NavUi) {
    if let Some(age) = notices.age {
        let line = reconstruct_text(age);
        for mut text in &mut ui.reconstruct_text {
            if text.0 != line {
                text.0 = line.clone();
            }
        }
    }
    for mut node in &mut ui.reconstruct {
        show_node(&mut node, notices.age.is_some());
    }
    for mut node in &mut ui.caption {
        show_node(&mut node, notices.caption);
    }
    for mut node in &mut ui.notice {
        show_node(&mut node, notices.notice);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG relative luminance of a linear-RGB colour.
    fn luminance(c: LinearRgba) -> f32 {
        0.2126 * c.red + 0.7152 * c.green + 0.0722 * c.blue
    }

    /// WCAG contrast ratio between two luminances.
    fn contrast(a: f32, b: f32) -> f32 {
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// The backing laid over a ground colour, blended in linear light as the GPU does.
    fn backed(ground: LinearRgba) -> LinearRgba {
        let back = LinearRgba::from(LINE_BACKING);
        let a = back.alpha;
        LinearRgba::rgb(
            back.red * a + ground.red * (1.0 - a),
            back.green * a + ground.green * (1.0 - a),
            back.blue * a + ground.blue * (1.0 - a),
        )
    }

    #[test]
    fn the_centred_lines_read_over_white_cloud_and_black_ground() {
        let text = luminance(LinearRgba::from(LINE_TEXT));
        assert_eq!(
            LinearRgba::from(LINE_TEXT).alpha,
            1.0,
            "the text is not faded"
        );
        // WCAG AA's 4.5:1 for body text (stricter than the 3:1 for 24 px), over the worst
        // cases at either end. The GPU blends in linear light, so over white cloud the backing
        // comes out much lighter than its alpha suggests: 0.78 read as mid-grey.
        for (ground, name) in [
            (LinearRgba::WHITE, "white cloud"),
            (LinearRgba::BLACK, "black ground"),
        ] {
            let ratio = contrast(text, luminance(backed(ground)));
            assert!(ratio >= 4.5, "{ratio:.2}:1 over {name}");
        }
    }
}
