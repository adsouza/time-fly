//! The UI's texts against the embedded fonts: every glyph the UI can draw is in the face its
//! role sets (the fonts live in [`crate::scene::fonts`], which the globe's labels share).

use std::collections::BTreeSet;

use bevy::asset::AssetPlugin;
use bevy::text::{FontCx, TextPlugin};
use timefly_core::deep_time::{YearsBp, slider_to_years};
use timefly_core::flight::position::write_heading_label;
use ttf_parser::Face;

use bevy::prelude::*;

use crate::application::dive::Barred;
use crate::bench::region::banner::{BannerKey, banner_lines_for};
use crate::bench::region::{BENCH_REGIONS, PathKind, Segment};
use crate::diagnostics::notice::{notice_text, saved_phrase};
use crate::navigation::{
    CAPTION_TEXT, FALLBACK_NOTICE_TEXT, OWN_PLACE_CAPTION_TEXT, RESUME_CAPTION_TEXT,
    SHARED_CAPTION_TEXT, hop_text, reconstruct_text, water_text,
};
use crate::scene::GlobeRenderStatus;
use crate::scene::fonts::*;
use crate::session::snapshot::link::LinkError;
use crate::ui::altitude::{Altitude, altitude_label};
use crate::ui::bug_shot::{NOTHING_TO_SHOOT_TEXT, shot_not_saved_text, shot_saved_text};
use crate::ui::climb_buttons;
use crate::ui::copyable::{COPIED_LABEL, COPY_LABEL};
use crate::ui::count_question;
use crate::ui::crash_notice::NoticeButton;
use crate::ui::credits::{CREDITS_TEXT, CREDITS_TITLE};
use crate::ui::fps::{
    fps_label, model_lod_label, noise_label, polygons_label, render_scale_label, window_size_label,
};
use crate::ui::own_place;
use crate::ui::position::{Place, ShotWorld, THEN_LABEL, write_readout};
use crate::ui::share_link;
use crate::ui::slider::{OLDEST_CAPTION, PRESENT_CAPTION, slider_labels, year_after_title};
use crate::ui::sound_panel;
use crate::ui::status::{
    BUILDING_PLATES_TEXT, LOADING_TEXT, loading_progress_text, status_message,
};
use crate::ui::swim_note;
use crate::ui::throttle::{ThrottleKind, throttle_line};
use crate::ui::tilt_button;
use crate::ui::update_notice;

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

    // count_question.rs
    add(Ui, "count question", count_question::question("ada@engine"));
    for (label, _) in count_question::ANSWERS {
        add(Ui, "count question", label.to_string());
    }

    // credits.rs
    add(Ui, "credits body", CREDITS_TEXT.to_string());
    add(Narrative, "credits heading", CREDITS_TITLE.to_string());

    // tally.rs: the page with everything found, in many years and gone into.
    {
        use crate::ui::tally::{ENTERED_TEXT, Line, TALLY_TITLE, page};
        use timefly_core::discoveries::{Sighting, Tally, kinds};
        add(Narrative, "tally heading", TALLY_TITLE.to_string());
        add(Ui, "tally", ENTERED_TEXT.to_string());
        let mut tally = Tally::default();
        for kind in kinds() {
            for years in 0..10 {
                tally.count(&Sighting {
                    find: kind.id.clone(),
                    at: String::new(),
                    lat: 0.0,
                    lon: 0.0,
                    altitude_m: 0.0,
                    age: YearsBp(f64::from(years)),
                    entered: Some(String::new()),
                    times: 1,
                });
            }
        }
        for line in page(&tally) {
            match line {
                Line::Chapter(name, found) => {
                    add(Narrative, "tally chapter", name.to_string());
                    add(Ui, "tally total", found);
                }
                Line::Section(name, found) => {
                    add(UiBold, "tally section", name.to_string());
                    add(Ui, "tally total", found);
                }
                Line::Find(find) => {
                    if let Some(years) = find.years {
                        add(Ui, "tally years", years);
                    }
                }
            }
        }
    }

    // slider.rs: the era title over the whole slider, and the end captions.
    for age in ages() {
        let (title, year) = slider_labels(age);
        add(Narrative, "slider era title", title);
        add(Ui, "slider calendar year", year_after_title(&year));
    }
    add(Ui, "slider caption", OLDEST_CAPTION.to_string());
    add(Ui, "slider caption", PRESENT_CAPTION.to_string());

    // altitude.rs
    for step in 0..=450_u16 {
        let metres = f32::from(step) * 137.3;
        let agl = if step % 2 == 0 {
            f32::from(step % 100) * 0.1
        } else {
            metres
        };
        add(
            Ui,
            "altitude",
            altitude_label(Altitude::Metres {
                asl_m: metres,
                agl_m: agl,
            }),
        );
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
        for api in [None, Some("WebGL2"), Some("WebGPU")] {
            add(
                Readout,
                "window size",
                window_size_label(UVec2::new(w, h), api),
            );
        }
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
        add(Readout, "polygons", polygons_label(count, true));
        add(Readout, "polygons", polygons_label(count, false));
    }
    for pinned in [false, true] {
        add(Readout, "noise", noise_label(pinned).to_string());
        for thousandth in 0..=1000_u16 {
            if let Some(label) = render_scale_label(f32::from(thousandth) / 1000.0, pinned) {
                add(Readout, "render scale", label);
            }
            if let Some(label) = model_lod_label(f32::from(thousandth) / 1000.0, pinned) {
                add(Readout, "model detail", label);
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
    for text in [
        share_link::COPIED_TEXT,
        share_link::REFUSED_TEXT,
        share_link::NOT_COPIED_TEXT,
        share_link::NOTHING_TO_SHARE_TEXT,
        share_link::UPDATED_TEXT,
        share_link::CHANGED_TEXT,
        share_link::FAILED_TEXT,
        own_place::DENIED_TEXT,
        own_place::UNAVAILABLE_TEXT,
        own_place::TIMED_OUT_TEXT,
        own_place::FAILED_TEXT,
        swim_note::note(Barred::Fall).unwrap(),
        swim_note::note(Barred::Ice).unwrap(),
    ] {
        add(Ui, "toast", text.to_string());
    }
    for accuracy_m in [12_345.0, f64::NAN] {
        let fix = timefly_core::flight::locate::Fix::new(0.0, 0.0, accuracy_m).unwrap();
        add(Ui, "toast", own_place::rough_text(&fix).unwrap());
    }
    for error in [LinkError::Damaged, LinkError::Version(2)] {
        add(Ui, "toast", share_link::unreadable_text(&error));
    }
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
    for word in climb_buttons::WORDS {
        add(Ui, "climb buttons", word.to_string());
    }
    for word in tilt_button::WORDS {
        add(Ui, "tilt button", word.to_string());
    }
    for word in update_notice::words() {
        add(Ui, "update notice", word);
    }
    for kind in [
        crate::audio::SoundKind::Ambient,
        crate::audio::SoundKind::Effects,
    ] {
        add(Ui, "sound sliders", sound_panel::label(kind).to_string());
        let unlike = crate::audio::SoundSettings::default().with_level(kind, 5);
        add(Ui, "sound level", unlike.label());
    }
    // The sound level (`ui::sound_level`).
    for volume in 0..=crate::audio::mix::VOLUME_STEPS {
        for muted in [false, true] {
            let settings = crate::audio::SoundSettings {
                volume,
                muted,
                ..Default::default()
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
    // The HUD scale toast (`ui::hud_scale`).
    for scale in [
        crate::ui::hud_scale::MIN_SCALE,
        crate::ui::hud_scale::DEFAULT_SCALE,
        crate::ui::hud_scale::MAX_SCALE,
    ] {
        add(Ui, "hud scale", crate::ui::hud_scale::label(scale));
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
    add(Narrative, "late water line", water_text());
    add(Narrative, "resume caption", RESUME_CAPTION_TEXT.to_string());
    add(Narrative, "shared caption", SHARED_CAPTION_TEXT.to_string());
    add(
        Narrative,
        "own place caption",
        OWN_PLACE_CAPTION_TEXT.to_string(),
    );

    // key_strip: every chip's and hint's word, in every variant.
    {
        use crate::ui::key_strip::hints::sprint_hint;
        use crate::ui::key_strip::{Chip, InputKind, KeySet, World, hints};
        let mut strip = 0;
        let key_sets = [
            KeySet::Unity,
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

/// The tally's finds are drawn in [`name_font`].
#[test]
fn the_name_faces_draw_everything_there_is_to_find() {
    let faces = NAME_FACES.map(face);
    let lacking: BTreeSet<char> = timefly_core::discoveries::kinds()
        .iter()
        .flat_map(|kind| kind.name.chars())
        .filter(|&ch| !faces.iter().any(|f| f.glyph_index(ch).is_some()))
        .collect();
    assert!(lacking.is_empty(), "{lacking:?}");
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

/// The place names the readout and the globe draw: settlements at any date, cities and Chinese
/// provinces (`tools/fonts/subset_map_names.py` collects the same tables).
#[test]
fn the_map_faces_draw_every_place_name() {
    let faces: Vec<_> = std::iter::once(FontRole::Ui.bytes())
        .chain(MAP_FACES.iter().map(|(_, bytes)| *bytes))
        .map(|bytes| Face::parse(bytes, 0).unwrap())
        .collect();
    let mut names: BTreeSet<&str> = BTreeSet::new();
    for site in timefly_core::settlement::documented::shipped_sites() {
        names.insert(&site.name);
        names.extend(site.names.iter().map(|(.., name)| name.as_str()));
    }
    names.extend(
        timefly_core::settlement::recorded::shipped_cities()
            .iter()
            .map(|city| city.name.as_str()),
    );
    names.extend(timefly_core::settlement::city_names::table_names());
    names.extend(timefly_core::culture::province_names());
    assert!(names.len() > 10_000, "{} names", names.len());
    let missing: Vec<_> = names
        .iter()
        .filter_map(|name| {
            let lacking: String = name
                .chars()
                .filter(|&ch| !faces.iter().any(|f| f.glyph_index(ch).is_some()))
                .collect();
            (!lacking.is_empty()).then_some((name, lacking))
        })
        .collect();
    assert!(missing.is_empty(), "{} names: {missing:?}", missing.len());
}

/// The caption line's faces draw every letter of today's districts
/// (`tools/bakers/bake_districts.py`).
#[test]
fn the_map_faces_draw_every_district() {
    let faces: Vec<_> = std::iter::once(FontRole::Ui.bytes())
        .chain(MAP_FACES.iter().map(|(_, bytes)| *bytes))
        .map(|bytes| Face::parse(bytes, 0).unwrap())
        .collect();
    let packs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/today-districts");
    let mut letters = BTreeSet::new();
    for pack in std::fs::read_dir(packs).expect("fetch packs with packaging/fetch_historical.py") {
        let bytes = std::fs::read(pack.unwrap().path()).unwrap();
        let tile = timefly_core::culture::districts::DistrictTile::decode(&bytes).unwrap();
        letters.extend(tile.names().flat_map(str::chars));
    }
    assert!(letters.len() > 100, "{letters:?}");
    letters.retain(|&ch| !faces.iter().any(|f| f.glyph_index(ch).is_some()));
    assert!(letters.is_empty(), "no glyph for {letters:?}");
}

/// The files that spawn `Text`: a new one must add its strings to [`drawn`].
#[test]
fn the_files_that_spawn_text_are_all_in_the_coverage_list() {
    fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if path.file_name().is_some_and(|n| n == "tests") {
                    continue;
                }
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
    let crates_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut found = Vec::new();
    for crate_name in [
        "timefly",
        "timefly_shell",
        "timefly_settlement_scene",
        "timefly_ui",
        "timefly_plants",
        "timefly_underwater",
        "timefly_transport",
        "timefly_landforms",
        "timefly_bench",
    ] {
        let src = crates_dir.join(crate_name).join("src");
        let mut crate_found = Vec::new();
        walk(&src, &mut crate_found);
        for p in crate_found {
            let rel = p
                .strip_prefix(src.to_str().unwrap())
                .unwrap()
                .trim_start_matches('/')
                .to_string();
            if rel.starts_with("tests/") || rel.contains("/tests/") {
                continue;
            }
            found.push(rel);
        }
    }
    let mut found: Vec<String> = found
        .into_iter()
        .filter(|p| p != "scene/fonts.rs" && p != "ui/tests/fonts.rs")
        // The download's own window has two plain English lines, in Bevy's font.
        .filter(|p| p != "tables/native/progress.rs")
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            "bench/banner.rs",
            "globe/political.rs",
            "ui/altitude.rs",
            "ui/bug_shot.rs",
            "ui/caption.rs",
            "ui/climb_buttons.rs",
            "ui/copyable.rs",
            "ui/count_question.rs",
            "ui/crash_notice.rs",
            "ui/credits.rs",
            "ui/fps.rs",
            "ui/hud_scale.rs",
            "ui/key_strip/mod.rs",
            "ui/notices.rs",
            "ui/position.rs",
            "ui/slider.rs",
            "ui/sound_level.rs",
            "ui/sound_panel.rs",
            "ui/status.rs",
            "ui/tally.rs",
            "ui/throttle.rs",
            "ui/tilt_button.rs",
            "ui/update_notice.rs",
            "ui/wider_names.rs",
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
