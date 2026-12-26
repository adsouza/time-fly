//! The panel the benches end on (owner request): a translucent box at the top centre with a bold
//! headline and an optional smaller second line. The region and low-flight benches
//! ([`super::region::banner`]) and the journey bench ([`super::journey`]) each spawn one with
//! their plugin and write their own text into it.

use bevy::prelude::*;

use crate::scene::fonts::FontRole;

/// The banner's root node.
#[derive(Component)]
pub struct BenchBanner;

/// The banner's main line.
#[derive(Component)]
pub struct BenchBannerText;

/// The banner's second line.
#[derive(Component)]
pub struct BenchBannerDetail;

/// The panel's colour: about 55% black.
pub const BANNER_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);

/// The banner's main line.
pub type MainQuery<'w, 's> =
    Query<'w, 's, &'static mut Text, (With<BenchBannerText>, Without<BenchBannerDetail>)>;

/// The banner's second line and its node.
pub type DetailQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Text, &'static mut Node),
    (With<BenchBannerDetail>, Without<BenchBannerText>),
>;

/// Spawns the banner, named `name`.
pub fn spawn_bench_banner(commands: &mut Commands, name: &'static str) {
    commands
        .spawn((
            Name::new(name),
            BenchBanner,
            // Above the captions; the "Descending..." caption sits at
            // 40% of the height and the fallback notice at 8%, below this.
            GlobalZIndex(10),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(10),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(16), px(6)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(BANNER_COLOR),
                Pickable::IGNORE,
            ))
            .with_children(|panel| {
                panel.spawn((
                    BenchBannerText,
                    Text::new(""),
                    FontRole::UiBold.text_font(20.0),
                    TextColor(Color::WHITE),
                    Pickable::IGNORE,
                ));
                panel.spawn((
                    BenchBannerDetail,
                    Text::new(""),
                    TextFont::from_font_size(14.0),
                    TextColor(Color::WHITE.with_alpha(0.8)),
                    Node {
                        display: Display::None,
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            });
        });
}

/// Writes the banner's lines; the second line's node shows only when there is one.
pub fn write_banner(
    line: &str,
    second: Option<&str>,
    main: &mut MainQuery,
    detail: &mut DetailQuery,
) {
    for mut text in main {
        line.clone_into(&mut text.0);
    }
    for (mut text, mut node) in detail {
        let display = if second.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        second.unwrap_or_default().clone_into(&mut text.0);
    }
}
