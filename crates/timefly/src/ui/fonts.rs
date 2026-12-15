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
    include_bytes!("../../fonts/AtkinsonHyperlegibleNext-Regular.subset.ttf");
/// Atkinson Hyperlegible Next Bold, subset.
pub const UI_BOLD_TTF: &[u8] =
    include_bytes!("../../fonts/AtkinsonHyperlegibleNext-Bold.subset.ttf");
/// Atkinson Hyperlegible Mono Regular, subset.
pub const READOUT_TTF: &[u8] =
    include_bytes!("../../fonts/AtkinsonHyperlegibleMono-Regular.subset.ttf");
/// Source Serif 4 Regular, subset (renamed "Time Fly Serif").
pub const NARRATIVE_TTF: &[u8] = include_bytes!("../../fonts/SourceSerif4-Regular.subset.ttf");

const UI_BOLD: Handle<Font> = uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a01");
const READOUT: Handle<Font> = uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a02");
const NARRATIVE: Handle<Font> = uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a03");

const MAP_FACES: [(Handle<Font>, &[u8]); 6] = [
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a04"),
        include_bytes!("../../fonts/Map-unifont.subset.otf"),
    ),
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a05"),
        include_bytes!("../../fonts/Map-unifont_upper.subset.otf"),
    ),
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a06"),
        include_bytes!("../../fonts/Map-Cuneiform.subset.ttf"),
    ),
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a07"),
        include_bytes!("../../fonts/Map-Egyptian.subset.ttf"),
    ),
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a08"),
        include_bytes!("../../fonts/Map-Tangut.subset.ttf"),
    ),
    (
        uuid_handle!("7b0d6c1e-52a4-4d51-9a53-1f3c8d0e6a09"),
        include_bytes!("../../fonts/Map-Han.subset.ttf"),
    ),
];

/// Use the UI face first and the survey's script coverage for remaining glyphs.
pub(crate) fn map_font(size: f32) -> TextFont {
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
#[cfg(test)]
pub(crate) fn font_of(app: &mut App, text: &str) -> FontSource {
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

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::asset::AssetPlugin;
    use bevy::text::{FontCx, TextPlugin};
    use timefly_core::deep_time::{YearsBp, slider_to_years};
    use timefly_core::flight::position::write_heading_label;
    use ttf_parser::Face;

    use super::*;
    use crate::bench::region::banner::{BannerKey, banner_lines_for};
    use crate::bench::region::{BENCH_REGIONS, PathKind, Segment};
    use crate::diagnostics::notice::{NoticeButton, notice_text, saved_phrase};
    use crate::globe::GlobeRenderStatus;
    use crate::region::navigate::{
        CAPTION_TEXT, FALLBACK_NOTICE_TEXT, RESUME_CAPTION_TEXT, hop_text, reconstruct_text,
    };
    use crate::ui::altitude::{Altitude, altitude_label};
    use crate::ui::bug_shot::{NOTHING_TO_SHOOT_TEXT, shot_not_saved_text, shot_saved_text};
    use crate::ui::copyable::{COPIED_LABEL, COPY_LABEL};
    use crate::ui::credits::{CREDITS_TEXT, CREDITS_TITLE};
    use crate::ui::fps::{
        fps_label, noise_label, polygons_label, render_scale_label, window_size_label,
    };
    use crate::ui::position::{Place, ShotWorld, THEN_LABEL, write_readout};
    use crate::ui::slider::{OLDEST_CAPTION, PRESENT_CAPTION, slider_labels};
    use crate::ui::status::{
        BUILDING_PLATES_TEXT, LOADING_TEXT, loading_progress_text, status_message,
    };
    use crate::ui::throttle::{ThrottleKind, throttle_line};

    /// A string the UI draws: the font role it draws in, where it comes from, the text.
    type Drawn = (FontRole, &'static str, String);

    /// The slider's age labels over its whole range, and the ages where a unit changes.
    fn ages() -> Vec<YearsBp> {
        let mut ages: Vec<YearsBp> = (0..=2000)
            .map(|i| slider_to_years(f64::from(i) / 2000.0))
            .collect();
        ages.extend(
            [
                0.0,
                0.4,
                0.5,
                1.0,
                1.4,
                1.5,
                35.0,
                97.0,
                250.0,
                999.0,
                9_999.4,
                9_999.5,
                10_000.0,
                999_499.0,
                999_500.0,
                9_949_999.0,
                9_950_000.0,
                42_498_500.0,
                539_999_999.0,
                540.0e6,
            ]
            .map(YearsBp),
        );
        ages
    }

    /// Every string the UI draws, with the role it draws in: the static strings, and each
    /// formatter's output over its range. (The source-scan test below keeps the list of files
    /// that spawn text complete.)
    fn drawn() -> Vec<Drawn> {
        use FontRole::{Narrative, Readout, Ui, UiBold};
        let mut all: Vec<Drawn> = Vec::new();
        let mut add = |role: FontRole, source: &'static str, text: String| {
            all.push((role, source, text));
        };

        // status.rs: the loading overlay.
        add(Ui, "status", LOADING_TEXT.to_string());
        add(Ui, "status", BUILDING_PLATES_TEXT.to_string());
        for status in [
            GlobeRenderStatus::LoadingData,
            GlobeRenderStatus::SettingUpScene,
            GlobeRenderStatus::WaitingForGraphics,
            GlobeRenderStatus::PreparingGpu,
            GlobeRenderStatus::Interactive { first_frame: 3 },
            GlobeRenderStatus::Failed("No suitable graphics adapter (Vulkan: none).".to_string()),
            GlobeRenderStatus::Failed("data/globe/manifest.json not found".to_string()),
        ] {
            if let Some(message) = status_message(&status) {
                add(Ui, "status", message);
            }
        }
        for (loaded, total) in [(0, 0), (1, 88), (87, 88), (1234, 5678)] {
            add(Ui, "status", loading_progress_text(loaded, total));
        }

        // copyable.rs: the Copy button under the failure message and the crash notice.
        add(Ui, "copy button", COPY_LABEL.to_string());
        add(Ui, "copy button", COPIED_LABEL.to_string());

        // credits.rs
        add(Ui, "credits body", CREDITS_TEXT.to_string());
        add(Narrative, "credits heading", CREDITS_TITLE.to_string());

        // slider.rs: the era title over the whole slider, and the end captions.
        for age in ages() {
            let (title, year) = slider_labels(age);
            add(Narrative, "slider era title", title);
            add(Ui, "slider calendar year", year);
        }
        add(Ui, "slider caption", OLDEST_CAPTION.to_string());
        add(Ui, "slider caption", PRESENT_CAPTION.to_string());

        // altitude.rs
        for step in 0..=450_u16 {
            let metres = f32::from(step) * 137.3;
            add(Ui, "altitude", altitude_label(Altitude::Metres(metres)));
            add(
                Ui,
                "altitude",
                altitude_label(Altitude::Kilometres(f64::from(metres) / 2.0)),
            );
        }

        // position.rs: the readout in the geographic and a past frame, the heading label, the
        // rose's marks.
        for i in 0..=2000_i32 {
            let lat_deg = -90.0 + 180.0 * f64::from(i) / 2000.0;
            let lon_deg = -180.0 + 360.0 * f64::from((i * 7) % 2001) / 2000.0;
            for era_years in [0.0, 250.0e6] {
                let place = Place {
                    world: ShotWorld::Globe,
                    lat_deg,
                    lon_deg,
                    altitude_m: 0.0,
                    heading_deg: 0.0,
                    look_pitch_deg: 0.0,
                    era_years,
                };
                let mut line = String::new();
                write_readout(&mut line, &place);
                add(Ui, "position readout", line);
            }
        }
        add(Ui, "position readout", THEN_LABEL.to_string());
        for tenth in 0..3600 {
            let mut label = String::new();
            write_heading_label(&mut label, f64::from(tenth) / 10.0);
            add(Ui, "heading label", label);
        }
        for letter in ["N", "E", "S", "W"] {
            add(UiBold, "compass mark", letter.to_string());
        }

        // throttle.rs: both lines over a sweep of measured speeds, m/s and km/s, either sign.
        for step in 0..=2000_u32 {
            let mps = f64::from(step).powf(2.4) * 7.0;
            for kind in [ThrottleKind::Cruise, ThrottleKind::Climb] {
                add(Ui, "throttle speed", throttle_line(kind.name(), mps));
                add(Ui, "throttle speed", throttle_line(kind.name(), -mps));
            }
        }
        for kind in [ThrottleKind::Cruise, ThrottleKind::Climb] {
            add(Ui, "throttle stopped", throttle_line(kind.name(), 0.0));
        }

        // fps.rs: the live readouts.
        for step in 0..=3000_u16 {
            add(Readout, "fps", fps_label(f32::from(step) * 0.37));
        }
        for (w, h) in [
            (640, 480),
            (1280, 720),
            (2560, 1440),
            (3840, 2160),
            (7680, 4320),
        ] {
            add(Readout, "window size", window_size_label(UVec2::new(w, h)));
        }
        for count in [
            0_u64,
            1,
            999,
            1_000,
            12_345,
            1_234_567,
            123_456_789,
            u64::MAX,
        ] {
            add(Readout, "polygons", polygons_label(count));
        }
        for pinned in [false, true] {
            add(Readout, "noise", noise_label(pinned).to_string());
            for thousandth in 0..=1000_u16 {
                if let Some(label) = render_scale_label(f32::from(thousandth) / 1000.0, pinned) {
                    add(Readout, "render scale", label);
                }
            }
        }

        // The crash notice and the bug-shot toasts.
        add(
            Ui,
            "crash notice",
            notice_text(&saved_phrase("~/Library/Logs/Time Fly/crash.log", false)),
        );
        let mut buttons = vec![NoticeButton::Report, NoticeButton::Dismiss];
        #[cfg(not(target_arch = "wasm32"))]
        buttons.push(NoticeButton::ShowLog);
        for button in buttons {
            add(Ui, "crash notice button", button.label().to_string());
        }
        add(Ui, "toast", NOTHING_TO_SHOOT_TEXT.to_string());
        for downloaded in [false, true] {
            add(
                Ui,
                "toast",
                shot_saved_text(
                    std::path::Path::new("bugshot-22.87N-71.42E.png"),
                    downloaded,
                ),
            );
        }
        add(
            Ui,
            "toast",
            shot_not_saved_text("permission denied (os error 13)"),
        );
        // The sound level (`ui::sound_level`).
        for volume in 0..=crate::audio::mix::VOLUME_STEPS {
            for muted in [false, true] {
                let settings = crate::audio::SoundSettings {
                    volume,
                    muted,
                    ambient: true,
                };
                add(Ui, "sound level", settings.label());
            }
        }
        for ambient in [false, true] {
            let settings = crate::audio::SoundSettings {
                ambient,
                ..Default::default()
            };
            add(Ui, "sound level", settings.ambient_label().to_string());
        }

        // region/navigate: the dive and reconstruction captions and the fallback notice.
        add(Narrative, "caption", CAPTION_TEXT.to_string());

        // ui/caption: every chronology caption, in each wording, at a few distances in time.
        {
            use timefly_core::culture::{Chronology, Regions, Wording, caption_line};
            let (chron, regions) = (Chronology::shipped(), Regions::shipped());
            for e in chron.entries() {
                for wording in [Wording::Entry, Wording::Arrival, Wording::Ago] {
                    for back in [0.0, 1.0, 350.0, 21_025.0] {
                        let age = YearsBp((e.game_age.0 - back).max(0.0));
                        add(
                            Narrative,
                            "chronology caption",
                            caption_line(chron, regions, e, wording, age),
                        );
                    }
                }
            }
        }
        // ui/caption: every geologic epoch's caption.
        for i in 0..timefly_core::culture::EPOCHS.len() {
            add(
                Narrative,
                "epoch caption",
                timefly_core::culture::epoch_caption(i),
            );
        }
        add(Ui, "fallback notice", FALLBACK_NOTICE_TEXT.to_string());
        for age in ages() {
            add(Narrative, "reconstruction line", reconstruct_text(age));
        }
        add(Narrative, "hop line", hop_text());
        add(Narrative, "resume caption", RESUME_CAPTION_TEXT.to_string());

        // key_strip: every chip's and hint's word, in every variant.
        {
            use crate::ui::key_strip::hints::sprint_hint;
            use crate::ui::key_strip::{Chip, InputKind, KeySet, World, hints};
            let mut strip = 0;
            let key_sets = [
                KeySet::Classic,
                KeySet::Minecraft {
                    mouse_grabbed: false,
                },
                KeySet::Minecraft {
                    mouse_grabbed: true,
                },
            ];
            // The web's sprint off a Mac (`E` alone), which no native variant shows.
            for hint in [sprint_hint(true)] {
                add(Ui, "key strip word", hint.word.to_string());
                for chip in hint.chips {
                    if let Chip::Word(word) = chip {
                        add(Ui, "key strip chip", word.to_string());
                    }
                }
            }
            for (kind, world, mac, keys) in [InputKind::Keyboard, InputKind::Touch]
                .into_iter()
                .flat_map(|k| [World::Globe, World::Region].map(|w| (k, w)))
                .flat_map(|(k, w)| [false, true].map(|m| (k, w, m)))
                .flat_map(|(k, w, m)| key_sets.map(|keys| (k, w, m, keys)))
            {
                for hint in hints(kind, world, mac, keys) {
                    add(Ui, "key strip word", hint.word.to_string());
                    for chip in hint.chips {
                        if let Chip::Word(word) | Chip::WordArrows(word, _) = chip {
                            add(Ui, "key strip chip", word.to_string());
                        }
                    }
                    strip += 1;
                }
            }
            assert!(strip >= 50, "the key strip's hints shrank: {strip}");
            // The time-key hint's brackets and words.
            for hint in crate::ui::key_strip::time_hint::TIME_HINTS {
                add(Ui, "time hint word", hint.word.to_string());
                for chip in hint.chips {
                    if let Chip::Word(word) = chip {
                        add(Ui, "time hint chip", word.to_string());
                    }
                }
            }
        }

        // The bench banner: its headline in bold, the segment line in the UI font.
        let segments = [
            Segment::LowPass,
            Segment::Climb,
            Segment::CoastRun,
            Segment::ApronSweep,
            Segment::HighPass,
        ];
        for path in [PathKind::High, PathKind::Low] {
            let mut keys = vec![
                BannerKey::Summary,
                BannerKey::Finished(true),
                BannerKey::Finished(false),
            ];
            keys.push(BannerKey::Cycle(0, 3));
            keys.push(BannerKey::Cycle(2, 3));
            for region in 0..BENCH_REGIONS.len() {
                keys.push(BannerKey::Next(region));
                keys.push(BannerKey::Pan(region));
                keys.push(BannerKey::In(region, None));
                keys.extend(segments.map(|s| BannerKey::In(region, Some(s))));
            }
            for key in keys {
                let (main, detail) = banner_lines_for(key, &BENCH_REGIONS, path);
                add(UiBold, "bench banner", main);
                if let Some(detail) = detail {
                    add(Ui, "bench banner detail", detail);
                }
            }
        }
        all
    }

    fn face(role: FontRole) -> Face<'static> {
        Face::parse(role.bytes(), 0).expect("an embedded font parses")
    }

    #[test]
    fn every_string_the_ui_draws_is_in_its_fonts_glyph_set() {
        let faces: Vec<(FontRole, Face)> = FontRole::ALL.map(|r| (r, face(r))).into();
        let mut missing: BTreeSet<(String, char)> = BTreeSet::new();
        let mut checked = 0_usize;
        for (role, source, text) in drawn() {
            let face = &faces.iter().find(|(r, _)| *r == role).unwrap().1;
            for ch in text.chars().filter(|c| !c.is_control()) {
                if face.glyph_index(ch).is_none() {
                    missing.insert((format!("{role:?} / {source}"), ch));
                }
            }
            checked += 1;
        }
        assert!(
            checked > 10_000,
            "the enumeration shrank: {checked} strings"
        );
        let report: Vec<String> = missing
            .iter()
            .map(|(who, ch)| format!("{who}: {ch:?} (U+{:04X})", u32::from(*ch)))
            .collect();
        assert!(
            report.is_empty(),
            "glyphs the fonts lack:\n{}",
            report.join("\n")
        );
    }

    #[test]
    fn every_font_draws_the_characters_the_design_asks_for() {
        for role in FontRole::ALL {
            let face = face(role);
            for ch in "°…–×·—‘’“”−éèüöçñ ÅÆØßœ".chars() {
                assert!(
                    ch == ' ' || face.glyph_index(ch).is_some(),
                    "{role:?} lacks {ch:?}"
                );
            }
        }
    }

    /// The readout font's digits share one advance width; the UI font's do not, which is why
    /// the live readouts use the Mono font.
    #[test]
    fn the_readout_font_has_tabular_digits_and_the_ui_font_does_not() {
        let widths = |role: FontRole| -> BTreeSet<u16> {
            let face = face(role);
            "0123456789"
                .chars()
                .map(|c| {
                    face.glyph_hor_advance(face.glyph_index(c).unwrap())
                        .unwrap()
                })
                .collect()
        };
        assert_eq!(widths(FontRole::Readout).len(), 1);
        assert!(widths(FontRole::Ui).len() > 5, "{:?}", widths(FontRole::Ui));
    }

    #[test]
    fn map_fallbacks_cover_local_and_historical_scripts() {
        // The font bake checks the complete multilingual ledger. Exercise the shipped faces too.
        let faces: Vec<_> = MAP_FACES
            .iter()
            .map(|(_, bytes)| Face::parse(bytes, 0).unwrap())
            .collect();
        for ch in "Ленинград東京بغداد𒆠𓊖𗂧𨷶".chars() {
            assert!(faces.iter().any(|f| f.glyph_index(ch).is_some()), "{ch}");
        }
    }

    /// The files that spawn `Text`: a new one must add its strings to [`drawn`].
    #[test]
    fn the_files_that_spawn_text_are_all_in_the_coverage_list() {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let source = std::fs::read_to_string(&path).unwrap();
                    // Not `FieldText::default()`: the pattern must start a path. A copyable
                    // message is editable text.
                    let spawns = [
                        "Text::new(",
                        "Text::default()",
                        "TextSpan(",
                        "copyable_text(",
                    ]
                    .iter()
                    .any(|pattern| {
                        source.match_indices(pattern).any(|(at, _)| {
                            !source[..at]
                                .chars()
                                .next_back()
                                .is_some_and(|c| c.is_alphanumeric() || c == '_')
                        })
                    });
                    if spawns {
                        out.push(path.to_string_lossy().into_owned());
                    }
                }
            }
        }
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found = Vec::new();
        walk(&src, &mut found);
        let mut found: Vec<String> = found
            .iter()
            .map(|p| {
                p.strip_prefix(src.to_str().unwrap())
                    .unwrap()
                    .trim_start_matches('/')
                    .to_string()
            })
            .filter(|p| p != "ui/fonts.rs")
            .collect();
        found.sort();
        assert_eq!(
            found,
            [
                "bench/banner.rs",
                "diagnostics/notice.rs",
                "globe/political.rs",
                "ui/altitude.rs",
                "ui/bug_shot.rs",
                "ui/caption.rs",
                "ui/copyable.rs",
                "ui/credits.rs",
                "ui/fps.rs",
                "ui/key_strip/mod.rs",
                "ui/notices.rs",
                "ui/position.rs",
                "ui/slider.rs",
                "ui/sound_level.rs",
                "ui/status.rs",
                "ui/throttle.rs",
            ],
            "a file now spawns (or no longer spawns) text: update `drawn()` and this list"
        );
    }

    #[test]
    fn the_plugin_replaces_the_default_font_and_registers_each_role() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), TextPlugin))
            .add_plugins(UiFontsPlugin);
        app.update();
        let fonts = app.world().resource::<Assets<Font>>();
        for role in FontRole::ALL {
            let font = fonts
                .get(&role.handle())
                .expect("the role's font is loaded");
            assert_eq!(font.data.as_ref(), role.bytes(), "{role:?}");
        }
        // The default handle is the UI font: text with no `TextFont` of its own draws in it.
        assert_eq!(FontRole::Ui.handle(), Handle::<Font>::default());
        let mut cx = app.world_mut().resource_mut::<FontCx>();
        for family in [
            "Atkinson Hyperlegible Next",
            "Atkinson Hyperlegible Mono",
            "Time Fly Serif",
        ] {
            assert!(cx.collection.family_id(family).is_some(), "{family}");
        }
        assert!(cx.collection.family_id("Fira Mono").is_none());
    }

    #[test]
    fn the_roles_have_distinct_fonts() {
        let handles: BTreeSet<String> = FontRole::ALL
            .iter()
            .map(|r| format!("{:?}", r.handle().id()))
            .collect();
        assert_eq!(handles.len(), FontRole::ALL.len());
        let sizes: BTreeSet<usize> = FontRole::ALL.iter().map(|r| r.bytes().len()).collect();
        assert_eq!(sizes.len(), FontRole::ALL.len());
    }
}
