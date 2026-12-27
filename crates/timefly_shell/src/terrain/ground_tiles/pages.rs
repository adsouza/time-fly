//! What each page of the saved ground holds, and which are drawn next ([`Pages`]).

use std::collections::HashMap;

use bevy::prelude::*;
use bytemuck::{Pod, Zeroable};

use super::select::{BORDER, COARSEST, FINEST, OWN, Tile, Wanted};

/// The table's slots a side for each level, a power of two: tiles that far apart share one, and a
/// camera never wants both.
pub(super) const SLOTS: i32 = 32;
pub(super) const TABLE_SLOTS: usize = (COARSEST - FINEST + 1) as usize * (SLOTS * SLOTS) as usize;
/// Frames a new tile takes to fade in over its parent.
pub(super) const FADE: u64 = 12;
/// Upper-16-bit slot marker for a tile whose fade-in has settled (wraparound-proof).
pub(super) const FADE_DONE: u32 = 0xffff;
/// Bitmask for a fading tile's `born` frame in the upper 16 bits of a slot entry.
const FADE_MASK: u32 = 0x7fff;
/// The most tiles drawn a frame, and how many times that where far more are due: a fast turn, or
/// flight into a city that is still loading.
pub(super) const BUDGET: usize = 6;
pub(super) const MOST_BUDGETS: usize = 4;
/// The tiles drawn a frame while nothing shows yet, behind the cloud.
pub(super) const BARE_BUDGET: usize = 24;
/// Leaner tile-bake budgets on WebGL2 so entry and flight do not stall on large FBO bursts.
pub(super) const WEBGL_BUDGET: usize = 2;
pub(super) const WEBGL_BARE_BUDGET: usize = 6;
pub(super) const WEBGL_MOST_BUDGETS: usize = 2;
/// Tighter tile-bake budgets on mobile WebGL2 so dense cities stay within GPU watchdog limits.
pub(super) const WEBGL_MOBILE_BUDGET: usize = 1;
pub(super) const WEBGL_MOBILE_BARE_BUDGET: usize = 2;
pub(super) const WEBGL_MOBILE_MOST_BUDGETS: usize = 1;
/// The most jobs a frame ever has (`terrain.wesl`'s `Jobs`).
pub(super) const MOST_JOBS: usize = BARE_BUDGET * MOST_BUDGETS;
/// The samples a texel of a page drawn again to smooth the paint's hard edges (`terrain.wesl`'s
/// `FINE_SAMPLES`): it counts as so many tiles.
const FINE: u16 = 4;
/// While the ground passes by, a page is smoothed only every so many frames.
const FLYING_SMOOTHED: u64 = 4;
/// How far the camera climbs or sinks (a power of two) before a tile is drawn again: some of the
/// paint fades with the distance from the camera.
const HEIGHT_STEP: f64 = 0.2;
/// The same for how far off a pixel reads a tile's texels ([`Pace::reach`]).
const REACH_STEP: f64 = 0.7;

/// One tile to draw (`terrain.wesl`'s `Job`).
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub(super) struct Job {
    /// The page's first texel, from the root's corner in the level's texels.
    origin: [i32; 2],
    level: i32,
    pub page: u16,
    /// 1 or [`FINE`].
    samples: u16,
}

impl Job {
    pub fn new(tile: Tile, page: usize, samples: u16) -> Job {
        Job {
            origin: (tile.at * OWN - BORDER).to_array(),
            level: tile.level,
            page: page as u16,
            samples,
        }
    }
}

#[derive(Copy, Clone, Debug)]
struct Page {
    tile: Tile,
    /// The frames it was first and last drawn in, and last wanted.
    born: u64,
    drawn: u64,
    wanted: u64,
    /// The [`Pace`]'s height and reach that it was drawn for.
    height: f64,
    reach: f64,
    stale: bool,
    /// The samples a texel it was drawn with.
    samples: u16,
}

/// How a frame's tiles are drawn.
#[derive(Copy, Clone, Debug)]
pub(super) struct Pace {
    /// The camera's height above the ground (m).
    pub height: f64,
    /// That times the [`Detail`](super::select::Detail)'s stretch, which tells how far off the
    /// ground is that a tile's texels are read for.
    pub reach: f64,
    /// Whether the ground passes by fast.
    pub flies: bool,
    /// The most tiles a frame, usually.
    pub budget: usize,
    /// Maximum backlog multiplier on `budget` (`MOST_BUDGETS` normally; smaller on WebGL2).
    pub max_budgets: usize,
    /// Whether to run the 4× supersampled smoothing redraw pass (skipped on mobile WebGL2).
    pub allow_fine: bool,
}

/// Platform-appropriate tile-bake pace for a frame.
pub(super) fn tile_pace(
    height: f64,
    reach: f64,
    flies: bool,
    shown: bool,
    webgl: bool,
    mobile: bool,
) -> Pace {
    let (budget, max_budgets, allow_fine) = match (webgl, mobile) {
        (true, true) => (
            if shown {
                WEBGL_MOBILE_BUDGET
            } else {
                WEBGL_MOBILE_BARE_BUDGET
            },
            WEBGL_MOBILE_MOST_BUDGETS,
            false,
        ),
        (true, false) => (
            if shown {
                WEBGL_BUDGET
            } else {
                WEBGL_BARE_BUDGET
            },
            WEBGL_MOST_BUDGETS,
            true,
        ),
        (false, _) => (if shown { BUDGET } else { BARE_BUDGET }, MOST_BUDGETS, true),
    };
    Pace {
        height,
        reach,
        flies,
        budget,
        max_budgets,
        allow_fine,
    }
}

/// What each page holds.
#[derive(Debug)]
pub(super) struct Pages {
    pages: Vec<Option<Page>>,
    of: HashMap<Tile, usize>,
    frame: u64,
}

impl Pages {
    pub fn new(count: u32) -> Pages {
        Pages {
            pages: vec![None; count as usize],
            of: HashMap::new(),
            // A page born at 0 has faded in.
            frame: FADE,
        }
    }

    /// The ground of `area` changed (region-local x, z; m): the pages over it are due again, and
    /// show their old picture until then.
    pub fn spoil(&mut self, area: Rect) {
        for page in self.pages.iter_mut().flatten() {
            page.stale |= !page.tile.area().intersect(area).is_empty();
        }
    }

    /// Whether every tile in view is drawn and up to date.
    pub fn shows(&self, wanted: &Wanted) -> bool {
        wanted.tiles[..wanted.seen]
            .iter()
            .all(|tile| self.page(tile).is_some_and(|page| !page.stale))
    }

    fn page(&self, tile: &Tile) -> Option<&Page> {
        self.pages[*self.of.get(tile)?].as_ref()
    }

    /// The next frame's tiles to draw for the `wanted` ones (no more than the pages). `creeping`
    /// are those in view whose ground moves by itself (the dunes), so it is drawn again at rest.
    pub fn plan(&mut self, wanted: &Wanted, creeping: &[Tile], pace: Pace) -> Vec<Job> {
        self.frame += 1;
        let (due, wrong) = self.due(wanted, &pace);
        let missing = wanted.tiles.iter().filter(|t| !self.of.contains_key(*t));
        let missing: Vec<Tile> = missing.copied().collect();
        let more = (missing.len() + wrong) / (3 * pace.budget.max(1));
        let budget = pace.budget * (1 + more).min(pace.max_budgets.max(1));
        // Ground missing and ground out of date in view share it.
        let new = budget - wrong.min(budget / 2);
        let mut jobs = Vec::new();
        for tile in missing.into_iter().take(new) {
            let Some(page) = self.claim(tile, &pace) else {
                break;
            };
            jobs.push(Job::new(tile, page, 1));
        }
        let mut spent = jobs.len();
        for i in due {
            if spent >= budget {
                break;
            }
            // Changed ground is wanted soon; ground at another height keeps its smooth edges.
            let samples = self.pages[i].map_or(1, |p| {
                if p.stale || !pace.allow_fine {
                    1
                } else {
                    p.samples
                }
            });
            jobs.extend(self.redraw(i, &pace, samples));
            spent += usize::from(samples);
        }
        // What is left smooths a tile in view.
        let every = if pace.flies { FLYING_SMOOTHED } else { 1 };
        if pace.allow_fine
            && spent + usize::from(FINE) <= pace.budget
            && self.frame.is_multiple_of(every)
            && let Some(i) = self.rough(&wanted.tiles[..wanted.seen])
        {
            jobs.extend(self.redraw(i, &pace, FINE));
        }
        if jobs.is_empty()
            && self.frame.is_multiple_of(FINE.into())
            && let Some(i) = self.oldest(creeping)
        {
            let samples = if pace.allow_fine { FINE } else { 1 };
            jobs.extend(self.redraw(i, &pace, samples));
        }
        jobs
    }

    /// Notes which pages are wanted. The ones due again: those in view first, out of date before
    /// drawn for another height, then the ones drawn longest ago; and how many of them are both in
    /// view and out of date.
    fn due(&mut self, wanted: &Wanted, pace: &Pace) -> (Vec<usize>, usize) {
        let mut due: Vec<(bool, bool, u64, usize)> = Vec::new();
        for (rank, tile) in wanted.tiles.iter().enumerate() {
            let Some(&i) = self.of.get(tile) else {
                continue;
            };
            let Some(page) = &mut self.pages[i] else {
                continue;
            };
            page.wanted = self.frame;
            if page.stale
                || (page.height / pace.height).log2().abs() > HEIGHT_STEP
                || (page.reach / pace.reach).log2().abs() > REACH_STEP
            {
                due.push((rank >= wanted.seen, !page.stale, page.drawn, i));
            }
        }
        due.sort_unstable();
        let wrong = due.iter().filter(|d| !d.0 && !d.1).count();
        (due.into_iter().map(|d| d.3).collect(), wrong)
    }

    /// Gives `tile` a free page, else the one wanted longest ago; `None` where this frame wants
    /// them all.
    fn claim(&mut self, tile: Tile, pace: &Pace) -> Option<usize> {
        let last_wanted = |page: &Option<Page>| page.map_or(0, |p| p.wanted);
        let (i, page) = self
            .pages
            .iter()
            .enumerate()
            .min_by_key(|(_, page)| last_wanted(page))?;
        if last_wanted(page) == self.frame {
            return None;
        }
        if let Some(old) = page {
            self.of.remove(&old.tile);
        }
        self.pages[i] = Some(Page {
            tile,
            born: self.frame,
            drawn: self.frame,
            wanted: self.frame,
            height: pace.height,
            reach: pace.reach,
            stale: false,
            samples: 1,
        });
        self.of.insert(tile, i);
        Some(i)
    }

    fn redraw(&mut self, i: usize, pace: &Pace, samples: u16) -> Option<Job> {
        let page = self.pages[i].as_mut()?;
        page.drawn = self.frame;
        page.stale = false;
        page.height = pace.height;
        page.reach = pace.reach;
        page.samples = samples;
        Some(Job::new(page.tile, i, samples))
    }

    /// The first of `tiles` whose page has one sample a texel.
    fn rough(&self, tiles: &[Tile]) -> Option<usize> {
        let mut held = tiles.iter().filter_map(|tile| self.of.get(tile).copied());
        held.find(|&i| self.pages[i].is_some_and(|page| page.samples < FINE))
    }

    fn oldest(&self, tiles: &[Tile]) -> Option<usize> {
        let held = tiles.iter().filter_map(|tile| self.of.get(tile).copied());
        held.min_by_key(|&i| self.pages[i].map_or(0, |page| page.drawn))
    }

    /// Current page-plan frame counter (low 15 bits match fading slot `born` tags).
    pub fn frame(&self) -> u32 {
        (self.frame as u32) & FADE_MASK
    }

    /// Whether any resident page is still fading in over its parent.
    pub fn any_fading(&self) -> bool {
        self.pages
            .iter()
            .flatten()
            .any(|page| self.frame.saturating_sub(page.born) < FADE)
    }

    /// The table `ground.wesl` finds a tile's page by (`SavedTable::slots`).
    ///
    /// Upper 16 bits of `slot.x` hold `(born & 0x7fff)` while fading (so slots stay constant
    /// across all intermediate fade frames) and [`FADE_DONE`] (`0xffff`) once settled.
    pub fn table(&self) -> Vec<[u32; 2]> {
        let mut slots = vec![[0; 2]; TABLE_SLOTS];
        let mut held = vec![0; TABLE_SLOTS];
        for (i, page) in self.pages.iter().enumerate() {
            let Some(page) = page else { continue };
            // Of tiles that share a slot, the one wanted last.
            let slot = slot(&page.tile);
            if held[slot] > page.wanted {
                continue;
            }
            held[slot] = page.wanted;
            let fade_code = if self.frame.saturating_sub(page.born) >= FADE {
                FADE_DONE
            } else {
                (page.born as u32) & FADE_MASK
            };
            slots[slot] = [(i as u32 + 1) | (fade_code << 16), tag(&page.tile)];
        }
        slots
    }
}

fn slot(tile: &Tile) -> usize {
    let at = tile.at & (SLOTS - 1);
    ((tile.level - FINEST) * SLOTS * SLOTS + at.y * SLOTS + at.x) as usize
}

/// What tells a tile from the others of its slot.
fn tag(tile: &Tile) -> u32 {
    let high = (tile.at / SLOTS).as_uvec2();
    high.x | (high.y << 16)
}

#[cfg(test)]
mod tests {
    use super::super::select::tests::{choose_flat, eye, tile_at};
    use super::*;
    use bevy::math::{DVec2, DVec3};

    const EVERYWHERE: Rect = Rect {
        min: Vec2::splat(-1e7),
        max: Vec2::splat(1e7),
    };

    fn pace(height: f64) -> Pace {
        Pace {
            height,
            reach: height,
            flies: false,
            budget: 6,
            max_budgets: MOST_BUDGETS,
            allow_fine: true,
        }
    }

    fn filled(wanted: &Wanted) -> Pages {
        let mut pages = Pages::new(512);
        while !wanted.tiles.iter().all(|t| pages.of.contains_key(t)) {
            pages.plan(wanted, &[], pace(400.0));
        }
        pages
    }

    #[test]
    fn the_pages_fill_within_the_budget_and_then_rest() {
        let wanted = choose_flat(&eye(400.0, 15.0), 512);
        let count = wanted.tiles.len();
        let mut pages = Pages::new(512);
        assert!(!pages.shows(&wanted));
        let mut frames = 0;
        while !wanted.tiles.iter().all(|t| pages.of.contains_key(t)) {
            let jobs = pages.plan(&wanted, &[], pace(400.0));
            assert!((1..=24).contains(&jobs.len()));
            frames += 1;
        }
        assert!((count / 24..count / 6).contains(&frames), "{frames}");
        assert!(pages.shows(&wanted));
        // Then those in view are smoothed, one a frame.
        let rough = |pages: &Pages| {
            let seen = wanted.tiles[..wanted.seen].iter();
            seen.filter(|tile| pages.page(tile).unwrap().samples == 1)
                .count()
        };
        for left in (0..rough(&pages)).rev() {
            let jobs = pages.plan(&wanted, &[], pace(400.0));
            assert_eq!(jobs.iter().map(|j| j.samples).collect::<Vec<_>>(), [FINE]);
            assert_eq!(rough(&pages), left);
        }
        // At rest nothing is drawn, but a tile every few frames in turn where the dunes creep.
        for _ in 0..8 {
            assert!(pages.plan(&wanted, &[], pace(400.0)).is_empty());
        }
        let creeping = &wanted.tiles[3..9];
        let mut turn = Vec::new();
        for _ in 0..creeping.len() * usize::from(FINE) {
            for job in pages.plan(&wanted, creeping, pace(400.0)) {
                turn.push(pages.pages[usize::from(job.page)].unwrap().tile);
            }
        }
        turn.sort_unstable_by_key(|tile| creeping.iter().position(|t| t == tile));
        assert_eq!(turn, creeping);
        // A change draws each once more.
        pages.spoil(EVERYWHERE);
        assert!(!pages.shows(&wanted));
        let mut drawn = 0;
        while pages.pages.iter().flatten().any(|p| p.stale) {
            let jobs = pages.plan(&wanted, &[], pace(400.0));
            assert!(jobs.len() <= 24);
            drawn += jobs.iter().filter(|j| j.samples == 1).count();
        }
        assert_eq!(drawn, count);
    }

    #[test]
    fn the_table_names_each_wanted_tiles_page() {
        let mut pages = filled(&choose_flat(&eye(400.0, 15.0), 512));
        // Somewhere else: the pages go to its tiles.
        let mut far = eye(150.0, 5.0);
        far.at += DVec3::new(40_000.0, 0.0, 9_000.0);
        let wanted = choose_flat(&far, 512);
        for _ in 0..80 {
            pages.plan(&wanted, &[], pace(400.0));
        }
        let table = pages.table();
        for tile in &wanted.tiles {
            let page = pages.of[tile];
            let [entry, tag_] = table[slot(tile)];
            assert_eq!((entry & 0xffff) as usize, page + 1);
            assert_eq!(entry >> 16, FADE_DONE, "faded in");
            assert_eq!(tag_, tag(tile));
            assert_eq!(pages.pages[page].unwrap().tile, *tile);
        }
        assert_eq!(pages.of.len(), pages.pages.iter().flatten().count());
    }

    #[test]
    fn only_the_tiles_over_changed_ground_are_due() {
        let wanted = choose_flat(&eye(400.0, 15.0), 512);
        let mut pages = filled(&wanted);
        let at = DVec2::new(5_000.0, 100.0);
        pages.spoil(Rect::from_center_half_size(
            at.as_vec2(),
            Vec2::splat(200.0),
        ));
        let stale: Vec<Tile> = pages
            .pages
            .iter()
            .flatten()
            .filter(|p| p.stale)
            .map(|p| p.tile)
            .collect();
        assert!((1..40).contains(&stale.len()), "{}", stale.len());
        for level in FINEST..=COARSEST {
            let under = tile_at(at, level);
            assert_eq!(stale.contains(&under), wanted.tiles.contains(&under));
        }
        // A climb makes every tile due once, and those in view stay smooth.
        while !pages.plan(&wanted, &[], pace(400.0)).is_empty() {}
        let climb = std::iter::repeat_with(|| pages.plan(&wanted, &[], pace(480.0)));
        let jobs: Vec<Job> = climb
            .take_while(|jobs| !jobs.is_empty())
            .flatten()
            .collect();
        assert_eq!(jobs.len(), wanted.tiles.len());
        let fine = jobs.iter().filter(|job| job.samples == FINE).count();
        assert_eq!(fine, wanted.seen);
    }

    #[test]
    fn ground_out_of_date_in_view_does_not_wait_for_missing_ground() {
        let all = choose_flat(&eye(400.0, 15.0), 512).tiles;
        let (old, new) = all.split_at(all.len() / 2);
        let seen = old.len() / 2;
        let mut pages = filled(&Wanted {
            tiles: old.to_vec(),
            seen: old.len(),
            step: 0,
        });
        pages.spoil(EVERYWHERE);
        // Half the pages are out of date and as many tiles are missing: they share the budget, and
        // the first quarter, in view, goes before the rest.
        let wanted = Wanted {
            tiles: all.clone(),
            seen,
            step: 0,
        };
        let jobs = pages.plan(&wanted, &[], pace(400.0));
        assert_eq!(jobs.len(), 24);
        let redrawn: Vec<usize> = (0..old.len())
            .filter(|&i| !pages.page(&old[i]).unwrap().stale)
            .collect();
        assert_eq!(redrawn.len(), 12);
        assert!(redrawn.iter().all(|&i| i < seen));
        let born = new.iter().filter(|t| pages.of.contains_key(*t)).count();
        assert_eq!(born, 12);
    }

    #[test]
    fn webgl_mobile_pace_caps_bursts_and_skips_fine_smoothing() {
        let wanted = choose_flat(&eye(400.0, 15.0), 128);
        let mut pages = Pages::new(128);
        let mobile_bare = tile_pace(400.0, 400.0, false, false, true, true);
        assert_eq!(mobile_bare.budget, WEBGL_MOBILE_BARE_BUDGET);
        assert_eq!(mobile_bare.max_budgets, WEBGL_MOBILE_MOST_BUDGETS);
        assert!(!mobile_bare.allow_fine);
        while !wanted.tiles.iter().all(|t| pages.of.contains_key(t)) {
            let jobs = pages.plan(&wanted, &[], mobile_bare);
            assert!(
                (1..=WEBGL_MOBILE_BARE_BUDGET).contains(&jobs.len()),
                "{}",
                jobs.len()
            );
            assert!(jobs.iter().all(|j| j.samples == 1));
        }
        // After filling, no FINE (4-sample) smoothing pass runs.
        for _ in 0..8 {
            assert!(pages.plan(&wanted, &[], mobile_bare).is_empty());
        }
        // Shown mobile WebGL2 caps at 1 tile/frame even under a full backlog.
        let mobile_shown = tile_pace(400.0, 400.0, false, true, true, true);
        assert_eq!(mobile_shown.budget, WEBGL_MOBILE_BUDGET);
        assert_eq!(mobile_shown.max_budgets, WEBGL_MOBILE_MOST_BUDGETS);
        assert!(!mobile_shown.allow_fine);
        pages.spoil(EVERYWHERE);
        assert_eq!(pages.plan(&wanted, &[], mobile_shown).len(), 1);

        // Desktop WebGL2 and non-WebGL keep their respective budgets and fine smoothing.
        let webgl_desktop = tile_pace(400.0, 400.0, false, true, true, false);
        assert_eq!(webgl_desktop.budget, WEBGL_BUDGET);
        assert_eq!(webgl_desktop.max_budgets, WEBGL_MOST_BUDGETS);
        assert!(webgl_desktop.allow_fine);
        let webgl_desktop_bare = tile_pace(400.0, 400.0, false, false, true, false);
        assert_eq!(webgl_desktop_bare.budget, WEBGL_BARE_BUDGET);
        let native = tile_pace(400.0, 400.0, false, true, false, false);
        assert_eq!(native.budget, BUDGET);
        assert_eq!(native.max_budgets, MOST_BUDGETS);
        assert!(native.allow_fine);
        let native_bare = tile_pace(400.0, 400.0, false, false, false, true);
        assert_eq!(native_bare.budget, BARE_BUDGET);
        assert_eq!(native_bare.max_budgets, MOST_BUDGETS);
        assert!(native_bare.allow_fine);
    }
}
