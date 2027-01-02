//! The credits overlay: `Esc` toggles a scrollable panel with every dataset's citation and
//! licence (`assets/credits.txt`).

use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;

use super::copyable::EscapeTaken;
use super::{BlocksCamera, GUTTER_PX, TEXT_COLOR};
use crate::scene::fonts::FontRole;

/// The credits text, compiled in so it can never go missing.
pub const CREDITS_TEXT: &str = include_str!("../../../timefly/assets/credits.txt");

/// The overlay's heading.
pub const CREDITS_TITLE: &str = "Credits  (Esc to close)";

pub use crate::ui_bridge::{CREDITS_KEY, CreditsOpen};

const OVERLAY_COLOR: Color = Color::srgba(0.02, 0.025, 0.04, 0.92);

/// The overlay's root node.
#[derive(Component)]
pub struct CreditsOverlay;

/// The overlay's display for an open state.
pub fn credits_display(open: bool) -> Display {
    if open { Display::Flex } else { Display::None }
}

pub struct CreditsPlugin;

impl Plugin for CreditsPlugin {
    #[tracing::instrument(name = "CreditsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<CreditsOpen>()
            .add_systems(Startup, spawn_credits)
            .add_systems(Update, (toggle_credits, show_credits).chain());
    }
}

fn spawn_credits(
    mut commands: Commands,
    #[cfg(not(target_arch = "wasm32"))] newer: Option<
        Res<timefly_shell::updates::data::MapDataDate>,
    >,
) {
    commands
        .spawn((
            Name::new("Credits"),
            CreditsOverlay,
            BlocksCamera,
            GlobalZIndex(100),
            Node {
                display: credits_display(false),
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                padding: UiRect::all(px(GUTTER_PX * 2.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(10),
                ..default()
            },
            BackgroundColor(OVERLAY_COLOR),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new(CREDITS_TITLE),
                FontRole::Narrative.text_font(22.0),
                TextColor(TEXT_COLOR),
            ));
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(date) = newer {
                root.spawn((
                    Text::new(format!("Map data of {}", date.0)),
                    TextFont::from_font_size(15.0),
                    TextColor(TEXT_COLOR),
                ));
            }
            root.spawn((
                ScrollArea,
                Node {
                    max_width: px(860),
                    width: percent(100),
                    flex_grow: 1.0,
                    overflow: Overflow::scroll_y(),
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
            ))
            .with_children(|scroll| {
                scroll.spawn((
                    Text::new(CREDITS_TEXT),
                    TextFont::from_font_size(15.0),
                    TextColor(TEXT_COLOR),
                ));
            });
        });
}

pub(super) fn toggle_credits(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    // An `Esc` that dropped the focus from a copyable message, or called off a flight to a
    // place, is not a credits toggle.
    taken: Option<Res<EscapeTaken>>,
    mut open: ResMut<CreditsOpen>,
) {
    if taken.is_some_and(|t| t.0) {
        return;
    }
    if keys.is_some_and(|k| k.just_pressed(CREDITS_KEY)) {
        open.0 = !open.0;
        info!(open = open.0, "credits");
    }
}

fn show_credits(open: Res<CreditsOpen>, mut overlays: Query<&mut Node, With<CreditsOverlay>>) {
    if !open.is_changed() {
        return;
    }
    let display = credits_display(open.0);
    for mut node in &mut overlays {
        if node.display != display {
            node.display = display;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins(CreditsPlugin);
        app.update();
        app
    }

    #[test]
    fn the_heading_is_narrative_and_the_body_is_the_ui_font() {
        use crate::scene::fonts::{FontRole, font_of};
        let mut app = app();
        assert_eq!(
            font_of(&mut app, CREDITS_TITLE),
            FontSource::Handle(FontRole::Narrative.handle())
        );
        assert_eq!(
            font_of(&mut app, CREDITS_TEXT),
            FontSource::Handle(FontRole::Ui.handle())
        );
    }

    #[test]
    fn newer_map_data_than_the_packages_is_dated() {
        use timefly_shell::updates::data::MapDataDate;
        let dated = |app: &mut App| {
            let mut texts = app.world_mut().query::<&Text>();
            texts
                .iter(app.world())
                .any(|text| text.0 == "Map data of 28 December 2026")
        };
        assert!(!dated(&mut app()));
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, CreditsPlugin))
            .insert_resource(MapDataDate("28 December 2026".to_owned()));
        app.update();
        assert!(dated(&mut app));
    }

    fn tap(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.release(key);
        input.clear();
        app.update();
    }

    fn overlay_display(app: &mut App) -> Display {
        app.world_mut()
            .query_filtered::<&Node, With<CreditsOverlay>>()
            .single(app.world())
            .unwrap()
            .display
    }

    #[test]
    fn esc_toggles_credits() {
        let mut app = app();
        assert_eq!(overlay_display(&mut app), Display::None);
        tap(&mut app, KeyCode::Escape);
        assert_eq!(overlay_display(&mut app), Display::Flex);
        assert!(app.world().resource::<CreditsOpen>().0);
        tap(&mut app, KeyCode::Escape);
        assert_eq!(overlay_display(&mut app), Display::None);
        tap(&mut app, KeyCode::KeyA);
        assert_eq!(overlay_display(&mut app), Display::None, "only Esc toggles");
    }

    #[test]
    fn credits_cite_every_dataset() {
        for needle in [
            "https://www.openhistoricalmap.org/copyright",
            "Pleiades creators and contributors",
            "https://creativecommons.org/licenses/by/3.0/",
            "Scotese",
            "Wright",
            "10.5281/zenodo.5460860",
            "CC BY 4.0",
            "scotese_and_wright2018",
            "ICE-6G_C",
            "Argus",
            "10.1093/gji/ggu140",
            "Peltier",
            "10.1002/2014JB011176",
            "Spratt",
            "Lisiecki",
            "10.5194/cp-12-1079-2016",
            "10.25921/rd66-5820",
            "NOAA",
            "Beyer",
            "Krapp",
            "10.1038/s41597-020-0552-1",
            "10.6084/m9.figshare.12293345",
            "HYDE 3.3",
            "10.24416/UU01-94FNH0",
            "10.5194/essd-9-927-2017",
            "KK09",
            "Boranbay",
            "10.1016/j.dib.2019.104731",
            "CC BY-NC-ND 4.0",
            "10.1594/PANGAEA.893758",
            "10.1016/j.quascirev.2009.09.028",
            "Natural Earth",
            "Macrostrat",
            "10.1029/2017GC007185",
            "10.4095/223767",
            "Buxton-Dunn",
            "10.5255/UKDA-SN-854172",
            "CC BY-NC-SA 4.0",
            "D-PLACE",
            "Binford",
            "CC BY-NC 4.0",
            "forager_camps.json",
            "CROPGRIDS",
            "10.1038/s41597-024-03247-7",
            "10.5194/essd-17-5543-2025",
            "10.5281/zenodo.17128483",
            "GLW4",
            "naturalearthdata.com",
            "rivers + lake centerlines",
            "Bevy",
            "Atkinson Hyperlegible Next",
            "Atkinson Hyperlegible Mono",
            "Source Serif 4",
            "SIL OPEN FONT LICENSE, VERSION 1.1",
            "PERMISSION & CONDITIONS",
        ] {
            assert!(CREDITS_TEXT.contains(needle), "credits.txt lacks {needle}");
        }
        // Plain ASCII keeps the file simple to edit; the glyph-coverage test in `ui/tests/fonts.rs` is
        // what checks the fonts can draw it.
        assert!(CREDITS_TEXT.is_ascii(), "credits.txt must be plain ASCII");
    }
}
