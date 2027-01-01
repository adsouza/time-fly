//! The place's wider names (`Jiangsu · China`), under the time slider between the labels at its
//! ends (owner, 2026-12-25). The most local one is on the caption line above the slider
//! (`super::caption`), or first here where the screen is too low for that line. Names too wide for
//! the room shrink to as little as half their size, then take two lines (which together are as high
//! as one line at full size), then lose their end to an ellipsis. A tap on names that lost their
//! end shows them in full on the caption line, for [`IN_FULL_S`].
//!
//! Two hidden copies of the names measure them: one on one line at full size, one at half size
//! wrapped in the room there is. They are read once laid out, so new names show a frame late.

use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::text::TextLayoutInfo;

use super::TEXT_COLOR;
use super::caption::{Captions, NAME_SEPARATOR, PlaceLine, PlaceNames};
use super::hud_layout::CAPTION_GAP_PX;
use super::position::FlyPlace;
use crate::clock::LoadClock;
use crate::scene::fonts::map_font;

/// The names' font size (px), as the labels beside them.
const FONT_PX: f32 = 13.0;
/// The smallest that they shrink to.
const LEAST_FONT_PX: f32 = FONT_PX * 0.5;
/// The most lines they take, at the smallest size.
const LINES: usize = 2;
/// How long (s) tapped names show in full.
const IN_FULL_S: f64 = 3.0;
const PADDING_PX: f32 = 4.0;
/// How far past the names' row a tap on them reaches, up to the track and down to the screen's edge.
const TAP_MARGIN_PX: (f32, f32) = (3.0, 14.0);

/// The names as they show.
#[derive(Component)]
pub(super) struct WiderNames;

/// The room for the names.
#[derive(Component)]
pub(super) struct WiderNamesRoom;

/// A hidden copy of the names on one line at full size.
#[derive(Component)]
pub(super) struct OneLine;

/// A hidden copy at the smallest size, wrapped.
#[derive(Component)]
pub(super) struct Wrapped;

/// Takes the taps on names that lost their end.
#[derive(Component)]
pub(super) struct TapTarget;

/// The names tapped, and when they stop showing in full.
#[derive(Resource, Default)]
pub(super) struct InFull(Option<(String, f64)>);

pub(super) fn install(app: &mut App) {
    app.init_resource::<InFull>();
}

/// What `super::slider` puts between the labels at its ends.
pub(super) fn spawn_wider_names(row: &mut ChildSpawnerCommands) {
    let copy = |layout: TextLayout, size: f32| {
        (
            Text::default(),
            layout,
            map_font(size),
            TextColor(Color::NONE),
            Visibility::Hidden,
            Pickable::IGNORE,
        )
    };
    let aside = Node {
        position_type: PositionType::Absolute,
        left: px(PADDING_PX),
        ..default()
    };
    row.spawn((
        WiderNamesRoom,
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            margin: UiRect::horizontal(px(CAPTION_GAP_PX)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|room| {
        room.spawn((OneLine, aside.clone(), copy(TextLayout::no_wrap(), FONT_PX)));
        room.spawn((
            Wrapped,
            Node {
                right: px(PADDING_PX),
                ..aside
            },
            copy(wrapping(), LEAST_FONT_PX),
        ));
        room.spawn((
            WiderNames,
            Node {
                max_width: percent(100),
                padding: UiRect::horizontal(px(PADDING_PX)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(super::HUD_READOUT_COLOR),
            Text::default(),
            TextLayout {
                linebreak: LineBreak::NoWrap,
                ..wrapping()
            },
            map_font(FONT_PX),
            TextColor(TEXT_COLOR),
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
        room.spawn((
            TapTarget,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                top: px(-TAP_MARGIN_PX.0),
                bottom: px(-TAP_MARGIN_PX.1),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .observe(
            |_: On<PointerClick>,
             names: Res<PlaceNames>,
             captions: Res<Captions>,
             clock: Res<LoadClock>,
             mut full: ResMut<InFull>| {
                let wider = wider_names(&names, &captions);
                full.0 = Some((wider, clock.elapsed_s + IN_FULL_S));
            },
        );
    });
}

/// The names that go under the slider: all but the first, or all where the caption line has no
/// room.
fn wider_names(names: &PlaceNames, captions: &Captions) -> String {
    let first = usize::from(!captions.no_room);
    let wider = names.0.get(first..).unwrap_or_default();
    wider.join(NAME_SEPARATOR)
}

fn wrapping() -> TextLayout {
    TextLayout {
        justify: Justify::Center,
        linebreak: LineBreak::WordOrCharacter,
    }
}

/// How the names show, their lines already broken.
#[derive(Clone, Debug, PartialEq)]
struct Fitted {
    text: String,
    font_px: f32,
    /// They lost their end.
    cut: bool,
}

/// Fits `name`, `width` px wide on one line at full size, in `room` px. `glyph_lines` has the line
/// of each of its glyphs (spaces may have none) at the smallest size, wrapped in the room.
fn fitted(name: &str, width: f32, room: f32, glyph_lines: &[usize]) -> Fitted {
    // Up to a pixel over is a rounding.
    let scale = ((room - 1.0) / width.max(1.0)).min(1.0);
    if FONT_PX * scale >= LEAST_FONT_PX {
        return Fitted {
            text: name.to_owned(),
            font_px: FONT_PX * scale,
            cut: false,
        };
    }
    let letters = name.chars().filter(|c| !c.is_whitespace()).count();
    let spaces_count = glyph_lines.len() > letters;
    let mut glyphs = glyph_lines.iter();
    let mut lines = vec![String::new()];
    for c in name.chars() {
        if spaces_count || !c.is_whitespace() {
            // Letters that share a glyph leave fewer glyphs than letters.
            let line = *glyphs.next().unwrap_or(&(lines.len() - 1));
            lines.resize(lines.len().max(line + 1), String::new());
        }
        lines.last_mut().expect("a first line").push(c);
    }
    let cut = lines.len() > LINES;
    lines.truncate(LINES);
    if let Some(last) = lines.last_mut().filter(|_| cut) {
        // The ellipsis takes the room of the last three letters, however narrow those are.
        for _ in 0..3 {
            last.truncate(last.trim_end().len());
            last.pop();
        }
        let end = |c: char| c.is_whitespace() || c.is_ascii_punctuation();
        last.truncate(last.trim_end_matches(end).len());
        last.push('…');
    }
    let lines: Vec<&str> = lines.iter().map(|line| line.trim()).collect();
    Fitted {
        text: lines.join("\n"),
        font_px: LEAST_FONT_PX,
        cut,
    }
}

type Copies<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        &'static ComputedNode,
        &'static TextLayoutInfo,
        Has<Wrapped>,
    ),
    (Or<(With<OneLine>, With<Wrapped>)>, Without<WiderNames>),
>;
type ShownName = (
    &'static mut Text,
    &'static mut TextFont,
    &'static mut Visibility,
);

/// Shows the wider names under the slider, and the most local one on the caption line, or for a
/// while the tapped ones.
#[expect(clippy::too_many_arguments, reason = "a Bevy system's parameters")]
pub(super) fn show_wider_names(
    fly: Res<FlyPlace>,
    names: Res<PlaceNames>,
    clock: Res<LoadClock>,
    mut full: ResMut<InFull>,
    mut captions: ResMut<Captions>,
    rooms: Query<&ComputedNode, With<WiderNamesRoom>>,
    mut copies: Copies,
    mut shown: Query<ShownName, With<WiderNames>>,
    mut target: Query<&mut Pickable, With<TapTarget>>,
    mut line: ResMut<PlaceLine>,
) {
    let (Ok(room), Ok((mut text, mut font, mut visibility))) = (rooms.single(), shown.single_mut())
    else {
        // No slider: every name goes on the line.
        line.set_if_neq(PlaceLine(names.0.join(NAME_SEPARATOR)));
        return;
    };
    let wider = wider_names(&names, &captions);
    let name = Some(&wider).filter(|w| !w.is_empty() && fly.0.is_some() && !captions.busy);
    let ends = |(tapped, end): &(String, f64)| Some(tapped) != name || clock.elapsed_s >= *end;
    if full.0.as_ref().is_some_and(ends) {
        full.0 = None;
    }
    let tapped = full.0.is_some();
    if captions.tapped != tapped {
        captions.tapped = tapped;
    }
    let above = if tapped {
        Some(&wider)
    } else {
        names.0.first()
    };
    line.set_if_neq(PlaceLine(above.cloned().unwrap_or_default()));

    let fits = name.and_then(|name| {
        let mut laid = true;
        let mut width = 0.0;
        let mut glyph_lines = Vec::new();
        for (mut copy, node, info, wrapped) in &mut copies {
            if copy.0 != *name {
                copy.0.clone_from(name);
                laid = false;
            } else if wrapped {
                glyph_lines.extend(info.glyphs.iter().map(|glyph| glyph.line_index as usize));
            } else {
                width = node.size.x * node.inverse_scale_factor;
            }
        }
        let room = room.size.x * room.inverse_scale_factor - 2.0 * PADDING_PX;
        (laid && width > 0.0 && room > 0.0).then(|| fitted(name, width, room, &glyph_lines))
    });
    let cut = fits.as_ref().is_some_and(|f| f.cut);
    visibility.set_if_neq(if fits.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if let Some(fits) = fits {
        text.set_if_neq(Text(fits.text));
        let size = FontSize::Px(fits.font_px);
        if font.font_size != size {
            font.font_size = size;
        }
    }
    for mut target in &mut target {
        target.set_if_neq(if cut {
            Pickable::default()
        } else {
            Pickable::IGNORE
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Owner, 2026-12-25: shrink to half, then two lines, then an ellipsis.
    #[test]
    fn a_long_name_shrinks_then_wraps_then_loses_its_end() {
        let lines = |counts: &[usize]| -> Vec<usize> {
            let lines = counts.iter().enumerate();
            lines
                .flat_map(|(line, count)| std::iter::repeat_n(line, *count))
                .collect()
        };
        let whole = fitted("Suzhou", 40.0, 100.0, &lines(&[6]));
        assert_eq!((whole.font_px, whole.cut), (13.0, false));
        let small = fitted("Santa Cruz de la Sierra", 150.0, 100.0, &lines(&[20]));
        assert!((8.0..9.0).contains(&small.font_px) && !small.cut);
        assert_eq!(small.text, "Santa Cruz de la Sierra");
        let wrapped = fitted("The town of a long name", 210.0, 100.0, &lines(&[14, 4]));
        assert_eq!((wrapped.font_px, wrapped.cut), (6.5, false));
        assert_eq!(wrapped.text, "The town of a long\nname");
        // Three letters make room for the ellipsis.
        let cut = fitted("abcde fghij klmno", 500.0, 100.0, &lines(&[5, 5, 5]));
        assert_eq!((cut.text.as_str(), cut.cut), ("abcde\nfg…", true));
        // A layout with a glyph for each space too.
        let spaced = fitted("abcde fghij klmno", 500.0, 100.0, &lines(&[6, 6, 5]));
        assert_eq!(spaced.text, "abcde\nfg…");
        // No comma before the ellipsis.
        let comma = fitted("abcde fg, hij klm", 500.0, 100.0, &lines(&[5, 6, 3]));
        assert_eq!(comma.text, "abcde\nfg…");
    }
}
