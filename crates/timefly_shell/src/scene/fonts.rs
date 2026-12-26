//! The UI's embedded fonts (M4 Task 13e).
//!
//! Bevy's built-in default font is a FiraMono subset with the 95 printable ASCII glyphs, so the
//! UI could not draw `°` or `…`. The game embeds four subset fonts instead (SIL Open Font
//! Licence, see `credits.txt` and `fonts/`), with `include_bytes!` and no asset loader: the same
//! bytes on native and on the web, in `Assets<Font>` before the first frame, so nothing flashes
//! in a fallback font while a file downloads and no system font is ever involved.
//!
//! A text picks its font by [`FontRole`], one of four:
//!
//! - [`FontRole::Ui`]: Atkinson Hyperlegible Next Regular, the default for all UI text. It
//!   *replaces Bevy's default font asset* (`Handle::default()`), so a `Text` spawned with no
//!   `TextFont` at all, or with `TextFont::from_font_size`, uses it without its site remembering
//!   anything.
//! - [`FontRole::UiBold`]: the same family, Bold (the compass marks, the bench banner's headline).
//! - [`FontRole::Readout`]: Atkinson Hyperlegible Mono Regular, for the live numeric readouts
//!   (frame rate, window size, polygon count, noise and render-scale lines). Next's digits are
//!   proportional (advance widths 407 to 648 of 1000), so a right-anchored readout would shift
//!   as its digits change; the Mono font's are all 632.
//! - [`FontRole::Narrative`]: Source Serif 4 Regular, for the lines that read as prose at 20 px
//!   or more: the dive and reconstruction captions, the slider's era title, the credits heading.
//!
//! The three non-default roles have fixed `Handle::Uuid` constants, so a site names its font
//! without a resource. [`UiFontsPlugin`] (added by `GameUiPlugins`) puts the bytes in
//! `Assets<Font>`.
//!
//! `tools/fonts/fetch_and_subset.py` makes the files. Every string the UI draws must be in its
//! font's glyph set: the coverage test in this module checks them all against each font's cmap.

use bevy::asset::{AssetId, uuid_handle};
use bevy::prelude::*;

/// Atkinson Hyperlegible Next Regular, subset.
pub const UI_REGULAR_TTF: &[u8] =
    include_bytes!("../../../timefly/fonts/AtkinsonHyperlegibleNext-Regular.subset.ttf");
/// Atkinson Hyperlegible Next Bold, subset.
pub const UI_BOLD_TTF: &[u8] =
    include_bytes!("../../../timefly/fonts/AtkinsonHyperlegibleNext-Bold.subset.ttf");
/// Atkinson Hyperlegible Mono Regular, subset.
pub const READOUT_TTF: &[u8] =
    include_bytes!("../../../timefly/fonts/AtkinsonHyperlegibleMono-Regular.subset.ttf");
/// Source Serif 4 Regular, subset (renamed "Time Fly Serif").
pub const NARRATIVE_TTF: &[u8] =
    include_bytes!("../../../timefly/fonts/SourceSerif4-Regular.subset.ttf");

const UI_BOLD: Handle<Font> = uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a01");
const READOUT: Handle<Font> = uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a02");
const NARRATIVE: Handle<Font> = uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a03");

pub const MAP_FACES: [(Handle<Font>, &[u8]); 6] = [
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a04"),
        include_bytes!("../../../timefly/fonts/Map-unifont.subset.otf"),
    ),
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a05"),
        include_bytes!("../../../timefly/fonts/Map-unifont_upper.subset.otf"),
    ),
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a06"),
        include_bytes!("../../../timefly/fonts/Map-Cuneiform.subset.ttf"),
    ),
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a07"),
        include_bytes!("../../../timefly/fonts/Map-Egyptian.subset.ttf"),
    ),
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a08"),
        include_bytes!("../../../timefly/fonts/Map-Tangut.subset.ttf"),
    ),
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a09"),
        include_bytes!("../../../timefly/fonts/Map-Han.subset.ttf"),
    ),
];

/// For the names of landmarks and other things: the UI face, and the narrative face for the
/// letters it lacks (`ō`, the Hawaiian ʻokina, Vietnamese).
pub fn name_font(size: f32) -> TextFont {
    let faces = NAME_FACES.map(|role| FontSource::Handle(role.handle()));
    TextFont {
        font: FontSource::List(faces.into()),
        ..TextFont::from_font_size(size)
    }
}

/// The faces of [`name_font`], first to last.
pub const NAME_FACES: [FontRole; 2] = [FontRole::Ui, FontRole::Narrative];

/// Use the UI face first and the survey's script coverage for remaining glyphs.
pub fn map_font(size: f32) -> TextFont {
    let fonts = std::iter::once(FontRole::Ui.handle())
        .chain(MAP_FACES.iter().map(|(id, _)| id.clone()))
        .map(FontSource::Handle)
        .collect();
    TextFont {
        font: FontSource::List(fonts),
        ..TextFont::from_font_size(size)
    }
}

/// What a text is for, which decides its font (see the module docs).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum FontRole {
    /// The default for UI text: Atkinson Hyperlegible Next Regular.
    Ui,
    /// Atkinson Hyperlegible Next Bold.
    UiBold,
    /// Live numeric readouts: Atkinson Hyperlegible Mono.
    Readout,
    /// Narrative lines: Source Serif 4.
    Narrative,
}

impl FontRole {
    /// Every role.
    pub const ALL: [FontRole; 4] = [
        FontRole::Ui,
        FontRole::UiBold,
        FontRole::Readout,
        FontRole::Narrative,
    ];

    /// The role's font file.
    pub fn bytes(self) -> &'static [u8] {
        match self {
            FontRole::Ui => UI_REGULAR_TTF,
            FontRole::UiBold => UI_BOLD_TTF,
            FontRole::Readout => READOUT_TTF,
            FontRole::Narrative => NARRATIVE_TTF,
        }
    }

    /// The role's font asset: [`Handle::default`] for [`FontRole::Ui`] (the default font is the
    /// UI font), a fixed handle for the others.
    pub fn handle(self) -> Handle<Font> {
        match self {
            FontRole::Ui => Handle::default(),
            FontRole::UiBold => UI_BOLD,
            FontRole::Readout => READOUT,
            FontRole::Narrative => NARRATIVE,
        }
    }

    /// A [`TextFont`] in this role's font at `font_size` logical pixels.
    pub fn text_font(self, font_size: f32) -> TextFont {
        TextFont::from_font_size(font_size).with_font(self.handle())
    }
}

/// Puts the UI fonts in `Assets<Font>`, replacing Bevy's default font with the UI font. Add it
/// after `DefaultPlugins` (it needs the text plugin's asset storage) and before the first
/// update, so the font collection never sees the old default.
pub struct UiFontsPlugin;

impl Plugin for UiFontsPlugin {
    #[tracing::instrument(name = "UiFontsPlugin::build", level = "debug", skip_all)]
    fn build(&self, app: &mut App) {
        let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
        for (id, bytes) in MAP_FACES {
            fonts
                .insert(id.id(), Font::from_bytes(bytes.to_vec()))
                .expect("fixed geographic font handle");
        }
        for role in FontRole::ALL {
            let id: AssetId<Font> = role.handle().id();
            fonts
                .insert(id, Font::from_bytes(role.bytes().to_vec()))
                .expect("a uuid asset id is never invalid");
        }
    }
}

/// The font source of the one `Text` in `app` that reads `text` (a test helper for the sites'
/// role tests).
pub fn font_of(app: &mut App, text: &str) -> FontSource {
    let world = app.world_mut();
    let mut query = world.query::<(&Text, &TextFont)>();
    let found: Vec<FontSource> = query
        .iter(world)
        .filter(|(t, _)| t.0 == text)
        .map(|(_, f)| f.font.clone())
        .collect();
    assert_eq!(
        found.len(),
        1,
        "text {text:?} spawned {} times",
        found.len()
    );
    found[0].clone()
}
