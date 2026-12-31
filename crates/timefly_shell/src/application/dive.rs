//! Whether the fly is under the water, as a nymph ([`DiveState`]), and the water round it. The
//! rules are the core's ([`timefly_core::flight::dive`]); the fly camera's systems step them and
//! everything that draws or steers differently under water reads the result here.

use bevy::math::{DVec2, DVec3};
use bevy::prelude::*;
use timefly_core::flight::dive::{Bar, Dive, Swim, bar_ahead};
use timefly_core::geo::{geo_to_latlon, render_to_geo};
use timefly_core::landmarks::channels::{Channels, Place};
use timefly_core::region::grid::RegionGrid;
use timefly_core::region::ground_feature::GroundFeature;
use timefly_core::terrain::swash::swash_swing_m;
use timefly_core::terrain::{
    GORGE_RIBBON_M, LodSettings, WaterSample, blended_height_m, blended_water,
};
use timefly_core::vegetation::bed_life::lifeless;
use timefly_core::water::{Column, Murk, Water, daylight, murk};

use super::flight::drawn_floor_m;
use super::view::{Canals, IceFloes};

/// A floe keeps the nymph this far (m) from its edge: there is no diving under sea ice.
const ICE_MARGIN_M: f64 = 4.0;
/// Floes farther than this (m) from the fly are not looked at.
const ICE_REACH_M: f64 = 60.0;
/// The nymph this near the surface (m), its altitude still reading 0 m or nearly, comes up out of the
/// water next.
const NEAR_SURFACE_M: f64 = 1.0;
/// ...and this near its lowest (m) it is there.
const AT_BED_M: f64 = 0.05;
/// The sea's surface is within this (m) of zero; a lake's is not.
const SEA_LEVEL_SLACK_M: f32 = 0.05;

/// The fly's side of the water's surface and, below it, its swimming and the water it is in.
/// Written by the fly camera's dive step alone.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct DiveState {
    pub dive: Dive,
    pub swim: Swim,
    /// Whether the fly is right on water it may dive into.
    pub on_water: bool,
    /// The water round the nymph; `None` in the air.
    pub water: Option<WaterHere>,
    /// How long (s) the nymph has been on its way to another year, behind froth.
    pub travel_s: Option<f64>,
    /// What keeps the nymph or the fly from going the way the player asks.
    pub barred: Option<Barred>,
}

/// What stops the nymph, other than the walls it sees, or keeps the fly from diving.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Barred {
    /// The water under the fly is too shallow to dive into.
    Shallow,
    /// It is deep enough between the waves, but not when they draw back.
    Ebb,
    /// A beach or a bank, where it comes up.
    Shore,
    /// A waterfall or a dam.
    Fall,
    /// Sea ice, which it never swims under.
    Ice,
}

impl DiveState {
    /// Whether the world under the water is the one drawn and swum in.
    pub fn submerged(&self) -> bool {
        self.dive.submerged()
    }

    /// Whether navigation waits: a hop and a climb to the globe are the air's, and another year
    /// waits until the fly is on one side of the surface or the other ([`DiveState::swims`]).
    pub fn holds_navigation(&self) -> bool {
        !matches!(self.dive, Dive::Dry { .. })
    }

    /// Whether the nymph swims, with no change under way that the year has to wait for.
    pub fn swims(&self) -> bool {
        matches!(self.dive, Dive::Under { .. })
    }

    /// How long (s) the froth over the view has risen: while the fly goes under, comes up, or
    /// travels to another year under the water.
    pub fn froth_s(&self) -> Option<f64> {
        match self.dive {
            Dive::GoingUnder { elapsed_s } | Dive::ComingUp { elapsed_s } => Some(elapsed_s),
            Dive::Under { .. } => self.travel_s,
            Dive::Dry { .. } => None,
        }
    }

    /// Whether the nymph is right under the surface.
    pub fn near_surface(&self) -> bool {
        self.view().is_some_and(|w| w.depth_m <= NEAR_SURFACE_M)
    }

    /// Whether the nymph is as low as it swims here.
    pub fn at_bed(&self) -> bool {
        self.view().is_some_and(|w| {
            let column = Column {
                bed_m: w.level_m - w.bed_depth_m,
                level_m: w.level_m,
            };
            w.level_m - w.depth_m <= column.floor_m() + AT_BED_M
        })
    }

    /// The water's look for whatever draws under it.
    pub fn view(&self) -> Option<WaterHere> {
        self.water.filter(|_| self.submerged())
    }
}

/// The water round the nymph.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterHere {
    pub kind: Water,
    /// Its surface (m above sea level).
    pub level_m: f64,
    /// The nymph's depth below it (m).
    pub depth_m: f64,
    /// Its bed's depth (m).
    pub bed_depth_m: f64,
    pub murk: Murk,
}

impl WaterHere {
    pub fn new(column: Column, kind: Water, y_m: f64) -> WaterHere {
        WaterHere {
            kind,
            level_m: column.level_m,
            depth_m: (column.level_m - y_m).max(0.0),
            bed_depth_m: column.depth_m(),
            murk: murk(kind, column.depth_m()),
        }
    }

    /// The daylight that reaches the nymph, over that at the surface.
    pub fn daylight(&self) -> f32 {
        daylight(self.depth_m) as f32
    }

    /// The colour the water fades to in the distance (linear RGB).
    pub fn fog_colour(&self) -> Vec3 {
        Vec3::from_array(self.murk.colour) * self.daylight()
    }
}

/// Pools of a river or a lake that are as clear as a spring, so that what lives there is seen from
/// under the water.
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct ClearPools(pub Vec<ClearPool>);

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClearPool {
    /// Its middle (region-local x and z, m).
    pub at: DVec2,
    /// It is clear this far out (m), and as murky as the water round it from twice as far.
    pub radius_m: f64,
}

impl ClearPools {
    /// How clear (0 to 1) the water at `p` is.
    pub fn share(&self, p: DVec2) -> f64 {
        let shares = self.0.iter().map(|pool| {
            let out = pool.at.distance(p) / pool.radius_m.max(1.0) - 1.0;
            let k = 1.0 - out.clamp(0.0, 1.0);
            k * k * (3.0 - 2.0 * k)
        });
        shares.fold(0.0, f64::max)
    }

    /// `water`, the water at `p`, as clear as the pools make it.
    pub fn clear(&self, water: WaterHere, p: DVec2) -> WaterHere {
        WaterHere {
            murk: water.murk.cleared(self.share(p)),
            ..water
        }
    }
}

/// How the river round the nymph runs, toward region +x and +z (m/s), as it is drawn; zero in still
/// water and in the air. It carries the nymph along.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct RiverFlow(pub Vec2);

/// The water of a region the nymph can swim in, near the fly.
pub struct Waters<'a> {
    grid: &'a RegionGrid,
    settings: LodSettings,
    floes: Vec<(DVec2, f64)>,
    canals: Option<&'a Channels>,
    /// Whether the lake here is one that nothing lives in ([`lifeless`]).
    salt: bool,
}

impl<'a> Waters<'a> {
    /// The region's water, but for the ice `floes` within reach of `near`.
    pub fn new(grid: &'a RegionGrid, floes: Option<&IceFloes>, near: DVec2) -> Waters<'a> {
        let floes = floes.map_or(&[][..], |f| &f.0);
        let spec = grid.spec;
        let dir = spec.frame().local_to_dir(near.x, near.y);
        let (lat_deg, lon_deg) = geo_to_latlon(render_to_geo(dir));
        Waters {
            grid,
            settings: LodSettings::region(),
            floes: floes
                .iter()
                .filter(|(at, radius_m)| at.distance(near) < radius_m + ICE_REACH_M)
                .copied()
                .collect(),
            canals: None,
            salt: lifeless(Water::Lake, spec.snapshot, lat_deg, lon_deg),
        }
    }

    /// With the canals the terrain only paints.
    pub fn with_canals(self, canals: Option<&'a Canals>) -> Waters<'a> {
        Waters {
            canals: canals.map(|c| &c.channels).filter(|c| !c.is_empty()),
            ..self
        }
    }

    /// The painted canal or the park's pool at or near `p` and its level (m), for whoever draws its
    /// channel; `None`
    /// far from one.
    pub fn channel(&self, p: DVec2) -> Option<(Place, f64)> {
        let place = self.canals?.at(p)?;
        Some((place, self.ground_m(p)))
    }

    /// The height (m) of the ground at `p`, or of what is painted on it.
    pub fn ground_m(&self, p: DVec2) -> f64 {
        f64::from(blended_height_m(self.grid, p.x, p.y))
    }

    /// Whether the terrain itself holds water at `p`.
    pub fn is_open(&self, p: DVec2) -> bool {
        self.sample(p).is_some()
    }

    /// Whether `p` is in a park's pool: standing water with a shore, not a canal between walls.
    fn in_pool(&self, p: DVec2) -> bool {
        self.canals.is_some_and(|c| c.pool(p).is_some())
    }

    /// The painted canal's or the pool's water at `p`: its surface is the flat ground it lies on.
    fn canal(&self, p: DVec2) -> Option<Column> {
        let depth_m = self.canals?.depth_m(p)?;
        let level_m = self.ground_m(p);
        Some(Column {
            bed_m: level_m - depth_m,
            level_m,
        })
    }

    /// Whether an ice floe keeps the nymph from `p`.
    fn iced(&self, p: DVec2) -> bool {
        self.floes
            .iter()
            .any(|(at, radius_m)| at.distance(p) < radius_m + ICE_MARGIN_M)
    }

    /// What bars the nymph at `p` from swimming along `wish`. The walls of painted canals are
    /// no way out, and drawn, so they are not told.
    pub fn barred(&self, p: DVec2, wish: DVec3) -> Option<Barred> {
        if !self.is_open(p) && !self.in_pool(p) {
            return None;
        }
        let ice = std::cell::Cell::new(false);
        let bar = bar_ahead(p, wish, |q| {
            ice.set(ice.get() || self.iced(q));
            self.swum(q)
        })?;
        match bar {
            Bar::Fall => Some(Barred::Fall),
            _ if ice.get() => Some(Barred::Ice),
            Bar::Shore => Some(Barred::Shore),
        }
    }

    fn sample(&self, p: DVec2) -> Option<WaterSample> {
        if self.iced(p) {
            return None;
        }
        Some(blended_water(self.grid, p.x, p.y))
            .filter(|w| w.ribbon_m >= 0.0 && w.thickness_m > 0.0)
    }

    /// The water at `p`, from its drawn bed to its surface; `None` on dry ground and under ice.
    pub fn column(&self, p: DVec2) -> Option<Column> {
        self.open(p).or_else(|| self.canal(p))
    }

    /// The water at `p` when the waves on the shore have drawn it down the farthest: what decides
    /// where the fly dives and the nymph swims. On a beach they bare the bed under half a metre of
    /// water, and the nymph was left under a sea that had run out (the owner's shot of
    /// 2026-12-25).
    pub fn ebbed(&self, p: DVec2) -> Option<Column> {
        let Some(column) = self.open(p) else {
            return self.canal(p);
        };
        let swing_m = swash_swing_m(self.grid, p.x, p.y, &self.sample(p)?);
        Some(Column {
            level_m: column.level_m - f64::from(swing_m),
            ..column
        })
    }

    /// The water at `p` if the nymph can swim there whatever the waves do.
    pub fn swum(&self, p: DVec2) -> Option<Column> {
        self.ebbed(p).filter(Column::swimmable)?;
        self.column(p)
    }

    /// The water at `p` if anything can live in it: not the Dead Sea's.
    pub fn living(&self, p: DVec2) -> Option<Column> {
        self.column(p).filter(|_| !self.too_salt(p))
    }

    /// Whether the water at `p` is a lake too salt for plants and animals.
    pub fn too_salt(&self, p: DVec2) -> bool {
        self.salt && self.kind(p) == Water::Lake
    }

    /// The terrain's own water at `p`.
    fn open(&self, p: DVec2) -> Option<Column> {
        let water = self.sample(p)?;
        Some(Column {
            bed_m: drawn_floor_m(self.grid, &self.settings, p.x, p.y),
            level_m: f64::from(water.level_m),
        })
        .filter(|c| c.depth_m() > 0.0)
    }

    /// How the river at `p` flows, toward region +x and +z (m/s). Zero in still water, and in the
    /// rivers whose flow was freed after the upload
    /// ([`crate::terrain::brisk::BriskRivers`] keeps the brisk ones').
    pub fn flow_mps(&self, p: DVec2) -> Vec2 {
        self.sample(p)
            .filter(in_river)
            .map_or(Vec2::ZERO, |w| Vec2::new(w.flow[0], -w.flow[1]))
    }

    /// The level of the river whose channel holds `p`; `None` elsewhere.
    pub fn river_level_m(&self, p: DVec2) -> Option<f64> {
        self.sample(p)
            .filter(in_river)
            .map(|w| f64::from(w.level_m))
    }

    /// Whether `p` lies in a canal's water dug into the ground (Venice's Grand Canal).
    fn is_dug_canal(&self, p: DVec2) -> bool {
        let (x, z) = (p.x as f32, p.y as f32);
        self.canals.is_some_and(|c| c.depth_m(p).is_some())
            && GroundFeature::gorge_water_at(self.grid.ground_features(), x, z).is_some()
    }

    /// The kind of water at `p` (the sea where there is none).
    pub fn kind(&self, p: DVec2) -> Water {
        match self.sample(p) {
            // A dug canal's own water, as the painted ones' that open into it.
            Some(_) if self.is_dug_canal(p) => Water::Canal,
            Some(w) if w.half_width_m == GORGE_RIBBON_M => Water::River {
                half_width_m: GORGE_HALF_WIDTH_M,
            },
            Some(w) if in_river(&w) => Water::River {
                half_width_m: f64::from(w.half_width_m),
            },
            Some(w) if w.level_m.abs() > SEA_LEVEL_SLACK_M => Water::Lake,
            None if self.in_pool(p) => Water::Lake,
            None if self.canal(p).is_some() => Water::Canal,
            _ => Water::Sea,
        }
    }
}

/// The running water of a gorge or a great waterfall has no width of its own ([`GORGE_RIBBON_M`]
/// says only that it is a river): it is as clear as one with half this width (m).
const GORGE_HALF_WIDTH_M: f64 = 12.0;

/// Whether `w` is a river's water. A ribbon between a gorge's and "no river" is standing water's.
fn in_river(w: &WaterSample) -> bool {
    w.ribbon_m <= GORGE_RIBBON_M
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pool_is_clear_within_its_radius_and_the_river_murky_from_twice_as_far() {
        let pools = ClearPools(vec![ClearPool {
            at: DVec2::new(10.0, 0.0),
            radius_m: 20.0,
        }]);
        let share = |x: f64| pools.share(DVec2::new(x, 0.0));
        assert_eq!([share(10.0), share(29.0)], [1.0, 1.0]);
        assert!(share(35.0) > share(45.0) && share(45.0) > 0.0);
        assert_eq!(share(51.0), 0.0);
        assert_eq!(ClearPools::default().share(DVec2::ZERO), 0.0);
    }

    /// The rivers at the great waterfalls have no width of their own, and the nymph took them for
    /// still lakes (the owner's shot under Kegon Falls, 2026-12-30).
    #[test]
    fn the_water_at_a_waterfall_is_a_river_and_runs() {
        use timefly_core::deep_time::YearsBp;
        use timefly_core::geo::RenderDir;
        use timefly_core::region::falls_ground::test_falls;
        use timefly_core::region::grid::{Field, RegionSpec};
        use timefly_core::region::{APRON_SIZE_M, REGION_SIZE_M};

        let field = |size_m| Field::dry(9, size_m, vec![100.0; 81], vec![[0; 4]; 81]);
        let mut inner = field(REGION_SIZE_M);
        inner.set_falls(test_falls(0.0, 0.0));
        let grid = RegionGrid {
            spec: RegionSpec {
                inner_res: 9,
                apron_res: 9,
                ..RegionSpec::new(RenderDir(DVec3::Y), YearsBp(0.0), 1)
            },
            inner,
            apron: field(APRON_SIZE_M),
            boulders: Vec::new(),
        };
        let waters = Waters::new(&grid, None, DVec2::ZERO);
        let spots = (-40..=40)
            .flat_map(|i| (-40..=40).map(move |j| 5.0 * DVec2::new(f64::from(i), f64::from(j))));
        let wet: Vec<_> = spots.filter(|&p| waters.is_open(p)).collect();
        let rivers = wet.iter().filter(|&&p| waters.flow_mps(p) != Vec2::ZERO);
        let mut seen = 0;
        for &p in rivers {
            let clear = Water::River {
                half_width_m: GORGE_HALF_WIDTH_M,
            };
            assert_eq!(waters.kind(p), clear, "{p}");
            assert!(waters.river_level_m(p).is_some(), "{p}");
            // It runs the way the shader draws it: region +z is south.
            let drawn = grid.inner.falls().water(p.x as f32, p.y as f32).unwrap();
            assert_eq!(waters.flow_mps(p).to_array(), drawn.flow, "{p}");
            seen += 1;
        }
        assert!(seen > 20, "{seen} of {}", wet.len());
    }
}
