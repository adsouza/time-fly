//! Prints what the LinkNYC kiosks show: an ad of one of the game's companies, or a tourist
//! board's poster of a landmark.

use bevy::prelude::*;
use timefly_core::landmarks::types::LandmarkType;
use timefly_core::settlement::city::sign_language::SignLanguage;
use timefly_wording::ads::kiosks::KioskAd;
use timefly_wording::ads::posters::Poster;
use timefly_wording::shopfronts::SHOP_ATLAS_W;

use super::super::ads::pictures;
use super::super::shop_signs::{SignRenderer, put_px};
use super::super::street_signs::with_smaller_copies;
use super::view;

/// A screen's picture (texels): 9 by 16, and even through its smaller copies.
pub(super) const SIZE: [u32; 2] = [432, 768];
const W: u32 = SIZE[0];
const H: u32 = SIZE[1];

type Rgb = [u8; 3];
/// The left, top, right and bottom (texels) of where something goes.
type Room = [u32; 4];

const PLACE_SIZES: &[f32] = &[
    104.0, 94.0, 84.0, 75.0, 67.0, 60.0, 54.0, 48.0, 42.0, 37.0, 32.0,
];
const NAME_SIZES: &[f32] = &[58.0, 52.0, 47.0, 42.0, 38.0, 34.0, 30.0, 26.0, 23.0, 20.0];
const LINE_SIZES: &[f32] = &[32.0, 29.0, 26.0, 24.0, 22.0, 20.0];
const SMALL_SIZES: &[f32] = &[19.0, 17.0, 15.0, 13.0];

/// The paper rim of a poster, and where its picture ends and its words begin.
const RIM: u32 = 12;
const WORDS_FROM: u32 = 540;

/// Lets a frame go by between two steps of a picture. On the web they are all made on the page's
/// one thread, and a whole one in one frame would be seen as a jerk ([`super::Print`]).
pub(super) async fn rest() {
    bevy::tasks::futures_lite::future::yield_now().await;
}

/// What a picture is printed on: rows as wide as the shop signs' sheet, whose letters go down on
/// it.
struct Sheet {
    texels: Vec<u8>,
    renderer: SignRenderer,
}

impl Sheet {
    fn new() -> Self {
        Self {
            texels: vec![255; (SHOP_ATLAS_W * H * 4) as usize],
            renderer: SignRenderer::new(SignLanguage::English),
        }
    }

    fn put(&mut self, [x, y]: [u32; 2], colour: Rgb) {
        put_px(&mut self.texels, x, y, colour);
    }

    /// [`Self::fill`] for a large room, which rests after each band of it.
    async fn fill_slowly(&mut self, [x0, y0, x1, y1]: Room, colour: impl Fn([u32; 2]) -> Rgb) {
        const BAND: usize = 96;
        for y in (y0..y1).step_by(BAND) {
            self.fill([x0, y, x1, y1.min(y + BAND as u32)], &colour);
            rest().await;
        }
    }

    fn fill(&mut self, room: Room, colour: impl Fn([u32; 2]) -> Rgb) {
        for y in room[1]..room[3] {
            for x in room[0]..room[2] {
                self.put([x, y], colour([x, y]));
            }
        }
    }

    /// Writes `text` in the middle of `room`, as large as it goes.
    fn write(&mut self, text: &str, room: Room, sizes: &[f32], colour: Rgb) {
        let avail = ((room[2] - room[0]) as f32, (room[3] - room[1]) as f32);
        let mut layout = (self.renderer).fit_words(text, SignLanguage::English, avail, sizes);
        if layout.lines().count() == 2 {
            let text = in_two(text);
            layout = (self.renderer).fit_words(&text, SignLanguage::English, avail, sizes);
        }
        let lower = (avail.1 - layout.height()).max(0.0) / 2.0;
        let at = (room[0] as f32, room[1] as f32 + lower);
        let [x0, y0, x1, y1] = room.map(|n| n as i32);
        let clip = (x0, y0, x1, y1);
        (self.renderer).blit_layout(&mut self.texels, &layout, at, clip, colour);
    }

    /// Dots of `side` texels in the picture's shape, its top left at `at`.
    fn dots(&mut self, picture: timefly_wording::ads::Picture, at: [u32; 2], side: u32, ink: Rgb) {
        let rows = pictures::dots(picture);
        for (row, bits) in rows.into_iter().enumerate() {
            for column in (0..pictures::DOTS).filter(|c| bits >> (pictures::DOTS - 1 - c) & 1 == 1)
            {
                let (x, y) = (at[0] + column * side, at[1] + row as u32 * side);
                self.fill([x, y, x + side, y + side], |_| ink);
            }
        }
    }

    fn cut(self) -> Vec<u8> {
        let row = (W * 4) as usize;
        let (rows, _) = self.texels.as_chunks::<{ (SHOP_ATLAS_W * 4) as usize }>();
        rows.iter().flat_map(|r| r[..row].iter().copied()).collect()
    }
}

/// `text` on two lines: at the end of a sentence near its middle, or as even as its words allow, so
/// that no word is left on a line by itself.
fn in_two(text: &str) -> String {
    let middle = text.len() / 2;
    let off = |at: usize| at.abs_diff(middle);
    let spaces = || text.match_indices(' ').map(|(at, _)| at);
    let ends = spaces().filter(|&at| text[..at].ends_with(['.', '?', '!', ',', '·']));
    let end = ends.min_by_key(|&at| off(at));
    let end = end.filter(|&at| off(at) * 5 <= text.len());
    match end.or_else(|| spaces().min_by_key(|&at| off(at))) {
        Some(at) => format!("{}\n{}", &text[..at], &text[at + 1..]),
        None => text.into(),
    }
}

fn mix(a: Rgb, b: Rgb, by: f32) -> Rgb {
    let by = by.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| (f32::from(a[i]) * (1.0 - by) + f32::from(b[i]) * by).round() as u8)
}

/// Where each part of an ad goes.
const AD_NAME: Room = [24, 392, W - 24, 566];
const AD_LINE: Room = [26, 606, W - 26, 742];
const AD_DOT: u32 = 21;

/// A company's ad: its picture, its name and what it says.
pub(super) async fn ad(ad: &KioskAd) -> Image {
    let mut sheet = Sheet::new();
    let [ground, ink] = ad.colours;
    let middle = [W as f32 / 2.0, 204.0];
    let style = ad.line.len() % 3;
    let ground_of = |[x, y]: [u32; 2]| {
        let (dx, dy) = (x as f32 - middle[0], y as f32 - middle[1]);
        let marked = match style {
            0 => (dy.atan2(dx) / std::f32::consts::TAU * 28.0).rem_euclid(2.0) < 1.0,
            1 => (dx.hypot(dy) / 46.0).rem_euclid(2.0) < 1.0,
            _ => (x + y) / 36 % 2 == 0,
        };
        mix(ground, ink, if marked { 0.12 } else { 0.0 })
    };
    sheet.fill_slowly([0, 0, W, 590], ground_of).await;
    sheet.fill([0, 590, W, H], |_| ink);
    let side = AD_DOT * pictures::DOTS;
    sheet.dots(ad.picture, [(W - side) / 2, 38], AD_DOT, ink);
    rest().await;
    sheet.write(ad.name, AD_NAME, NAME_SIZES, ink);
    sheet.write(ad.line, AD_LINE, LINE_SIZES, ground);
    rest().await;
    image(sheet.cut())
}

/// The inks of a travel poster: its sky from the top down to the horizon, its sun, its ground, and
/// the dark of its words and shadows.
#[derive(Clone, Copy)]
struct Inks {
    sky: [Rgb; 2],
    sun: Rgb,
    ground: Rgb,
    dark: Rgb,
}

const INKS: [Inks; 6] = [
    // Noon by the sea.
    Inks {
        sky: [[22, 118, 152], [178, 224, 214]],
        sun: [255, 236, 176],
        ground: [226, 190, 120],
        dark: [16, 52, 78],
    },
    // A red evening.
    Inks {
        sky: [[206, 70, 58], [252, 204, 116]],
        sun: [255, 240, 190],
        ground: [150, 78, 62],
        dark: [70, 24, 44],
    },
    // Dusk.
    Inks {
        sky: [[42, 44, 104], [240, 142, 122]],
        sun: [255, 214, 150],
        ground: [92, 70, 112],
        dark: [28, 24, 66],
    },
    // A green morning.
    Inks {
        sky: [[52, 138, 122], [246, 230, 168]],
        sun: [255, 250, 214],
        ground: [120, 156, 86],
        dark: [22, 66, 60],
    },
    // The dry season.
    Inks {
        sky: [[232, 134, 54], [254, 228, 160]],
        sun: [255, 250, 220],
        ground: [204, 140, 78],
        dark: [96, 42, 28],
    },
    // Clear and cold.
    Inks {
        sky: [[54, 104, 168], [226, 236, 238]],
        sun: [255, 246, 214],
        ground: [146, 172, 150],
        dark: [22, 46, 86],
    },
];
/// A place of mourning has no holiday sky.
const QUIET: Inks = Inks {
    sky: [[74, 90, 108], [196, 204, 208]],
    sun: [196, 204, 208],
    ground: [122, 132, 130],
    dark: [38, 48, 60],
};
const PAPER: Rgb = [250, 242, 222];

fn inks(poster: &Poster) -> Inks {
    if poster.solemn() {
        return QUIET;
    }
    if LandmarkType::of(poster.entry) == LandmarkType::Park {
        // Grass is green.
        return INKS[3];
    }
    INKS[poster.entry.id.bytes().map(usize::from).sum::<usize>() % INKS.len()]
}

const INSIDE: u32 = RIM + 14;
const VISIT: Room = [INSIDE, 28, W - INSIDE, 54];
const PLACE: Room = [INSIDE, 52, W - INSIDE, 138];
const MOTTO: Room = [INSIDE, 138, W - INSIDE, 172];
const PICTURE: Room = [RIM + 8, 182, W - RIM - 8, WORDS_FROM - 16];
const NAME: Room = [INSIDE, WORDS_FROM + 8, W - INSIDE, WORDS_FROM + 92];
const LINE: Room = [INSIDE, WORDS_FROM + 94, W - INSIDE, WORDS_FROM + 168];
const OPEN: Room = [INSIDE, WORDS_FROM + 168, W - INSIDE, WORDS_FROM + 190];
const NOTICE: Room = [INSIDE, WORDS_FROM + 190, W - INSIDE, H - RIM - 4];
const PUBLIC_SERVICE: &str = "A PUBLIC SERVICE ANNOUNCEMENT";

/// A tourist board's poster.
pub(super) async fn poster(poster: &Poster) -> Image {
    let mut sheet = Sheet::new();
    let inks = inks(poster);
    let size = [PICTURE[2] - PICTURE[0], PICTURE[3] - PICTURE[1]];
    let view = view::picture(poster, size, inks.dark).await;
    let horizon = match &view {
        Some(view) => PICTURE[1] + view.horizon.min(size[1] - 24),
        None => WORDS_FROM - 90,
    };
    let sun = [W as f32 * 0.7, 236.0];
    let rays = !poster.solemn();
    let behind = |[x, y]: [u32; 2]| {
        if y >= horizon {
            // The ground comes forward in bands.
            let near = ((y - horizon) / 26) as f32 * 0.07;
            return mix(inks.ground, inks.dark, near.min(0.35));
        }
        // The sky is printed in bands too.
        let down = (y as f32 / horizon as f32 * 9.0).floor() / 8.0;
        let sky = mix(inks.sky[0], inks.sky[1], down);
        if !rays {
            return sky;
        }
        let (dx, dy) = (x as f32 - sun[0], y as f32 - sun[1]);
        if dx.hypot(dy) < 58.0 {
            return inks.sun;
        }
        let ray = (dy.atan2(dx) / std::f32::consts::TAU * 32.0).rem_euclid(2.0) < 1.0;
        mix(sky, inks.sun, if ray { 0.13 } else { 0.0 })
    };
    sheet.fill([0, 0, W, H], |_| PAPER);
    sheet
        .fill_slowly([RIM, RIM, W - RIM, WORDS_FROM], behind)
        .await;
    match &view {
        Some(view) => {
            let over =
                |[x, y]: [u32; 2]| view.over([x - PICTURE[0], y - PICTURE[1]], behind([x, y]));
            sheet.fill_slowly(PICTURE, over).await;
        }
        // It has no model of its own: the fly goes there by itself.
        None => {
            let side = 16;
            let left = (W - side * pictures::DOTS) / 2;
            let fly = timefly_wording::ads::Picture::Fly;
            sheet.dots(fly, [left, 236], side, inks.dark);
        }
    }
    sheet.fill([RIM, WORDS_FROM, W - RIM, H - RIM], |_| inks.dark);
    rest().await;
    let place = poster.place.to_uppercase();
    sheet.write(verb(poster), VISIT, SMALL_SIZES, PAPER);
    sheet.write(&place, PLACE, PLACE_SIZES, PAPER);
    sheet.write(poster.motto, MOTTO, LINE_SIZES, PAPER);
    rest().await;
    sheet.write(&poster.entry.name, NAME, NAME_SIZES, inks.sun);
    sheet.write(poster.line, LINE, LINE_SIZES, PAPER);
    let dim = mix(inks.dark, PAPER, 0.72);
    sheet.write(&poster.open, OPEN, SMALL_SIZES, dim);
    sheet.write(
        PUBLIC_SERVICE,
        NOTICE,
        SMALL_SIZES,
        mix(inks.dark, PAPER, 0.5),
    );
    rest().await;
    image(sheet.cut())
}

/// What the board asks: those who are there already needn't come far.
fn verb(poster: &Poster) -> &'static str {
    match LandmarkType::of(poster.entry) {
        _ if poster.solemn() => "VISIT",
        LandmarkType::Nature => "BREATHE IN",
        LandmarkType::Ancient => "TRAVEL BACK TO",
        LandmarkType::Tower => "LOOK UP IN",
        LandmarkType::Park => "TAKE A WALK IN",
        LandmarkType::Fort => "HOLD OUT FOR",
        LandmarkType::Stage | LandmarkType::Sport => "HAVE A NIGHT OUT IN",
        _ => "VISIT",
    }
}

/// A picture as a texture, with its smaller copies.
fn image(texels: Vec<u8>) -> Image {
    with_smaller_copies(texels, SIZE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::tasks::{block_on, poll_once};
    use parley::PositionedLayoutItem;
    use timefly_core::deep_time::CalendarYear;
    use timefly_wording::ads::kiosks::kiosk_ads;
    use timefly_wording::ads::posters;

    /// Checks that `text` goes into `room` whole, at a word a time, with a glyph for each letter.
    fn check(renderer: &mut SignRenderer, text: &str, room: Room, sizes: &[f32]) {
        let avail = ((room[2] - room[0]) as f32, (room[3] - room[1]) as f32);
        let layout = renderer.fit_words(text, SignLanguage::English, avail, sizes);
        assert!(
            layout.width() <= avail.0 && layout.height() <= avail.1,
            "{text}: {} by {}",
            layout.width(),
            layout.height()
        );
        for item in layout
            .lines()
            .flat_map(|line| line.items().collect::<Vec<_>>())
        {
            if let PositionedLayoutItem::GlyphRun(run) = item {
                let missing = run.positioned_glyphs().filter(|g| g.id == 0).count();
                assert_eq!(missing, 0, "{text} has no glyph");
            }
        }
    }

    #[test]
    fn every_ad_fits_and_can_be_written() {
        let mut renderer = SignRenderer::new(SignLanguage::English);
        for ad in kiosk_ads(CalendarYear::PRESENT) {
            check(&mut renderer, ad.name, AD_NAME, NAME_SIZES);
            check(&mut renderer, ad.line, AD_LINE, LINE_SIZES);
        }
    }

    /// A share of the landmarks, so that the tests share the work.
    fn check_posters(part: usize) {
        let mut renderer = SignRenderer::new(SignLanguage::English);
        for poster in posters::all().skip(part).step_by(4) {
            check(
                &mut renderer,
                &poster.place.to_uppercase(),
                PLACE,
                PLACE_SIZES,
            );
            check(&mut renderer, poster.motto, MOTTO, LINE_SIZES);
            check(&mut renderer, &poster.entry.name, NAME, NAME_SIZES);
            check(&mut renderer, poster.line, LINE, LINE_SIZES);
            check(&mut renderer, &poster.open, OPEN, SMALL_SIZES);
            check(&mut renderer, verb(&poster), VISIT, SMALL_SIZES);
        }
        check(&mut renderer, PUBLIC_SERVICE, NOTICE, SMALL_SIZES);
    }

    #[test]
    fn a_quarter_of_the_posters_fit_and_can_be_written() {
        check_posters(0);
    }

    #[test]
    fn a_second_quarter_of_the_posters_fit() {
        check_posters(1);
    }

    #[test]
    fn a_third_quarter_of_the_posters_fit() {
        check_posters(2);
    }

    #[test]
    fn the_last_quarter_of_the_posters_fit() {
        check_posters(3);
    }

    #[test]
    fn a_poster_shows_its_landmark_against_the_sky() {
        for id in ["eiffel-tower", "giza-khufu", "colossus-of-rhodes"] {
            let poster = posters::all().find(|p| p.entry.id == id).expect(id);
            let view = view::picture(&poster, [392, 340], [20, 20, 40]);
            let view = block_on(view).expect(id);
            let covers = view.covers();
            assert!((0.08..0.9).contains(&covers), "{id}: {covers}");
        }
    }

    /// The picture's own texels, made a step at a time; keeps the `longest` step's time.
    fn stepped(job: impl Future<Output = Image>, longest: &mut std::time::Duration) -> Vec<u8> {
        let mut job = std::pin::pin!(job);
        loop {
            let start = std::time::Instant::now();
            let done = block_on(poll_once(&mut job));
            *longest = start.elapsed().max(*longest);
            if let Some(image) = done {
                let mut texels = image.data.expect("its texels");
                texels.truncate((W * H * 4) as usize);
                return texels;
            }
        }
    }

    /// Writes some screens for a look: `TIMEFLY_SIGN_SHEETS=<folder>`, and the ids of the
    /// landmarks to show in `TIMEFLY_POSTERS`, or how many of each kind to skip between.
    #[test]
    #[ignore = "writes a picture for a person to look at"]
    fn write_kiosk_sheets() {
        const ACROSS: usize = 8;
        let folder = std::env::var("TIMEFLY_SIGN_SHEETS").expect("a folder");
        let mut longest = std::time::Duration::ZERO;
        let wanted = std::env::var("TIMEFLY_POSTERS").unwrap_or_else(|_| "110".into());
        let start = std::time::Instant::now();
        let posters: Vec<_> = match wanted.parse::<usize>() {
            Ok(step) => posters::all()
                .step_by(step)
                .map(|p| stepped(super::poster(&p), &mut longest))
                .collect(),
            Err(_) => wanted
                .split(',')
                .map(|id| {
                    let poster = posters::all().find(|p| p.entry.id == id).expect(id);
                    let one = stepped(super::poster(&poster), &mut longest);
                    println!("{id}: longest step {:?}", std::mem::take(&mut longest));
                    one
                })
                .collect(),
        };
        println!("{} posters in {:?}", posters.len(), start.elapsed());
        let start = std::time::Instant::now();
        let ads = kiosk_ads(CalendarYear::PRESENT);
        let ads = ads.iter().step_by(3);
        let ads: Vec<_> = ads.map(|ad| stepped(super::ad(ad), &mut longest)).collect();
        println!("{} ads in {:?}", ads.len(), start.elapsed());
        for (name, all) in [("posters", posters), ("ads", ads)] {
            let down = all.len().div_ceil(ACROSS);
            let (w, h) = (W as usize * ACROSS, H as usize * down);
            let mut sheet = vec![90; w * h * 3];
            for (k, texels) in all.iter().enumerate() {
                let (left, top) = (k % ACROSS * W as usize, k / ACROSS * H as usize);
                for (i, texel) in texels.as_chunks::<4>().0.iter().enumerate() {
                    let (x, y) = (left + i % W as usize, top + i / W as usize);
                    sheet[(y * w + x) * 3..][..3].copy_from_slice(&texel[..3]);
                }
            }
            let mut bytes = format!("P6\n{w} {h}\n255\n").into_bytes();
            bytes.extend(sheet);
            std::fs::write(format!("{folder}/kiosk-{name}.ppm"), bytes).expect("written");
        }
    }
}
