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
        .with_child((
            Text::new(CAPTION_TEXT),
            FontRole::Narrative.text_font(24.0),
            TextColor(TEXT_COLOR.with_alpha(0.85)),
            Pickable::IGNORE,
        ));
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
        .with_child((
            ReconstructLineText,
            Text::new(""),
            FontRole::Narrative.text_font(24.0),
            TextColor(TEXT_COLOR.with_alpha(0.85)),
            Pickable::IGNORE,
        ));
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
