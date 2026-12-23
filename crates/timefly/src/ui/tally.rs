//! The tally of what the fly has seen: `T` opens and closes a screen over the game with how much
//! of each group has been found and, under it, what has been, with how many times. The list runs
//! down one column and on into the next, and scrolls sideways once it is wider than the window.
//! What has not been found stays a number, so its name is still to be discovered.
//!
//! [`crate::discoveries`] counts and keeps the sightings; [`page`] says what the screen shows.

use bevy::ecs::system::SystemParam;
use bevy::input::keyboard::Key;
use bevy::input::mouse::MouseScrollPixelsPerLine;
use bevy::picking::events::PointerScroll;
use bevy::prelude::*;
use bevy::ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb};
use timefly_core::discoveries::journal::{Count, Found};
use timefly_core::discoveries::{Chapter, Tally};

use super::copyable::EscapeTaken;
use super::credits::{CREDITS_KEY, CreditsOpen, toggle_credits};
use super::{BlocksCamera, GUTTER_PX, TEXT_COLOR};
use crate::discoveries::Discoveries;
use crate::scene::fonts::{FontRole, name_font};

/// The screen's heading.
pub const TALLY_TITLE: &str = "Seen so far  (T to close)";
/// The key that opens and closes the tally, as typed.
pub const TALLY_KEY: &str = "t";
/// Beside a landmark the fly has been inside.
pub const ENTERED_TEXT: &str = "entered";

const OVERLAY_COLOR: Color = Color::srgba(0.02, 0.025, 0.04, 0.94);
/// Totals, counts and groups with nothing found.
const DIM_COLOR: Color = Color::srgb(0.62, 0.65, 0.72);
/// The mark on a landmark the fly has been inside.
const ENTERED_COLOR: Color = Color::srgb(0.93, 0.78, 0.45);
/// The width of a column, the gap to the next (four fill a window 1280 px wide), and the width of
/// the counts before the names.
const COLUMN_PX: f32 = 286.0;
const COLUMN_GAP_PX: f32 = 24.0;
const COUNT_PX: f32 = 28.0;
/// How thick the scroll bar is, and how short its thumb may get.
const BAR_PX: f32 = 6.0;
const THUMB_PX: f32 = 40.0;

/// Whether the tally is open.
#[derive(Resource, Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct TallyOpen(pub bool);

/// The screen's root node.
#[derive(Component)]
struct TallyScreen;

/// The node the page is built in.
#[derive(Component)]
struct TallyPage;

pub struct TallyPlugin;

impl Plugin for TallyPlugin {
    #[tracing::instrument(name = "TallyPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        app.init_resource::<TallyOpen>()
            .add_systems(Startup, spawn_screen)
            .add_systems(
                Update,
                // Before the credits: an `Esc` that closes the tally does not open them.
                (toggle_tally.before(toggle_credits), show_tally).chain(),
            );
    }
}

/// One line of the page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// A main group, and how much of it has been found.
    Chapter(&'static str, String),
    /// A group within one.
    Section(&'static str, String),
    /// One kind that has been found, of the group above.
    Find(Entry),
}

/// One kind that has been found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: &'static str,
    pub times: u32,
    /// For a landmark seen in more than one year of the game: in how many.
    pub years: Option<String>,
    pub entered: bool,
}

/// The page for `tally`, from the top.
pub fn page(tally: &Tally) -> Vec<Line> {
    let mut lines = Vec::new();
    for chapter in Chapter::ALL {
        let sections = chapter.sections();
        let mut whole = Found::default();
        for &section in &sections {
            whole += tally.found_in(section);
        }
        lines.push(Line::Chapter(chapter.name(), found_label(whole)));
        for &section in &sections {
            // A chapter in one part needs no second heading.
            if sections.len() > 1 {
                let found = found_label(tally.found_in(section));
                lines.push(Line::Section(section.name(), found));
            }
            let places = chapter == Chapter::Landmarks;
            let seen = tally.seen_in(section).into_iter();
            lines.extend(seen.map(|(name, count)| {
                Line::Find(Entry {
                    name,
                    times: count.times,
                    years: years_label(count).filter(|_| places),
                    entered: count.entered,
                })
            }));
        }
    }
    lines
}

/// The lines in the blocks a column does not break: a heading keeps what follows it.
fn blocks(lines: &[Line]) -> Vec<&[Line]> {
    lines
        .chunk_by(|line, next| match line {
            Line::Chapter(..) => true,
            Line::Section(..) => matches!(next, Line::Find(_)),
            Line::Find(_) => false,
        })
        .collect()
}

/// "23 of 90", and how many of them the fly went into.
fn found_label(found: Found) -> String {
    let mut label = format!("{} of {}", found.found, found.of);
    if found.entered > 0 {
        label += &format!(", {} {ENTERED_TEXT}", found.entered);
    }
    label
}

/// Beside a landmark visited in more than one year of the game.
fn years_label(count: Count) -> Option<String> {
    (count.dates > 1).then(|| format!("  in\u{a0}{}\u{a0}eras", count.dates))
}

fn spawn_screen(mut commands: Commands) {
    commands
        .spawn((
            Name::new("Tally"),
            TallyScreen,
            BlocksCamera,
            GlobalZIndex(100),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(0),
                bottom: px(0),
                padding: UiRect::all(px(GUTTER_PX * 2.0)),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                ..default()
            },
            BackgroundColor(OVERLAY_COLOR),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new(TALLY_TITLE),
                FontRole::Narrative.text_font(22.0),
                TextColor(TEXT_COLOR),
            ));
            let page = root
                .spawn((
                    TallyPage,
                    ScrollPosition::default(),
                    Node {
                        width: percent(100),
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        min_height: px(0),
                        overflow: Overflow::scroll_x(),
                        flex_direction: FlexDirection::Column,
                        flex_wrap: FlexWrap::Wrap,
                        align_content: AlignContent::FlexStart,
                        column_gap: px(COLUMN_GAP_PX),
                        ..default()
                    },
                ))
                .observe(scroll_sideways)
                .id();
            root.spawn((
                Scrollbar::new(page, ControlOrientation::Horizontal, THUMB_PX),
                Node {
                    width: percent(100),
                    height: px(BAR_PX),
                    flex_shrink: 0.0,
                    ..default()
                },
            ))
            .with_child((
                ScrollbarThumb {
                    border_radius: BorderRadius::all(px(BAR_PX / 2.0)),
                    ..default()
                },
                BackgroundColor(DIM_COLOR.with_alpha(0.5)),
            ));
        });
}

/// The page is only wider than the window, never taller, so a wheel's turn moves it sideways as
/// a sideways swipe does.
fn scroll_sideways(
    mut scroll: On<PointerScroll>,
    mut pages: Query<(&ComputedNode, &mut ScrollPosition), With<TallyPage>>,
    line_px: Res<MouseScrollPixelsPerLine>,
) {
    if let Ok((node, mut position)) = pages.get_mut(scroll.event_target()) {
        scroll.propagate(false);
        let delta = scroll.to_pixels(&line_px);
        let hidden_px = (node.content_size().x - node.size().x) * node.inverse_scale_factor;
        position.x = (position.x - delta.x - delta.y).clamp(0.0, hidden_px.max(0.0));
    }
}

/// The keys the tally listens to.
#[derive(SystemParam)]
struct TallyKeys<'w> {
    typed: Option<Res<'w, ButtonInput<Key>>>,
    keys: Option<ResMut<'w, ButtonInput<KeyCode>>>,
    /// An `Esc` that dropped the focus from a copyable message, or called off a flight, is spent.
    taken: Option<Res<'w, EscapeTaken>>,
}

impl TallyKeys<'_> {
    /// `T` alone: with a modifier it is the browser's or the system's.
    fn toggled(&self) -> bool {
        const MODIFIERS: [KeyCode; 6] = [
            KeyCode::ControlLeft,
            KeyCode::ControlRight,
            KeyCode::AltLeft,
            KeyCode::AltRight,
            KeyCode::SuperLeft,
            KeyCode::SuperRight,
        ];
        let modified = self.keys.as_ref().is_some_and(|k| k.any_pressed(MODIFIERS));
        !modified
            && self.typed.as_ref().is_some_and(|typed| {
                typed.get_just_pressed().any(
                    |key| matches!(key, Key::Character(c) if c.eq_ignore_ascii_case(TALLY_KEY)),
                )
            })
    }

    /// Whether `Esc` was pressed for the tally, which spends it.
    fn escaped(&mut self) -> bool {
        let taken = self.taken.as_ref().is_some_and(|t| t.0);
        !taken
            && self
                .keys
                .as_mut()
                .is_some_and(|k| k.clear_just_pressed(CREDITS_KEY))
    }
}

fn toggle_tally(
    mut keys: TallyKeys,
    credits: Option<Res<CreditsOpen>>,
    mut open: ResMut<TallyOpen>,
) {
    let next = if open.0 {
        !(keys.toggled() || keys.escaped())
    } else {
        keys.toggled() && !credits.is_some_and(|c| c.0)
    };
    if open.0 != next {
        open.0 = next;
        info!(open = open.0, "tally");
    }
}

/// Shows or hides the screen, and writes its page when it opens and when something new is seen.
fn show_tally(
    open: Res<TallyOpen>,
    discoveries: Option<Res<Discoveries>>,
    mut screens: Query<&mut Node, With<TallyScreen>>,
    pages: Query<Entity, With<TallyPage>>,
    mut commands: Commands,
) {
    if open.is_changed() {
        let display = if open.0 { Display::Flex } else { Display::None };
        for mut node in &mut screens {
            node.set_if_neq(Node {
                display,
                ..node.clone()
            });
        }
    }
    let news = discoveries.as_ref().is_some_and(|d| d.is_changed());
    if !open.0 || !(open.is_changed() || news) {
        return;
    }
    let lines = match discoveries {
        Some(discoveries) => page(&discoveries.tally),
        None => page(&Tally::default()),
    };
    for entity in &pages {
        commands
            .entity(entity)
            .despawn_children()
            .with_children(|parent| {
                for block in blocks(&lines) {
                    parent
                        .spawn(Node {
                            width: px(COLUMN_PX),
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Column,
                            ..default()
                        })
                        .with_children(|parent| {
                            for line in block {
                                spawn_line(parent, line);
                            }
                        });
                }
            });
    }
}

fn spawn_line(parent: &mut ChildSpawnerCommands, line: &Line) {
    match line {
        Line::Chapter(name, found) => {
            spawn_heading(
                parent,
                FontRole::Narrative.text_font(20.0),
                18.0,
                name,
                found,
            );
        }
        Line::Section(name, found) => {
            spawn_heading(parent, FontRole::UiBold.text_font(15.0), 8.0, name, found);
        }
        Line::Find(entry) => spawn_find(parent, entry),
    }
}

/// A heading with its total after it.
fn spawn_heading(
    parent: &mut ChildSpawnerCommands,
    font: TextFont,
    above_px: f32,
    name: &str,
    found: &str,
) {
    parent
        .spawn(Node {
            align_items: AlignItems::Baseline,
            column_gap: px(10),
            margin: UiRect::top(px(above_px)),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|row| {
            row.spawn((Text::new(name), font, TextColor(TEXT_COLOR)));
            row.spawn((
                Text::new(found),
                FontRole::Ui.text_font(14.0),
                TextColor(DIM_COLOR),
                // The name wraps before its total does.
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        });
}

/// One find: how many times, then its name.
fn spawn_find(parent: &mut ChildSpawnerCommands, entry: &Entry) {
    parent
        .spawn(Node {
            column_gap: px(8),
            padding: UiRect::vertical(px(1)),
            ..default()
        })
        .with_children(|cell| {
            cell.spawn((
                Text::new(entry.times.to_string()),
                FontRole::Ui.text_font(14.0),
                TextColor(DIM_COLOR),
                TextLayout::justify(Justify::Right),
                Node {
                    width: px(COUNT_PX),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            cell.spawn((
                Text::new(entry.name),
                name_font(14.0),
                TextColor(TEXT_COLOR),
                Node {
                    flex_shrink: 1.0,
                    ..default()
                },
            ))
            .with_children(|text| {
                let entered = entry.entered.then(|| format!("  {ENTERED_TEXT}"));
                let notes = [(&entry.years, DIM_COLOR), (&entered, ENTERED_COLOR)];
                for (note, color) in notes {
                    if let Some(note) = note {
                        text.spawn((
                            TextSpan::new(note),
                            FontRole::Ui.text_font(14.0),
                            TextColor(color),
                        ));
                    }
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::credits::CreditsPlugin;
    use timefly_core::deep_time::YearsBp;
    use timefly_core::discoveries::Sighting;

    fn sighting(find: &str) -> Sighting {
        Sighting {
            find: find.into(),
            at: "2026-12-23T01:30:00.000Z".into(),
            lat: 0.0,
            lon: 0.0,
            altitude_m: 100.0,
            age: YearsBp(0.0),
            entered: None,
            times: 1,
        }
    }

    fn tally() -> Tally {
        let mut tally = Tally::default();
        for find in ["animal/lion", "animal/lion", "nature/geyser"] {
            tally.count(&sighting(find));
        }
        tally.count(&Sighting {
            entered: Some("2026-12-23T01:30:00.000Z".into()),
            ..sighting("landmark/taj-mahal")
        });
        tally.count(&Sighting {
            age: YearsBp(169.0),
            ..sighting("landmark/taj-mahal")
        });
        tally
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<Key>>()
            .insert_resource(Discoveries { tally: tally() })
            .add_plugins((CreditsPlugin, TallyPlugin));
        app.update();
        app
    }

    fn typed(app: &mut App, letter: &str) {
        let key = Key::Character(letter.into());
        app.world_mut()
            .resource_mut::<ButtonInput<Key>>()
            .press(key.clone());
        app.update();
        let mut input = app.world_mut().resource_mut::<ButtonInput<Key>>();
        input.release(key);
        input.clear();
        app.update();
    }

    fn escape(app: &mut App) {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.press(KeyCode::Escape);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        app.update();
    }

    fn open(app: &App) -> [bool; 2] {
        let world = app.world();
        [
            world.resource::<TallyOpen>().0,
            world.resource::<CreditsOpen>().0,
        ]
    }

    fn texts(app: &mut App) -> Vec<String> {
        let mut texts = app.world_mut().query::<&Text>();
        texts.iter(app.world()).map(|t| t.0.clone()).collect()
    }

    #[test]
    fn the_page_names_what_was_found_and_only_counts_the_rest() {
        let page = page(&tally());
        let total = |name: &str| {
            page.iter().find_map(|line| match line {
                Line::Chapter(n, found) | Line::Section(n, found) if *n == name => {
                    Some(found.clone())
                }
                _ => None,
            })
        };
        assert!(total("Living today").unwrap().starts_with("1 of "));
        assert!(total("Extinct").unwrap().starts_with("0 of "));
        assert!(total("Landmarks").unwrap().ends_with(", 1 entered"));
        let finds: Vec<(&str, u32, Option<&str>, bool)> = page
            .iter()
            .filter_map(|line| match line {
                Line::Find(entry) => Some(entry),
                _ => None,
            })
            .map(|e| (e.name, e.times, e.years.as_deref(), e.entered))
            .collect();
        assert_eq!(
            finds,
            [
                ("Lion", 2, None, false),
                ("Erupting geyser", 1, None, false),
                ("Taj Mahal", 2, Some("  in\u{a0}2\u{a0}eras"), true)
            ]
        );
    }

    #[test]
    fn a_column_never_ends_with_a_heading_cut_from_its_first_find() {
        let page = page(&tally());
        let blocks = blocks(&page);
        assert_eq!(blocks.concat(), page);
        assert!(matches!(
            blocks[0],
            [Line::Chapter("Animals", _), Line::Section(..), Line::Find(lion)] if lion.name == "Lion"
        ));
        // One with nothing found stands alone.
        assert!(matches!(blocks[1], [Line::Section("Extinct", _)]));
    }

    #[test]
    fn t_opens_and_closes_it_and_a_new_sighting_joins_the_open_page() {
        let mut app = app();
        assert!(!texts(&mut app).contains(&"Lion".to_string()));
        typed(&mut app, "t");
        assert_eq!(open(&app), [true, false]);
        assert!(texts(&mut app).contains(&"Lion".to_string()));
        assert!(!texts(&mut app).contains(&"Moose".to_string()));
        app.world_mut()
            .resource_mut::<Discoveries>()
            .tally
            .count(&sighting("animal/moose"));
        app.update();
        app.update();
        assert!(texts(&mut app).contains(&"Moose".to_string()));
        typed(&mut app, "T");
        assert_eq!(open(&app), [false, false]);
    }

    #[test]
    fn esc_closes_it_without_opening_the_credits_and_they_never_cover_each_other() {
        let mut app = app();
        typed(&mut app, "t");
        escape(&mut app);
        assert_eq!(open(&app), [false, false]);
        escape(&mut app);
        typed(&mut app, "t");
        assert_eq!(open(&app), [false, true], "not over the credits");
    }

    #[test]
    fn t_with_a_modifier_is_the_browsers() {
        let mut app = app();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ControlLeft);
        typed(&mut app, "t");
        assert_eq!(open(&app), [false, false]);
    }
}
