// The region ground's paint (M2 design §6.4): what the ground looks like before the light, drawn
// into square tiles of texels (terrain/ground_tiles.rs) that ground.wesl reads for each pixel of
// the drawn ground. A texel is painted as a pixel of its size at its place would be, so the
// paint's cost goes by the new ground in view and not by the pixels.
//
// The paint (painterly naturalism, spec §9):
// - colour: the palette (binding 105) of the four surrounding surface-code texels, blended in
//   colour space; canopy over ground in brushy patches; rock on slopes; snow from the ice byte
//   and the snowline; green-grey microbial mats on Barren-era shores; in deserts, sand seas of
//   creeping transverse dunes (their slope tilts the shading normal) and stony plain with gravel
//   patches and mottling elsewhere; a few percent of value and hue jitter. The sand-sea mask, the
//   dune warp, the stony plain and the band warp are keyed to the planet-fixed position; the
//   dune crests use planet-fixed longitude and latitude phases in each wind belt. The brush is noise.wesl
//   at 400 m, 60 m and 9 m world scales, each faded out as it shrinks below a couple of pixels.
// - river banks in dry land (M4 Task 3): ground and canopy tinted toward the era's
//   TemperateBroadleaf canopy green by 0.8 x the ecology field's riparian byte (bindings 107 and
//   108), read bilinearly at the pixel's own position (not through the class warp, so the band
//   stays on its river); the strata and rock bands fade out by the same byte, and the desert
//   overlays are gone where it reaches RIPARIAN_DESERT_GONE.
// - close up (M4 Task 5): the shading normal tilts by the detail relief's own analytic gradient
//   (terrain_cdlod.wesl), read at the texel's whole finest cells and fraction, never from its
//   position in metres. The paint reads the terrain's own height, without the relief, so the
//   relief never moves a beach, a desert's edge or the snowline. Within a
//   couple of metres per pixel, `close_range` adds litter and soil under canopy, grain on sand
//   and speckle on rock (mean-preserving, `timefly_core::terrain::detail::close_range_tint`),
//   and darkens the canopy floor in forest.
// - generated detail (M5 Task 12a): `paint` weighs soil, grass, moss, sand, gravel and rock as it
//   layers its colours; ground.wesl lays the heaviest two's textures over the paint close up.
// - land use (M5 Task 9): the fields' land-use bytes (binding 112, both fields side by side)
//   lay out parcels: a parcel is cropland, pasture or left as it was by its hash against the
//   cropland and pasture shares, so the shares set how much of the ground is farmed. Farmed
//   parcels lose the painted canopy, as they lose their trees, and wild ones keep enough that
//   the canopy is thinned by the clearing share overall. Cropland is tilled
//   soil, young crops or ripe crops in rows; pasture is short grass. Unknown land use (255)
//   changes nothing. Built-over ground (the built share: a recorded city's footprint, or
//   HYDE's modern towns) is painted as a roofscape (`town_at`): blocks of houses between lanes,
//   main streets between quarters, fading to their mean colour from afar.

import package::terrain_cdlod::{
    BANK_SLOPE, FallsAt, FieldWater, SIDES, TAP_RIBBON_NONE_M, TerrainLook, TerrainParams,
    across_span_m, bank_rise, beside_gorge_water, blend_fields, cell_octave_noise,
    detail_coarse_weight, detail_relief_gradient, falls_at, field_spot, field_uv, ground_feature,
    inner_field_water, last_feature, normal_between, normal_step_with, origin_cells, origin_local,
    strata_datum, strata_rock, strata_terrace, strata_wander, strata_wander_gradient,
    strata_weight, strata_zone, surveyed_land_at, surveyed_roof_cell, surveyed_shares,
    surveyed_streets, texel_step, to_local,
    vertex_ecology,
};
import package::terrain_table::{patch_cell, terrain_params, terrain_patch};
@if(TABLE_TEXTURES)
import package::table::table_word;
import package::noise::{fade, gradient_noise2, gradient_noise3, hash3, GRADIENTS, NOISE_SCALE};
import package::planet::planet_position_m;
import package::snowline::{snowline_m, snowline_raise_from_byte};
import bevy_pbr::render::mesh_view_bindings::globals;

@group(constants::MATERIAL_BIND_GROUP) @binding(101) var inner_height: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var apron_height: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var inner_surface: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var apron_surface: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var palette: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var<uniform> look: TerrainLook;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var inner_ecology: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var apron_ecology: texture_2d<f32>;
// Word 0: the lattice's width; then its cells.
@if(!TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(109)
var<storage, read> coarse_paint_noise: array<u32>;

fn coarse_noise(word: u32) -> u32 {
    return coarse_paint_noise[word];
}
}
@if(TABLE_TEXTURES) {
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var coarse_paint_noise: texture_2d<u32>;

fn coarse_noise(word: u32) -> u32 {
    return table_word(coarse_paint_noise, word);
}
}
// Both fields' land use (M5 Task 9, `landuse_image`): the inner field from column 0, the
// apron's from column inner.res; `[cropland, pasture, built, clearing]` in 1/254, 255 unknown.
@group(constants::MATERIAL_BIND_GROUP) @binding(112) var landuse: texture_2d<f32>;
// The inner field's water (`inner_water_image`, the water's own binding 101), for the wet bank;
// a 1×1 stand-in while a replace swaps the water (`wet_bank_at` then paints none).
@group(constants::MATERIAL_BIND_GROUP) @binding(113) var inner_water: texture_2d<u32>;

// The tiles to paint (`ground_tiles.rs`).
struct Job {
    // The page's first texel, from the root's corner in the level's texels.
    origin: vec2<i32>,
    // A texel is 2^level finest cells.
    level: i32,
    // The page, and over 16 bits the samples a texel: 1, or 4 to smooth the paint's hard edges.
    page: u32,
}
struct Jobs {
    // x: the levels a pixel reads finer than its size; y: a pixel's side at a metre; z: the
    // camera's height above the ground (m); w: that times the stretch (`Pace::reach`).
    lens: vec4<f32>,
    // pages::MOST_JOBS.
    list: array<Job, 96>,
}
@group(0) @binding(90) var<uniform> jobs: Jobs;

const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);

@if(!TABLE_TEXTURES)
fn ones(bits: u32) -> u32 {
    return countOneBits(bits);
}

// WebGL2 has no countOneBits.
@if(TABLE_TEXTURES)
fn ones(bits: u32) -> u32 {
    var n = bits - ((bits >> 1u) & 0x55555555u);
    n = (n & 0x33333333u) + ((n >> 2u) & 0x33333333u);
    return (((n + (n >> 4u)) & 0x0f0f0f0fu) * 0x01010101u) >> 24u;
}

// Linear colours.
const SNOW: vec3<f32> = vec3<f32>(0.80, 0.84, 0.90);
// Bare glacier ice, weathered and where it is clean; the dark of a crevasse; the stones on it. A
// crevasse opens about every this many metres of fall.
const GLACIER_ICE: vec3<f32> = vec3<f32>(0.50, 0.57, 0.62);
const GLACIER_BLUE: vec3<f32> = vec3<f32>(0.46, 0.66, 0.77);
const CREVASSE: vec3<f32> = vec3<f32>(0.10, 0.24, 0.34);
const MORAINE: vec3<f32> = vec3<f32>(0.25, 0.235, 0.22);
const CREVASSE_FALL_M: f32 = 6.0;
// The meltwater on a glacier, and about how far apart its channels wind.
const MELTWATER: vec3<f32> = vec3<f32>(0.14, 0.36, 0.48);
const MELT_CHANNEL_M: f32 = 34.0;
const GLACIER_ROUGHNESS: f32 = 0.55;
const MICROBIAL_MAT: vec3<f32> = vec3<f32>(0.16, 0.19, 0.13);
const BEACH_SAND: vec3<f32> = vec3<f32>(0.46, 0.38, 0.24);
// A shingle beach's pebbles, and the wrack and weed that darken rock and stones the tide wets:
// how far, and the heights (m above the sea) between which that dries out.
const SHINGLE: vec3<f32> = vec3<f32>(0.31, 0.285, 0.245);
const TIDE_DARK: f32 = 0.5;
const TIDE_TOP_M: vec2<f32> = vec2<f32>(0.3, 1.1);
// Bare rock the waves keep clean.
const WASHED_ROCK: vec3<f32> = vec3<f32>(0.34, 0.335, 0.33);
// How far the joints between its blocks darken it.
const JOINT_DARK: f32 = 0.45;
// The heights (m) over which a shore's bare rock gives out, moved by the brush noise.
const LEDGE_TOP_M: vec2<f32> = vec2<f32>(5.0, 13.0);
// And where a town stands on it.
const LEDGE_TOWN_M: vec2<f32> = vec2<f32>(3.0, 7.0);
// Metres per degree of latitude.
const METRES_PER_DEGREE: f32 = 111195.0;
// BiomeClass::TemperateBroadleaf, whose canopy colour is the riparian green.
const RIPARIAN_BIOME: u32 = 6u;
// How far the riparian byte tints ground and canopy toward that green.
const RIPARIAN_TINT: f32 = 0.8;
// The desert (sand sea and stony plain) is gone from a river's bank where the riparian byte
// reaches this weight, and fades in over the band's outer reaches below it. Painted over the
// green by (1 - riparian) alone, a sand sea kept dunes to the water's edge: its sand covers the
// green outright where the stony plain's gravel only tints it, so a bank on an erg read as bare
// beside a green one on the plain (Ganweriwala's Hakra, the owner's playtest of 2026-12-04).
const RIPARIAN_DESERT_GONE: f32 = 0.4;
// A sand sea gives way to stony plain on farmed and built land: the erg's share fades over this
// range of cropland plus built share (HYDE, or a settlement's clearing). Ploughland and towns
// don't stand on moving dunes, and the sea hid the fields (`farmable`) outright: Baghdad's west
// bank in 1200, cropland 0.28 on both banks of the Tigris, drew the Round City on bare dunes
// (medieval-stops renders, 2026-12-21). Grazing is left out: HYDE's rangeland covers the deserts.
const FARMED_ERG_GONE: vec2<f32> = vec2<f32>(0.05, 0.3);
// A river's gallery strip (`timefly_core::vegetation::params::GALLERY_REACH_M`): all gallery
// within GALLERY_REACH_M.x (m) of the water's edge, none past GALLERY_REACH_M.y, both farther by
// GALLERY_REACH_PER_HALF_WIDTH times the river's half-width (at most GALLERY_HALF_WIDTH_CAP_M), and
// both nearer toward a creek's head (scaled by its half-width's share of GALLERY_FULL_HALF_WIDTH_M,
// at least GALLERY_HEAD_SHARE). No field is laid on it and the clearing leaves its wood (as the
// plants keep their trees there), its canopy thickens by 1 + GALLERY_GAIN times it (the plants'
// RIPARIAN_GAIN, which they take there in every climate) and covers at least GALLERY_COVER times
// it (the plants' GALLERY_TREE_PER_HA: a riverside wood however open the land beyond), and it
// takes the riparian green by GALLERY_TINT on its trees (the gallery's own trees wear that green,
// `vegetation::mix::GALLERY_BIOME`), GALLERY_GROUND_TINT on its grass: poplars and willows along
// a creek through fields or steppe, a dark wood along a savanna stream. Iceland's rivers have none
// (`look.sky_horizon.w`, `timefly_core::vegetation::iceland`).
const GALLERY_REACH_M = vec2<f32>(15.0, 35.0);
const GALLERY_REACH_PER_HALF_WIDTH: f32 = 1.0;
const GALLERY_HALF_WIDTH_CAP_M: f32 = 100.0;
const GALLERY_FULL_HALF_WIDTH_M: f32 = 3.0;
const GALLERY_HEAD_SHARE: f32 = 0.25;
const GALLERY_GAIN: f32 = 2.0;
const GALLERY_TINT: f32 = 1.0;
const GALLERY_COVER: f32 = 0.8;
const GALLERY_GROUND_TINT: f32 = 0.3;
// Nor is a crop laid within FIELD_BANK_BUFFER_M past the strip's outer edge
// (`timefly_core::vegetation::params::FIELD_BANK_BUFFER_M`): there a crop parcel turns to grass,
// cut sharp over the pixel, a grassy headland between the bank's green and the crop instead of the
// crop fading across the strip (the green bled into it, the owner's Madagascar shot 2026-12-17).
const FIELD_BANK_BUFFER_M: f32 = 20.0;
// Mangroves (the ecology field's byte 1, high nibble: `timefly_core::vegetation::mangroves`):
// where the map holds them, the canopy takes BiomeClass::TropicalRainforest's dark green (the
// colour of the mangrove trees' leaves, `place::decide_cell`), closes to MANGROVE_COVER, and
// stands on tidal mud instead of the biome's ground, sand or beach.
const MANGROVE_BIOME: u32 = 0u;
const MANGROVE_COVER: f32 = 0.95;
// The map's cover at which a stand starts and closes (`mangroves::MANGROVE_STAND`).
const MANGROVE_STAND: vec2<f32> = vec2<f32>(0.1, 0.5);
const MANGROVE_MUD: vec3<f32> = vec3<f32>(0.075, 0.068, 0.052);
// The forest map's kind of trees (the forest field: `timefly_core::vegetation::forests`, packed a
// byte a texel after the land use and volcanic bytes in binding 112, `landuse_image`): where it
// knows the kind, the canopy turns toward BiomeClass::Boreal's conifer green as the map's
// needleleaved share passes the share the biome's own trees hold (OWN_NEEDLE, the Modern tree
// tables'), and toward the broadleaf green (RIPARIAN_BIOME's) as it falls below it,
// FOREST_KIND_TINT of the way; deciduous broadleaf trees lighten it by up to DECIDUOUS_LIGHT
// (their summer leaves), and the larch share (deciduous needleleaved trees: the deciduous share
// past the broadleaved, `forests::Forest::larch`) turns it to LARCH_LINEAR, their soft needles
// (the plants' `PLANT_LARCH_LINEAR`).
//
// Where the map holds its stop's tree cover (1991 and Present), a biome whose own canopy is
// thinner than the map's closed share (cover over FOREST_CLOSED_COVER, `forests::CLOSED_COVER`)
// takes the map's: a savanna's woodland, Rondônia's forest in a dry-season climate. The canopy
// it gains is the map's kind of forest's green: TropicalRainforest's for evergreen broadleaf,
// the broadleaf green for deciduous, the conifers' for needles. Forest biomes (canopy cover past
// FOREST_RAISE_COVER) keep theirs, which the land use's clearing thins to the map instead.
// Mirrored by `crate::terrain::material::mapped_canopy`.
const CONIFER_BIOME: u32 = 8u;
const FOREST_KIND_TINT: f32 = 0.8;
const DECIDUOUS_LIGHT: f32 = 0.12;
const LARCH_LINEAR: vec3<f32> = vec3<f32>(0.125, 0.23, 0.055);
const FOREST_CLOSED_COVER: f32 = 0.6;
const FOREST_RAISE_COVER = vec2<f32>(0.75, 0.85);
// Ground the land use cleared but did not farm (its clearing past its farmed and built shares:
// the forest map's open ground in a forest biome, the old clearing under HYDE's floor) is
// meadow where the land grows wood, as a settlement's clearing is, not bare forest floor.
const MEADOW_GREEN: f32 = 0.6;
const OWN_NEEDLE: array<f32, 12> = array<f32, 12>(
    0.0, 0.0, 0.0, 0.6, 0.3, 0.4, 0.15, 0.75, 0.85, 0.0, 0.0, 1.0
);

// Land use (M5 Task 9). Parcels are PARCEL_M (long by short side, m) scaled independently on each axis per
// block, in blocks of PARCEL_BLOCK_M turned by a hashed angle, so fields meet at angles. The
// blocks' edges wander by BLOCK_WARP_M over BLOCK_WARP_SCALE_M, as lanes do, and a track
// TRACK_M wide runs along them. Rows run along a parcel every CROP_ROW_M. Linear colours: tilled
// soil, young and ripe crops, pasture, the track. The layout is written twice: here and in
// `timefly_core::landuse::parcels`, whose `farmed` keeps the trees off farmed parcels.
const PARCEL_M = vec2<f32>(95.0, 56.0);
// Upper bound on a full parcel diagonal (parcels::MAX_PARCEL_DIAGONAL_M).
const MAX_PARCEL_DIAGONAL_M: f32 = 152.0;
// A wild parcel within this far (m) of a village's outline is grazed: pasture, no wood
// (`settlement::params::TOWN_PARCEL_MARGIN_M`).
const TOWN_PARCEL_MARGIN_M: f32 = 30.0;
const PARCEL_BLOCK_M: f32 = 700.0;
const BLOCK_WARP_M: f32 = 110.0;
const BLOCK_WARP_SCALE_M: f32 = 1900.0;
const TRACK_M: f32 = 3.0;
// How far past a village's field track's verges the painted fields fade back in (m).
const TRACK_VERGE_FADE_M: f32 = 2.0;
// A wood's grassy margin beside a field: its mean depth (m), and how far along the edge its
// line wanders before it turns back (m).
const WOOD_EDGE_M: f32 = 12.0;
const WOOD_EDGE_SCALE_M: f32 = 30.0;
// The canopy cover over which the margin fades in: none in open country, all of it in woodland.
const WOOD_MARGIN_COVER = vec2<f32>(0.1, 0.4);
// The share of a nominal parcel within the margin's mean depth (plus its fade) of an edge
// (`parcels::wood_margin_share` at a farmed share of 1).
const WOOD_MARGIN_NEAR_EDGE: f32 = 0.2145;
const CROP_ROW_M: f32 = 4.0;
const TILLED_SOIL: vec3<f32> = vec3<f32>(0.21, 0.14, 0.085);
const YOUNG_CROP: vec3<f32> = vec3<f32>(0.13, 0.21, 0.06);
const RIPE_CROP: vec3<f32> = vec3<f32>(0.34, 0.28, 0.12);
// Fields in flower, as they look from above: the blooms with some leaf showing between them. A
// bulb field has a band of each colour (`tulip_colour` in `landuse/crops.rs`).
const FLOWER_FIELDS: u32 = 8u;
const FLOWER_SUNFLOWER: f32 = 3.0;
const FLOWER_TULIP: f32 = 4.0;
const FLOWER_ROSE: f32 = 5.0;
const FLOWER_RAPESEED: f32 = 6.0;
const FLOWER_LAVENDER: f32 = 7.0;
const FLOWER_POPPY: f32 = 8.0;
const FLOWER_ORCHARD: f32 = 9.0;
const SEED_CROP: u32 = 0xa7cc91u;
const SEED_TULIP: u32 = 0x7a11b5u;
const TULIP_BAND_M: f32 = 16.0;
const TULIP_COLOURS: u32 = 6u;
const SUNFLOWERS: vec3<f32> = vec3<f32>(0.62, 0.42, 0.03);
const ROSES: vec3<f32> = vec3<f32>(0.44, 0.17, 0.2);
const RAPESEED: vec3<f32> = vec3<f32>(0.68, 0.6, 0.02);
// Ripe wheat run over with poppies: thicker in some places than others, `POPPY_PATCH_M` across.
const POPPIES: vec3<f32> = vec3<f32>(0.56, 0.06, 0.025);
const POPPY_SHARE: f32 = 0.6;
const POPPY_PATCH_M: f32 = 30.0;
// Lavender's rows and the stony ground between them, `LAVENDER_ROW_M` from row to row
// (`crops::LAVENDER_ROW_M`).
const LAVENDER: vec3<f32> = vec3<f32>(0.17, 0.075, 0.56);
const LAVENDER_LANE: vec3<f32> = vec3<f32>(0.17, 0.14, 0.1);
// An orchard's trees, `ORCHARD_ROW_M` apart along and across the rows (`orchards::ROW_M`), over
// mown grass: how far a crown reaches, and the share of the ground the crowns hide as they are
// seen from the air, standing up.
const ORCHARD_ROW_M: f32 = 6.0;
const ORCHARD_CROWN_M: f32 = 2.1;
const ORCHARD_SHARE: f32 = 0.5;
const ORCHARD_GRASS: vec3<f32> = vec3<f32>(0.12, 0.16, 0.05);
const LAVENDER_ROW_M: f32 = 1.6;
const LAVENDER_ROW_SHARE: f32 = 0.75;
const TULIPS = array<vec3<f32>, 6>(
    vec3<f32>(0.52, 0.03, 0.03),
    vec3<f32>(0.68, 0.46, 0.04),
    vec3<f32>(0.58, 0.17, 0.28),
    vec3<f32>(0.56, 0.55, 0.44),
    vec3<f32>(0.17, 0.05, 0.2),
    vec3<f32>(0.62, 0.17, 0.03),
);
const TULIPS_MEAN: vec3<f32> = vec3<f32>(0.522, 0.238, 0.17);
const PASTURE: vec3<f32> = vec3<f32>(0.18, 0.23, 0.085);
const TRACK: vec3<f32> = vec3<f32>(0.25, 0.21, 0.15);
// A city's roofscape seen from above (city fabric, far band): fired tile, slate or grey tile,
// and brown thatch or shingle, by each house's hash; the streets between them packed earth or
// worn stone.
const ROOF_TILE: vec3<f32> = vec3<f32>(0.30, 0.13, 0.08);
const ROOF_SLATE: vec3<f32> = vec3<f32>(0.17, 0.17, 0.19);
const ROOF_BROWN: vec3<f32> = vec3<f32>(0.23, 0.17, 0.11);
const STREET: vec3<f32> = vec3<f32>(0.31, 0.29, 0.25);
// A present-day city's roofscape (`look.plants.w`, where the region's towns build in the metro
// style from 1970): flat roofs of gravel, membrane and tar, and the asphalt between them, the
// tones of the metro kit's block tops (`settlement.wesl` `city_roofs`: its dark grey roofs and
// CITY_YARD), so the far paint and the block boxes beside it read as one city from the air.
const METRO_ROOF_GRAVEL: vec3<f32> = vec3<f32>(0.120, 0.090, 0.065);
const METRO_ROOF_LIGHT: vec3<f32> = vec3<f32>(0.155, 0.119, 0.077);
const METRO_ROOF_TAR: vec3<f32> = vec3<f32>(0.077, 0.067, 0.056);
// The streets are grey asphalt and the yards mown lawn: a brown street and an olive yard read
// as scrub between the houses of a garden suburb (Houston, Atlanta, London renders, 2026-12-16).
const METRO_STREET: vec3<f32> = vec3<f32>(0.105, 0.102, 0.098);
const METRO_YARD: vec3<f32> = vec3<f32>(0.11, 0.19, 0.055);
// How far a street's colour shows over the roofs at full width.
const TOWN_STREET_STRENGTH: f32 = 0.75;
// The yards and gardens behind the houses, down the middle of a block.
const YARD: vec3<f32> = vec3<f32>(0.17, 0.19, 0.09);
const TOWN_YARD_M: f32 = 6.0;
// A street block's long and short sides (m), the streets' width and a house's frontage (m), and
// the districts (m) whose blocks share a heading.
const TOWN_BLOCK_M: vec2<f32> = vec2<f32>(90.0, 56.0);
const TOWN_STREET_M: f32 = 6.0;
const TOWN_HOUSE_M: f32 = 8.0;
// How far (m) a city's outline wanders from its footprint's cells, on a 1,100 m noise and a
// 300 m one (the land-use lookup above `town_at`). The finer one is cell-sized, with half a
// cell's swing, so a 300 m step loses its corners; together they rarely pass the texel the
// bilinear read reaches out to, where the outline would clip straight.
const TOWN_EDGE_WARP_M: vec2<f32> = vec2<f32>(280.0, 150.0);
// A town of the past (not the present-day palette, `look.plants.w`, nor a garden-suburb region,
// `look.sun.w`): its footprint's cells are 100 m, its houses stand on every one, and its paint
// ended 100-150 m past the last of them on top of a wander of up to 430 m, painted streets with
// no houses round Granada, Timbuktu and Chan Chan (medieval-stops renders, 2026-12-21; Tony chose
// to tighten). Its outline wanders by this share of TOWN_EDGE_WARP_M, and its built share fades
// out over this range (x, y) of the blurred share, where the bilinear read of a texel's cover
// crosses the cells' edge (about 0.5), so the paint ends within about 60 m of the houses.
const PAST_TOWN_WARP_SHARE: f32 = 0.35;
const PAST_TOWN_EDGE: vec2<f32> = vec2<f32>(0.3, 0.55);
// How far the streets wander (m), on the same two noises: districts bend, blocks shift.
const TOWN_STREET_WARP_M: vec2<f32> = vec2<f32>(140.0, 35.0);
const TOWN_DISTRICT_M: f32 = 650.0;
// The main streets along the districts' edges (m).
const TOWN_MAIN_STREET_M: f32 = 14.0;
// The built share at which the roofscape begins and is whole.
// Horizontal reach of the OHM solid chunks (settlement::survey).
const SURVEY_MESH_M: f32 = 3200.0;
const SURVEY_CHUNK_M: f32 = 400.0;
// The distance (m) over which a pooled skyline piece's roof is painted under it: nearer, the
// entity pool always holds the piece itself.
const POOLED_ROOF_FADE_M: vec2<f32> = vec2<f32>(500.0, 900.0);
const TOWN_BUILT: vec2<f32> = vec2<f32>(0.18, 0.5);
// A mapped roof cell's paved flag (`mapped_roofs::PAVED`).
const MAPPED_PAVED: u32 = 0x40000000u;
// Near the camera a city district's own houses stand (city fabric, near band) and the paint
// lays its streets instead of roofs, giving way to the roofscape over this range (m) from the
// camera (`settlement::tiles::PAVED_RANGE_M` sends the districts a little past it).
const TOWN_NEAR_M: vec2<f32> = vec2<f32>(1100.0, 1600.0);
// A ringed temple city's plan (`temple_town::city_ring_blocks`, which lays its houses): the
// temple's court, the car streets round it two house depths apart, the four axial streets out
// from its gates and the cross lanes along each ring. Kept equal to the Rust constants (a test
// checks), so the painted streets run where the houses leave them.
const RING_COURT_HALF_M: f32 = 120.0;
const RING_CAR_STREET_M: f32 = 9.0;
const RING_HOUSE_DEPTH_M: f32 = 15.0;
const RING_HOUSE_M: f32 = 7.5;
const RING_AXIAL_STREET_M: f32 = 10.0;
const RING_BLOCK_M: f32 = 120.0;
const RING_CROSS_LANE_M: f32 = 5.0;
// The temple court's paving and sand.
const RING_COURT: vec3<f32> = vec3<f32>(0.44, 0.40, 0.33);
// A bazaar street's colonnades (`temple_town::colonnades`, which lays them): each pavilion's
// length and depth, the gap between neighbours, the first one's distance from the gateway, and
// the clear ground the houses leave beside them. Kept equal to the Rust constants (a test
// checks), so the painted roofs lie under the pavilions.
const BAZAAR_BAY_M: f32 = 24.0;
const BAZAAR_DEPTH_M: f32 = 8.0;
const BAZAAR_GAP_M: f32 = 3.0;
const BAZAAR_START_M: f32 = 12.0;
const BAZAAR_CLEAR_M: f32 = 3.0;
// The bazaar street's beaten granite dust and the pavilions' flat granite roofs.
const BAZAAR_STREET: vec3<f32> = vec3<f32>(0.52, 0.47, 0.39);
const BAZAAR_ROOF: vec3<f32> = vec3<f32>(0.64, 0.60, 0.53);
// The streets' surfaces (`fabric::Surface`): packed earth, cobbles, setts, Roman stone,
// macadam, lime plaster; and the size (m) of each one's stones.
const SURFACE_EARTH: vec3<f32> = vec3<f32>(0.33, 0.27, 0.19);
const SURFACE_COBBLES: vec3<f32> = vec3<f32>(0.34, 0.32, 0.29);
const SURFACE_SETTS: vec3<f32> = vec3<f32>(0.37, 0.36, 0.35);
const SURFACE_STONE: vec3<f32> = vec3<f32>(0.24, 0.24, 0.25);
const SURFACE_MACADAM: vec3<f32> = vec3<f32>(0.27, 0.27, 0.26);
const SURFACE_PLASTER: vec3<f32> = vec3<f32>(0.66, 0.62, 0.55);
// A green street (`Surface::Greenway`): pale concrete paving with planting beds in it
// (Barcelona's superblocks and green axes).
const SURFACE_GREENWAY: vec3<f32> = vec3<f32>(0.56, 0.54, 0.50);
// A city core's plaza (`Surface::Plaza`): stone slabs in a warm mid grey, a few planting beds.
// Pale paving read as snow over Atlanta's Gulch from the air: the Greenway's (round 2) and
// then 0.40 (round 3), so a shade darker than the setts.
const SURFACE_PLAZA: vec3<f32> = vec3<f32>(0.30, 0.28, 0.25);
const PLAZA_SLAB_M: f32 = 1.2;
const PLAZA_BEDS: f32 = 0.12;
const SURFACE_PLANTING: vec3<f32> = vec3<f32>(0.20, 0.28, 0.12);
// The planting beds' scale (m), the noise band of their edges, and about the share of the
// street they cover (the colour they blend to once the pixel outgrows them).
const PLANTING_SCALE_M: f32 = 9.0;
const PLANTING_EDGE: vec2<f32> = vec2<f32>(0.08, 0.2);
const PLANTING_SHARE: f32 = 0.3;
// The paved-rect code bit laying a rect over its district (`fabric::STREET_OVER`).
const STREET_OVER: u32 = 65536u;
// A playground's park (`settlement::playgrounds`): the lawn, a shade lighter and darker in
// patches, and the pale path along its edge (m wide); the play area's sand and gravel, its
// rubber safety surface (`playgrounds::TONES` tones, from the code's bits at
// `playgrounds::TONE_SHIFT`), and the kerb round it (m wide).
const PARK_LAWN: vec3<f32> = vec3<f32>(0.20, 0.33, 0.11);
const PARK_LAWN_PALE: vec3<f32> = vec3<f32>(0.30, 0.40, 0.16);
const PARK_PATH: vec3<f32> = vec3<f32>(0.52, 0.49, 0.43);
const PARK_PATH_M: f32 = 1.6;
const PLAY_SAND: vec3<f32> = vec3<f32>(0.62, 0.55, 0.40);
// A suburb's civic lots' grounds (`settlement::city::civic`): a car park's asphalt and the
// pale line of its kerb; a playing field's turf, mown in rounds of its width, and the white
// line round it this far (m) in from its surround; a forecourt's or school yard's concrete.
// The asphalt is set so that it looks like a street's (`Road::colour`, a mesh, which draws lighter than
// this paint at one albedo): at the streets' own a lot was a black slab with a lane across it (Miller
// Field, Staten Island, 2026-12-27).
const LOT_ASPHALT: vec3<f32> = vec3<f32>(0.160, 0.157, 0.135);
const LOT_KERB: vec3<f32> = vec3<f32>(0.42, 0.41, 0.38);
const LOT_KERB_M: f32 = 0.4;
const PITCH_TURF: vec3<f32> = vec3<f32>(0.17, 0.31, 0.09);
const PITCH_TURF_PALE: vec3<f32> = vec3<f32>(0.23, 0.38, 0.12);
const PITCH_MOWN_M: f32 = 7.0;
const PITCH_LINE: vec3<f32> = vec3<f32>(0.75, 0.76, 0.72);
const PITCH_LINE_IN_M: f32 = 3.0;
const PITCH_LINE_M: f32 = 0.15;
// A ball field (`civic::BALL_FIELD` and the bits above it, on a pitch): the infield's clay and the
// mound's paler clay, and the rules' measures (m): the bases' 90 feet, the pitcher's rubber's 60 feet
// 6 inches along the diagonal (as its two sides), the clay's 95 feet from the rubber, 13 feet round
// the plate and each base, the mound's 9, the clay beside the base lines outside and in; a youth
// field's share of them; and home plate's distance in from its corner of the rect, full size and
// youth.
const BALL_FIELD: u32 = 131072u;
const BALL_FAR_END: u32 = 262144u;
const BALL_RIGHT: u32 = 524288u;
const BALL_FULL_SIZE: u32 = 1048576u;
const BALL_CLAY: vec3<f32> = vec3<f32>(0.45, 0.24, 0.12);
const BALL_MOUND: vec3<f32> = vec3<f32>(0.62, 0.40, 0.24);
const BALL_BASE_M: f32 = 27.43;
const BALL_RUBBER_M: f32 = 13.04;
const BALL_INFIELD_M: f32 = 28.96;
const BALL_ROUND_M: f32 = 3.96;
const BALL_MOUND_M: f32 = 2.74;
const BALL_FOUL_CLAY_M: f32 = 1.4;
const BALL_PATH_M: f32 = 0.9;
const BALL_YOUTH: f32 = 0.667;
const BALL_HOME_IN_M: vec2<f32> = vec2<f32>(6.0, 3.5);
// Soccer and cricket fields (`civic::SPORT_FIELD` and the bits above it, on a pitch; courts use the
// same bits for their looks): their lines' width and the touchlines' distance in from the rect (m);
// a wicket's direction, in 1/256 of a half turn; the least half width (m) of a cricket ground with a
// boundary, not a strip alone, and of one with the inner ring; the strip's rolled clay and the
// closer-mown square round it.
const SPORT_FIELD: u32 = 4194304u;
const SPORT_CRICKET: u32 = 8388608u;
const WICKET_SHIFT: u32 = 24u;
const FIELD_LINE_M: f32 = 0.12;
const FIELD_LINE_IN_M: f32 = 0.3;
const CRICKET_OVAL_M: f32 = 16.0;
const CRICKET_RING_M: f32 = 55.0;
const CRICKET_STRIP: vec3<f32> = vec3<f32>(0.50, 0.42, 0.25);
const CRICKET_SQUARE: vec3<f32> = vec3<f32>(0.29, 0.42, 0.15);
const LOT_CONCRETE: vec3<f32> = vec3<f32>(0.44, 0.43, 0.40);
// Courts (`city::courts`: `COURT` and the bits round it, on concrete): a full-size court's length and
// width (m) by its layout (`Layout::standard_m`), and the colours inside its lines and round them
// by its look (`Look`).
const COURT: u32 = 2097152u;
const COURT_LAYOUT_SHIFT: u32 = 17u;
const COURT_LOOK_SHIFT: u32 = 22u;
const COURT_ACROSS_SHIFT: u32 = 25u;
const COURT_ALONG_SHIFT: u32 = 29u;
const COURT_LINE_M: f32 = 0.07;
const COURT_M = array<vec2<f32>, 8>(
    vec2<f32>(23.77, 10.97),
    vec2<f32>(28.65, 15.24),
    vec2<f32>(12.8, 15.24),
    vec2<f32>(10.36, 6.1),
    vec2<f32>(20.72, 6.1),
    vec2<f32>(40.0, 20.0),
    vec2<f32>(25.0, 12.5),
    vec2<f32>(8.0, 5.0),
);
// A public pool from afar (`Layout::Pool`, `Layout::PaddlingPool`): the width of its deck (m), and
// its water over its floor.
const POOL_DECK_M: f32 = 2.5;
const POOL_WATER: vec3<f32> = vec3<f32>(0.055, 0.40, 0.50);
const COURT_IN = array<vec3<f32>, 8>(
    vec3<f32>(0.10, 0.25, 0.13),
    vec3<f32>(0.08, 0.17, 0.40),
    vec3<f32>(0.10, 0.27, 0.14),
    vec3<f32>(0.50, 0.20, 0.10),
    vec3<f32>(0.23, 0.30, 0.22),
    vec3<f32>(0.21, 0.36, 0.11),
    vec3<f32>(0.150, 0.150, 0.145),
    vec3<f32>(0.42, 0.41, 0.38),
);
const COURT_OUT = array<vec3<f32>, 8>(
    vec3<f32>(0.14, 0.33, 0.18),
    vec3<f32>(0.13, 0.30, 0.16),
    vec3<f32>(0.42, 0.13, 0.09),
    vec3<f32>(0.50, 0.20, 0.10),
    vec3<f32>(0.23, 0.30, 0.22),
    vec3<f32>(0.18, 0.32, 0.09),
    vec3<f32>(0.160, 0.157, 0.150),
    vec3<f32>(0.44, 0.43, 0.40),
);
const PLAY_RUBBER = array<vec3<f32>, 3>(
    vec3<f32>(0.50, 0.16, 0.11),
    vec3<f32>(0.16, 0.36, 0.18),
    vec3<f32>(0.13, 0.25, 0.45),
);
const PLAY_KERB: vec3<f32> = vec3<f32>(0.55, 0.54, 0.51);
// A cemetery (`fabric::Surface::Graves`, `graves`): its lawn in sections between grass paths,
// each section's rows of headstones along the mapped rect's long side. The stones' face (m,
// along the row) and depth, the gap between neighbours and between rows (m), the share of
// plots without a stone, a section's size (m, along and across the rows), the path round it
// (m), and the stones' tones, pale marble to dark granite. A stone's shadow falls on the lawn
// behind it.
const GRAVE_STONE_M: vec2<f32> = vec2<f32>(0.9, 0.3);
const GRAVE_PLOT_M: vec2<f32> = vec2<f32>(1.6, 3.2);
const GRAVE_EMPTY: f32 = 0.22;
const GRAVE_SECTION_M: vec2<f32> = vec2<f32>(46.0, 34.0);
const GRAVE_PATH_M: f32 = 3.0;
const GRAVE_MARBLE: vec3<f32> = vec3<f32>(0.62, 0.62, 0.60);
const GRAVE_GRANITE: vec3<f32> = vec3<f32>(0.24, 0.24, 0.25);
const GRAVE_SHADOW: f32 = 0.55;
const PLAY_KERB_M: f32 = 0.35;
// A garden suburb's ground (`fabric::Surface::Garden`, `garden_lots`): its mown lawn, a shade
// paler in patches; its hard standing's poured concrete (the houses' driveways and patios,
// `roads::hard_standing`'s colour), seen as a share of the ground once the pixel outgrows this
// size (m). Where the land is too dry for a lawn (`CLEARING_GRASS_COVER`), the yards are gravel
// and the land's own ground.
const LAWN: vec3<f32> = vec3<f32>(0.15, 0.27, 0.075);
const LAWN_PALE: vec3<f32> = vec3<f32>(0.24, 0.36, 0.12);
const CONCRETE: vec3<f32> = vec3<f32>(0.40, 0.37, 0.32);
const HARD_SCALE_M: f32 = 9.0;
const HARD_SHARE: f32 = 0.12;
// A garden suburb's far paint: this share lawn (`garden_lots`), the rest the roofscape; all lawn
// in the near band, where its houses stand themselves (a laid district's lawn ended at its
// square's ruled edge against the roof-flecked paint round it, Katy 1991 renders, 2026-12-17).
// Dense urban cores and unsurveyed urban gaps inside garden-suburb regions taper the far lawn
// share so they read as roofscape instead of flat green lawn at high altitude.
const SUBURB_LAWN_SHARE: f32 = 0.7;
const SUBURB_DENSE_LAWN_SHARE: f32 = 0.25;
const SUBURB_DENSE_BUILT: vec2<f32> = vec2<f32>(0.55, 0.95);
// A garden suburb's paint yields to farmland where the land's cropland and pasture outweigh its
// built share by this much (from none to all): HYDE's built share is a metro-wide mean, and the
// far lawn covered Katy's rice fields in 1991 (farmed 0.55, built 0.34), one village's
// ploughed field the only one left.
const SUBURB_FARMS_YIELD: vec2<f32> = vec2<f32>(0.0, 0.2);
const YARD_GRAVEL: vec3<f32> = vec3<f32>(0.40, 0.36, 0.30);
const PLAY_TONE_SHIFT: u32 = 17u;
// How much of a farmed parcel's colour replaces the ground's (the rest keeps its brush).
const FIELD_STRENGTH: f32 = 0.75;
// Settlement clearings (`crate::terrain::clearings`): the section of the patch buffer after its
// MAX_TERRAIN_PATCHES slots (CLEARING_SLOT), its bucket table's, a split bucket's sub-buckets a
// side, its sub-tables' and references' slots, the
// fade's inner reach (m) and the edge's wobble (m, over CLEARING_WOBBLE_SCALE_M). Cleared ground
// is grazed grass as far as the clearing took a field away; where it took trees away it is grass
// as pasture is where the land's canopy cover passes CLEARING_GRASS_COVER (faded over it), full
// at CLEARING_REMOVED_FULL taken, else the land's own ground; below that cover the clearing
// keeps the painted canopy too.
const CLEARING_SLOT: u32 = 1344u;
const CLEARING_BUCKET_SLOTS: u32 = 64u;
const CLEARING_SUB: u32 = 8u;
const CLEARING_SUB_SLOTS: u32 = 512u;
const CLEARING_REF_SLOTS: u32 = 4096u;
const CLEARING_FADE_M: f32 = 4.0;
const CLEARING_WOBBLE_M: f32 = 2.5;
const CLEARING_WOBBLE_SCALE_M: f32 = 35.0;
const CLEARING_GRASS_COVER = vec2<f32>(0.15, 0.45);
// The canopy or field share a clearing takes away at which its ground is grass in full.
const CLEARING_REMOVED_FULL: f32 = 0.5;
// A village's or town's clearing is the outline round its houses (cells.w OUTLINE_CODE): its
// OUTLINE_SECTORS radii a byte each in cells.xyz, over the farthest in morph.z, read in straight
// lines between them (settlement::outline), not its houses' box, whose corners reached far past
// a round town's outer houses.
const OUTLINE_SECTORS: u32 = 12u;
const OUTLINE_CODE: u32 = 6u;
// A landmark's clearing that is mown lawn (a campus): cells.w 1 in all but its ground.
const LAWN_CODE: u32 = 7u;
const FORECOURT_CODE: u32 = 8u;
// A landmark's clearing (a pad or precinct, marked by cells.w) whose shorter half-side passes
// CLEARING_WIDE_M (m) swings its edge inward by up to CLEARING_SWING_SHARE of the excess, at most
// CLEARING_SWING_M (m; terrain/clearings.rs widens its buckets by as much), over
// CLEARING_SWING_SCALE_M (m), with a finer octave at a third of that so the edge reads ragged
// rather than gently bowed: a precinct's edge wanders where a village's or a town's stays near
// its houses.
const CLEARING_WIDE_M: f32 = 150.0;
const CLEARING_SWING_SHARE: f32 = 0.45;
const CLEARING_SWING_M: f32 = 90.0;
const CLEARING_SWING_SCALE_M: f32 = 260.0;
// Ground marks (`crate::terrain::marks`: the Nazca lines): the section after the clearings'
// (CLEARING_SLOT + their 1 + 64 + 512 + 4096 + 1024 slots), its bucket table's, a split bucket's
// sub-buckets a side, and its sub-tables' and references' slots.
// A marked pixel takes the paler, greyer subsoil under the desert's dark pebbles: its colour
// lifted by MARK_LIFT toward its own grey by MARK_GREY, at MARK_STRENGTH.
const MARK_SLOT: u32 = 7041u;
const MARK_BUCKET_SLOTS: u32 = 1024u;
const MARK_SUB: u32 = 64u;
const MARK_SUB_SLOTS: u32 = 16384u;
const MARK_REF_SLOTS: u32 = 8192u;
// The golf courses' section (terrain/golf.rs), after the marks': its header at GOLF_SLOT, its
// buckets', then its references.
const GOLF_SLOT: u32 = 36738u;
const GOLF_BUCKET_SLOTS: u32 = 4096u;
const GOLF_REF_SLOTS: u32 = 16384u;
// A course's grass by how short it is cut, and its sand. A mower (the header's third cell) leaves
// its fairways in bands GOLF_BAND_M wide, alternately paler and darker by GOLF_BAND_TONE.
const GOLF_ROUGH: vec3<f32> = vec3<f32>(0.145, 0.235, 0.070);
const GOLF_FAIRWAY: vec3<f32> = vec3<f32>(0.185, 0.340, 0.090);
const GOLF_GREEN: vec3<f32> = vec3<f32>(0.270, 0.450, 0.140);
const GOLF_SAND: vec3<f32> = vec3<f32>(0.720, 0.665, 0.500);
const GOLF_BAND_M: f32 = 7.0;
const GOLF_BAND_TONE: f32 = 0.11;
// The rough is whole this far past the mown ground, over streets and gardens too; from there it
// thins out to its reach, where the land's own ground takes over.
const GOLF_COLLAR_M: vec2<f32> = vec2<f32>(5.0, 11.0);
// A tank circuit's churned earth, how much of the land's own colour shows in it, and how far from
// its middle the tracks run (half the tanks' gauge, m).
const DIRT: vec3<f32> = vec3<f32>(0.330, 0.255, 0.165);
const DIRT_LAND: f32 = 0.35;
const DIRT_RUT_M: f32 = 1.35;
const MARK_LIFT: f32 = 1.55;
const MARK_GREY: f32 = 0.45;
const MARK_STRENGTH: f32 = 0.85;
// A painted canal's water (`timefly_core::landmarks::canals::water_marks`): the dark, faintly
// green water of Amsterdam's grachten and Venice's rii; and its quays' stone edges.
const CANAL_WATER: vec3<f32> = vec3<f32>(0.035, 0.050, 0.045);
// A lagoon city's canals (the section's first slot, cells.z 1), which run into the lagoon's own
// turquoise water: the colour of its real water (`water_tint`) as deep as a dug canal, since the
// two meet.
const LAGOON_WATER: vec3<f32> = vec3<f32>(0.054, 0.355, 0.336);
// Water painted wider than a canal is a lake's (Cairo's Birkat al-Azbakiyya), turning from the one
// to the other over these half-widths (m).
const POND_WATER: vec3<f32> = vec3<f32>(0.060, 0.085, 0.085);
const POND_HALF_M: vec2<f32> = vec2<f32>(48.0, 58.0);
// The sky that painted water shows from overhead. A canal's houses hide half of a lake's share.
// What it shows at a low angle comes with its light (`Paint.water`): painted on, the sun warmed it
// to the paving's own colour, and a canal faded out 80 m off (Suzhou, 2026-12-24).
const PAINTED_SKY: vec3<f32> = vec3<f32>(0.42, 0.44, 0.48);
const PAINTED_SKY_SHARE: f32 = 0.15;
const CANAL_SKY_SHARE: f32 = 0.5;
// The least half-width (m) of a painted canal that the water dug under a bridge stands for.
const DUG_CANAL_HALF_M: f32 = 12.0;
// How far (m) past the end of a dug stretch the paint keeps off: over its bends' outer corners,
// but short of its rounded ends, so that the painted canal runs into it.
const DUG_CANAL_PAST_M: f32 = 10.0;
// The widest pixel (m) that still sees a dug canal's own water: past it the ground's mesh is too
// coarse for the bed, and the paint shows the canal wherever that ground hides its water.
const DUG_CANAL_SEEN_M: f32 = 16.0;
const CANAL_QUAY: vec3<f32> = vec3<f32>(0.30, 0.28, 0.25);
// Fields keep off the sea's edge (`timefly_core::landuse::parcels::sea_margin`): on the sea's
// shore they fade in as the lowest ground within FIELD_SEA_PROBE_M (m) rises over
// FIELD_SEA_CLEARANCE_M (m above the sea), clear of the swash's 0.5 m rise. Ground higher than
// FIELD_SEA_CHECK_M skips the test.
const FIELD_SEA_CLEARANCE_M = vec2<f32>(0.75, 1.50);
const FIELD_SEA_PROBE_M: f32 = 70.0;
const FIELD_SEA_CHECK_M: f32 = 15.0;

// Wet bank (water-fit Task 5): a channel's dish is at least 2 texels wide, wider than a small
// river, and the water is drawn only within the river's own width, so the ground beside the
// water is painted wet: darker by WET_BANK_DARKEN and as glossy as WET_BANK_ROUGHNESS, fully
// within WET_BANK_REACH_M.x of the water's edge and not at all past WET_BANK_REACH_M.y, read from
// the river's ribbon exactly as the water draws its edge (`wet_bank_at`), so the bank follows
// the river's own smooth line at every distance. Less on steep ground (WET_BANK_SLOPE, rise over
// run: a gorge's walls stay dry) and under snow. (It once followed the coarse vertices' river
// floors, `river_drop`, which lower every quad a river crosses: from a few km up it painted
// stair-stepped dark bands as wide as two quads, 2026-12-04.) Only a damp margin: a 250 m reach
// laid a dark band the width of the channel's dish along every river over 50 m across, which
// read as a trench wall from the air (the Morocco and Cameroon renders, 2026-12-16).
const WET_BANK_REACH_M = vec2<f32>(1.5, 6.0);
// A river narrower than this half-width (m) wets a bank narrower in proportion, down to
// WET_BANK_MIN_SHARE of the reach: a stream a few metres across laid the full dark band along
// its course (the Morocco render, 2026-12-16).
const WET_BANK_FULL_HALF_WIDTH_M: f32 = 25.0;
const WET_BANK_MIN_SHARE: f32 = 0.3;
const WET_BANK_SLOPE = vec2<f32>(0.3, 0.6);
// Ribbons this far over 0 are standing water's (`TAP_RIBBON_NONE_M`), not a river's.
const WET_BANK_STANDING = vec2<f32>(0.3, 0.6);
// A canal's wet bank (`canal_tap`): a damp verge a few metres wide, where a river's covers its
// deep dish (2026-12-08: the river reach laid a 250 m dark band along the Grand Canal).
const CANAL_BANK_REACH_M = vec2<f32>(2.0, 12.0);
const WET_BANK_DARKEN: f32 = 0.45;
const WET_BANK_ROUGHNESS: f32 = 0.35;

// The palette colours and flags of one surface-code texel.
struct Surface {
    ground: vec3<f32>,
    canopy: vec3<f32>,
    rock: vec3<f32>,
    // Canopy cover (0..1), ice (0..1), shore flag (0 or 1), Barren era (0 or 1).
    flags: vec4<f32>,
    // The snowline's dryness raise (m, ruling R27).
    snow_raise: f32,
    // Sand weight at the sea (ground texel alpha) and rock exposure (rock texel alpha), 0..1.
    sand: f32,
    exposure: f32,
    // The riparian green: TemperateBroadleaf's canopy in the texel's era.
    lush: vec3<f32>,
    // The mangroves' green: TropicalRainforest's canopy in the texel's era.
    mangrove: vec3<f32>,
    // The conifers' green (CONIFER_BIOME's canopy in the texel's era) and the needleleaved share
    // of the biome's own trees (OWN_NEEDLE).
    conifer: vec3<f32>,
    own_needle: f32,
}

fn palette_surface(code: vec4<f32>, biome: u32, era: u32) -> Surface {
    let at = vec2<i32>(i32(biome * 3u), i32(era));
    let canopy = textureLoad(palette, at + vec2<i32>(1, 0), 0);
    var s: Surface;
    s.canopy = canopy.rgb;
    let rock = textureLoad(palette, at + vec2<i32>(2, 0), 0);
    let ground = textureLoad(palette, at, 0);
    s.ground = ground.rgb;
    s.rock = rock.rgb;
    s.sand = ground.a;
    s.exposure = rock.a;
    // The fourth byte: the shore flag in its top bit, the snowline's dryness raise below it.
    let byte3 = u32(round(code.w * 255.0));
    let shore = select(0.0, 1.0, byte3 >= 128u);
    s.flags = vec4<f32>(canopy.a, code.z, shore, select(0.0, 1.0, era == 0u));
    s.snow_raise = snowline_raise_from_byte(byte3);
    s.lush = textureLoad(palette, vec2<i32>(i32(RIPARIAN_BIOME * 3u + 1u), i32(era)), 0).rgb;
    s.mangrove = textureLoad(palette, vec2<i32>(i32(MANGROVE_BIOME * 3u + 1u), i32(era)), 0).rgb;
    s.conifer = textureLoad(palette, vec2<i32>(i32(CONIFER_BIOME * 3u + 1u), i32(era)), 0).rgb;
    s.own_needle = OWN_NEEDLE[min(biome, 11u)];
    return s;
}

fn mix_surface(a: Surface, b: Surface, t: f32) -> Surface {
    var s: Surface;
    s.ground = mix(a.ground, b.ground, t);
    s.canopy = mix(a.canopy, b.canopy, t);
    s.rock = mix(a.rock, b.rock, t);
    s.flags = mix(a.flags, b.flags, t);
    s.snow_raise = mix(a.snow_raise, b.snow_raise, t);
    s.sand = mix(a.sand, b.sand, t);
    s.exposure = mix(a.exposure, b.exposure, t);
    s.lush = mix(a.lush, b.lush, t);
    s.mangrove = mix(a.mangrove, b.mangrove, t);
    s.conifer = mix(a.conifer, b.conifer, t);
    s.own_needle = mix(a.own_needle, b.own_needle, t);
    return s;
}

// The surface texture packs the two most prevalent climate classes around the
// texel. Blend palette values, since adjacent indices need not have similar colours.
fn texel_surface(code: vec4<f32>) -> Surface {
    let classes = u32(round(code.x * 255.0));
    let mix_era = u32(round(code.y * 255.0));
    let era = min(mix_era & 7u, 5u);
    let fraction = mix_era >> 3u;
    let count = select(1u, 2u, fraction != 0u);
    var out: Surface;
    for (var i = 0u; i < count; i += 1u) {
        let shift = select(0u, 4u, i == 1u);
        let s = palette_surface(code, min((classes >> shift) & 15u, 11u), era);
        if i == 0u {
            out = s;
        } else {
            out = mix_surface(out, s, f32(fraction) / 62.0);
        }
    }
    return out;
}

// The surface at xz: the four texels round it in each field, their colours blended bilinearly
// (class blending happens between colours, never between class indices) and between the fields
// exactly as blended_height blends heights. One call in a loop: it is long, and drivers write it
// out at each.
fn surface_at(params: TerrainParams, xz: vec2<f32>) -> Surface {
    let outer = smoothstep(params.inner.w, params.apron.w, max(abs(xz.x), abs(xz.y)));
    var out: Surface;
    var whole = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let apron = i >= 4u;
        let field = select(params.inner, params.apron, apron);
        let last = field.z - 1.0;
        let uv = clamp((xz + vec2<f32>(field.x * 0.5)) / field.y, vec2<f32>(0.0), vec2<f32>(last));
        let first = min(floor(uv), vec2<f32>(last - 1.0));
        let corner = vec2<u32>(i & 1u, (i >> 1u) & 1u);
        let near = select(1.0 - (uv - first), uv - first, corner == vec2<u32>(1u));
        let share = near.x * near.y * select(1.0 - outer, outer, apron);
        if share > 0.0 {
            let at = vec2<i32>(first) + vec2<i32>(corner);
            var code: vec4<f32>;
            if apron {
                code = textureLoad(apron_surface, at, 0);
            } else {
                code = textureLoad(inner_surface, at, 0);
            }
            whole += share;
            out = mix_surface(out, texel_surface(code), share / whole);
        }
    }
    return out;
}

// One ecology texel's tints: the riparian weight (byte 0) and the mangrove share (byte 1's high
// nibble, `region::grid::ecology_mangrove`), each 0..1.
fn ecology_tints(texel: vec4<f32>) -> vec2<f32> {
    let byte1 = u32(round(texel.y * 255.0));
    // A texel of the shore's own ground keeps that in the nibble instead (`shore_shares`).
    return vec2<f32>(texel.x, select(f32(byte1 >> 4u) / 15.0, 0.0, (byte1 & 8u) != 0u));
}

// One ecology texel's shore ground (`region::grid::ecology_shore`): the shares of rock and of
// shingle, and 1 where the texel records them.
fn shore_shares(texel: vec4<f32>) -> vec3<f32> {
    let byte1 = u32(round(texel.y * 255.0));
    let shares = vec3<f32>(f32(byte1 >> 6u) / 3.0, f32((byte1 >> 4u) & 3u) / 3.0, 1.0);
    return select(vec3<f32>(0.0), shares, (byte1 & 8u) != 0u);
}

// One field's shore ground at xz, bilinear over its four surrounding texels like field_tints.
fn field_shore_shares(tex: texture_2d<f32>, field: vec4<f32>, xz: vec2<f32>) -> vec3<f32> {
    let last = field.z - 1.0;
    let uv = clamp((xz + vec2<f32>(field.x * 0.5)) / field.y, vec2<f32>(0.0), vec2<f32>(last));
    let c0 = min(floor(uv), vec2<f32>(last - 1.0));
    let f = uv - c0;
    let i = vec2<i32>(c0);
    var out = vec3<f32>(0.0);
    for (var c = 0u; c < 4u; c += 1u) {
        let corner = vec2<i32>(i32(c & 1u), i32(c >> 1u));
        let wx = select(1.0 - f.x, f.x, (c & 1u) != 0u);
        let wy = select(1.0 - f.y, f.y, (c >> 1u) != 0u);
        out += wx * wy * shore_shares(textureLoad(tex, i + corner, 0));
    }
    return out;
}

// The shares of rock and shingle in the shore at xz, and the share of texels that record a shore
// in z (`spatial::shore_ground`), blended between the fields like tints_at.
fn shore_ground_at(params: TerrainParams, xz: vec2<f32>) -> vec3<f32> {
    let a = max(abs(xz.x), abs(xz.y));
    let s = smoothstep(params.inner.w, params.apron.w, a);
    var shares = vec3<f32>(0.0);
    if s < 1.0 {
        shares += (1.0 - s) * field_shore_shares(inner_ecology, params.inner, xz);
    }
    if s > 0.0 {
        shares += s * field_shore_shares(apron_ecology, params.apron, xz);
    }
    return vec3<f32>(shares.xy / max(shares.z, 1e-3), clamp(shares.z, 0.0, 1.0));
}

// The riparian weight and the mangrove share of one field at xz, bilinear over its four
// surrounding texels like field_surface.
fn field_tints(tex: texture_2d<f32>, field: vec4<f32>, xz: vec2<f32>) -> vec2<f32> {
    let last = field.z - 1.0;
    let uv = clamp((xz + vec2<f32>(field.x * 0.5)) / field.y, vec2<f32>(0.0), vec2<f32>(last));
    let c0 = min(floor(uv), vec2<f32>(last - 1.0));
    let f = uv - c0;
    let i = vec2<i32>(c0);
    var out = vec2<f32>(0.0);
    for (var c = 0u; c < 4u; c += 1u) {
        let corner = vec2<i32>(i32(c & 1u), i32(c >> 1u));
        let wx = select(1.0 - f.x, f.x, (c & 1u) != 0u);
        let wy = select(1.0 - f.y, f.y, (c >> 1u) != 0u);
        out += wx * wy * ecology_tints(textureLoad(tex, i + corner, 0));
    }
    return out;
}

// The riparian weight and the mangrove share at xz, blended between the fields exactly as
// surface_at blends surfaces.
fn tints_at(params: TerrainParams, xz: vec2<f32>) -> vec2<f32> {
    let a = max(abs(xz.x), abs(xz.y));
    let s = smoothstep(params.inner.w, params.apron.w, a);
    var out = vec2<f32>(0.0);
    if s < 1.0 {
        out += (1.0 - s) * field_tints(inner_ecology, params.inner, xz);
    }
    if s > 0.0 {
        out += s * field_tints(apron_ecology, params.apron, xz);
    }
    return out;
}

// Bilinear share of the four texels round xz in one field carrying the shore flag
// (`SURFACE_SHORE`), read where the pixel is, not through the paint's warp.
fn field_shore_weight(tex: texture_2d<f32>, field: vec4<f32>, xz: vec2<f32>) -> f32 {
    let last = field.z - 1.0;
    let uv = clamp((xz + vec2<f32>(field.x * 0.5)) / field.y, vec2<f32>(0.0), vec2<f32>(last));
    let c0 = min(floor(uv), vec2<f32>(last - 1.0));
    let f = uv - c0;
    let i = vec2<i32>(c0);
    let w = vec4<f32>(
        textureLoad(tex, i, 0).w,
        textureLoad(tex, i + vec2<i32>(1, 0), 0).w,
        textureLoad(tex, i + vec2<i32>(0, 1), 0).w,
        textureLoad(tex, i + vec2<i32>(1, 1), 0).w,
    );
    let s = select(vec4<f32>(0.0), vec4<f32>(1.0), round(w * 255.0) >= vec4<f32>(128.0));
    let top = s.x + (s.y - s.x) * f.x;
    let bot = s.z + (s.w - s.z) * f.x;
    return top + (bot - top) * f.y;
}

// Smooth weight (0..1) of the sea's shore at xz, in whichever field shows there.
fn shore_weight(params: TerrainParams, xz: vec2<f32>) -> f32 {
    let a = max(abs(xz.x), abs(xz.y));
    let s = smoothstep(params.inner.w, params.apron.w, a);
    var out = 0.0;
    if s < 1.0 {
        out += (1.0 - s) * field_shore_weight(inner_surface, params.inner, xz);
    }
    if s > 0.0 {
        out += s * field_shore_weight(apron_surface, params.apron, xz);
    }
    return out;
}

// The ground at xz as a tile draws it, before its detail relief.
struct GroundHeights {
    // `blended_height`.
    height: f32,
    // `terrain_normal`.
    normal: vec3<f32>,
    // `shore_weight`.
    shore: f32,
    // How much of the fields stays on the sea's shore (`parcels::sea_margin`), from 1 off it: a
    // smoothstep over FIELD_SEA_CLEARANCE_M of the lowest `lit_height` at xz and
    // FIELD_SEA_PROBE_M west, east, north and south of it. The landmark pads are left out: they
    // stand on dry ground, never on the shore.
    sea_margin: f32,
    // The falls surveys at xz, computed once for normal_step_with, river_near, and ground_at.
    falls: FallsAt,
}

// All of them in one loop, the ground itself first, then the four sides the normal is taken from,
// then the shore's five: reading the ground is long, and drivers write it out at each call.
fn ground_heights(params: TerrainParams, xz: vec2<f32>) -> GroundHeights {
    let coarse = texel_step(params, xz);
    let falls = falls_at(xz, coarse);
    let e = normal_step_with(params, xz, coarse, falls.step);
    var out: GroundHeights;
    out.falls = falls;
    out.shore = shore_weight(params, xz);
    out.sea_margin = 1.0;
    var sides = vec4<f32>(0.0);
    var low = 1.0e9;
    for (var i = 0u; i < 10u; i++) {
        if i == 5u && (out.shore <= 0.0 || out.height >= FIELD_SEA_CHECK_M) {
            break;
        }
        var at = xz;
        if i > 0u && i < 5u {
            at += e * SIDES[i - 1u];
        } else if i > 5u {
            at += FIELD_SEA_PROBE_M * SIDES[i - 6u];
        }
        // `blended_height` with the rivers' banks and the pads, `lit_height` without.
        let h = blend_fields(
            inner_height, apron_height, params, at, field_uv(params.inner, at), field_uv(params.apron, at),
            select(0.0, params.lattice.x, i == 0u), i == 0u,
        );
        if i == 0u {
            out.height = h;
        } else if i < 5u {
            sides[i - 1u] = h;
        } else {
            low = min(low, h);
        }
    }
    out.normal = normal_between(params, xz, sides, e);
    if low < 1.0e9 {
        let margin = smoothstep(FIELD_SEA_CLEARANCE_M.x, FIELD_SEA_CLEARANCE_M.y, low);
        out.sea_margin = mix(1.0, margin, smoothstep(0.0, 0.35, out.shore));
    }
    return out;
}

// The inner field's water at a render-space position, read once for everything the ground shows of
// its rivers (`inner_field_water` is long, and drivers write it out at each call), and the inner field's
// share there: none beyond the apron blend, nor while `inner_water` is the stand-in.
struct RiverNear {
    water: FieldWater,
    inner: f32,
    // How much of its bed and wet bank shows: none on a falls' survey, away from the survey's own
    // river, which may run beside the field's.
    bed: f32,
}

// How far (m) over a falls' river the field's bed and bank give out, as shares of
// FALLS_RELIEF_RISE_M.
const FALLS_BED_RISE = vec2<f32>(0.3, 0.6);

fn river_near(params: TerrainParams, render_xz: vec2<f32>, falls: FallsAt) -> RiverNear {
    var out: RiverNear;
    let origin = origin_local(params);
    let xz = origin + render_xz;
    let inner = 1.0 - smoothstep(params.inner.w, params.apron.w, max(abs(xz.x), abs(xz.y)));
    if inner > 0.0 && textureDimensions(inner_water).x == u32(params.inner.z) {
        out.water = inner_field_water(inner_water, params, field_spot(params.inner, origin, render_xz));
        out.inner = inner;
        out.bed = 1.0 - f32(falls.found) * smoothstep(FALLS_BED_RISE.x, FALLS_BED_RISE.y, falls.relief);
    }
    return out;
}

// How wet the bank is at xz (0..1): 1 at a river's water's edge (and under its water), falling
// to 0 at WET_BANK_REACH_M.y from it, from the inner field's ribbon as `blended_water` rebuilds
// it (half-width less |offset|, both interpolated, so the edge is the drawn water's own),
// faded out over the apron blend. None over standing water or where no river is near (a dry tap
// beside a river reads -TAP_RIBBON_NONE_M), and none while `inner_water` is the stand-in.
fn wet_bank_at(near: RiverNear) -> f32 {
    if near.inner <= 0.0 {
        return 0.0;
    }
    let inner = near.inner;
    let water = near.water;
    let w = water.a;
    if water.river <= 0.0 || (water.standing > 0.0 && w.z > max(water.max_river_half, 0.0) + 50.0) {
        return 0.0;
    }
    let ribbon = w.z - abs(w.w);
    // A canal's dish is shallow (`CARVE_M` under its level), so its bank is only damp.
    let canal_share = clamp(water.canal / max(water.river, 1e-4), 0.0, 1.0);
    let share = clamp(w.z / WET_BANK_FULL_HALF_WIDTH_M, WET_BANK_MIN_SHARE, 1.0);
    let reach = mix(WET_BANK_REACH_M * share, CANAL_BANK_REACH_M, canal_share);
    let bank = 1.0 - smoothstep(reach.x, reach.y, -ribbon);
    let river = 1.0 - smoothstep(
        WET_BANK_STANDING.x * TAP_RIBBON_NONE_M, WET_BANK_STANDING.y * TAP_RIBBON_NONE_M, ribbon,
    );
    return bank * river * smoothstep(0.05, 0.35, water.river) * inner * near.bed;
}

// A river's bank at xz (`footprint` m a pixel): x how much of its gallery strip xz lies in
// (0..1), from the inner field's ribbon as `wet_bank_at` reads it
// (`timefly_core::vegetation::place::gallery_of`); y how much of the pixel lies far enough from
// the river for a crop (`place::keeps_fields_off`): none on the strip or within
// FIELD_BANK_BUFFER_M past its outer edge, all beyond, cut over the pixel. No gallery and room
// for crops (0, 1) over standing water, where no river is near, and beyond the inner field
// (both faded out over the apron blend).
fn river_bank_at(near: RiverNear, footprint: f32) -> vec2<f32> {
    if near.inner <= 0.0 {
        return vec2<f32>(0.0, 1.0);
    }
    let inner = near.inner;
    let w = near.water.a;
    let ribbon = w.z - abs(w.w);
    if ribbon >= WET_BANK_STANDING.x * TAP_RIBBON_NONE_M {
        return vec2<f32>(0.0, 1.0);
    }
    let out = GALLERY_REACH_PER_HALF_WIDTH * clamp(w.z, 0.0, GALLERY_HALF_WIDTH_CAP_M);
    let share = clamp(w.z / GALLERY_FULL_HALF_WIDTH_M, GALLERY_HEAD_SHARE, 1.0);
    let reach = GALLERY_REACH_M * share + vec2<f32>(out);
    let gallery = (1.0 - smoothstep(reach.x, reach.y, -ribbon)) * inner;
    let cut = reach.y + FIELD_BANK_BUFFER_M;
    let half_pixel = 0.5 * max(footprint, 0.01);
    let fieldless = (1.0 - smoothstep(cut - half_pixel, cut + half_pixel, -ribbon)) * inner;
    return vec2<f32>(gallery, 1.0 - fieldless);
}

// A river's bare bank (`timefly_core::terrain::river_bank`), from the water's edge to its top, and
// the bed the shallows show: the share of the pixel it covers, what it is made of, and which way
// it climbs.
struct BankFace {
    cover: f32,
    colour: vec3<f32>,
    // How much of it is gravel, for the natural surfaces' textures; the rest is sand and mud.
    gravel: f32,
    // The rise per metre along x and z.
    climb: vec2<f32>,
}

// A brisk river leaves sand and gravel on its banks, a slow one sand and mud, and mud the more
// the bigger it is (`timefly_core::water::bed::bed_ground`).
const BANK_MUD: vec3<f32> = vec3<f32>(0.215, 0.168, 0.112);
const BANK_SAND: vec3<f32> = vec3<f32>(0.36, 0.29, 0.185);
const BANK_GRAVEL: vec3<f32> = vec3<f32>(0.25, 0.232, 0.20);
// A bank is shaded as if this much less steep, or a low sun drew a black line along it.
const BANK_SHADING: f32 = 0.5;
const BANK_BRISK_MPS = vec2<f32>(0.35, 1.2);

fn bank_face_at(near: RiverNear, footprint: f32, ragged: f32) -> BankFace {
    var out = BankFace(0.0, vec3<f32>(0.0), 0.0, vec2<f32>(0.0));
    if near.inner <= 0.0 {
        return out;
    }
    let inner = near.inner;
    let water = near.water;
    let half_width = water.a.z;
    if water.river <= 0.0 || half_width <= 0.0
        || half_width > max(water.max_river_half, 0.0) + 50.0 {
        return out;
    }
    let inside = half_width - abs(water.a.w);
    let height = bank_rise(half_width);
    let width = height / BANK_SLOPE;
    // A ragged top, where the grass comes down in tongues.
    let up = -inside / width + 0.3 * ragged;
    let blur = 0.18 + 0.5 * footprint / width;
    let shown = min(1.0, 2.0 * width / max(footprint, 1e-3));
    out.cover = (1.0 - smoothstep(0.95 - blur, 0.95 + blur, up)) * shown
        * (1.0 - smoothstep(0.0, 0.5, water.standing)) * inner * near.bed;
    let speed = length(water.flow);
    let brisk = smoothstep(BANK_BRISK_MPS.x, BANK_BRISK_MPS.y, speed);
    let big = clamp((half_width - 15.0) / 100.0, 0.0, 1.0);
    let mud = clamp((1.0 - brisk) * (0.45 + 0.3 * big) + 0.5 * ragged, 0.0, 1.0);
    out.gravel = clamp(brisk * 0.65 + 0.6 * ragged, 0.0, 1.0) * (1.0 - mud);
    out.colour = mix(mix(BANK_SAND, BANK_GRAVEL, out.gravel), BANK_MUD, mud);
    if speed > 1e-3 && inside > -width {
        // Left of the way it flows the offset is positive.
        let away = vec2<f32>(water.flow.y, -water.flow.x) / speed * sign(water.a.w);
        out.climb = away * BANK_SLOPE * BANK_SHADING * inner * shown * near.bed;
    }
    return out;
}

// A river narrower than a pixel draws no water (water.wesl); the ground carries it as a dark
// line instead: the share of the pixel's span across the river (`across_span_m` from the
// pixel's steps over the ground `pixel_dx`, `pixel_dy`, at most `footprint`) that its channel
// covers (an antialiased stripe, so it thins and fades with distance rather than breaking into
// dashes), darkening the albedo by up to STREAM_LINE_DARKEN. Under a wider river the water
// covers it. None on canals, standing water or beyond the inner field (as `wet_bank_at`).
const STREAM_LINE_DARKEN: f32 = 0.7;
fn stream_line_at(near: RiverNear, pixel_dx: vec2<f32>, pixel_dy: vec2<f32>, footprint: f32) -> f32 {
    if near.inner <= 0.0 {
        return 0.0;
    }
    let inner = near.inner;
    let water = near.water;
    let half_width = water.a.z;
    if water.river <= 0.0
        || half_width <= 0.0
        || half_width >= 0.5 * TAP_RIBBON_NONE_M
        || water.canal > 0.5 * water.river
        || half_width > max(water.max_river_half, 0.0) + 1.0
        || (water.standing > 0.0 && half_width > 40.0)
    {
        return 0.0;
    }
    let p = max(across_span_m(water.flow, pixel_dx, pixel_dy, footprint), 1e-3);
    let offset = water.a.w;
    let covered = min(half_width, offset + 0.5 * p) - max(-half_width, offset - 0.5 * p);
    return clamp(covered / p, 0.0, 1.0) * inner * near.bed;
}

// One land-use texel as shares (0..1), unknown (255) as none.
// Same packed byte as RegionGrid::volcanic_at. Keep categorical placement
// decisions discrete, then interpolate optical coverage across the four taps.
fn volcanic_byte(params: TerrainParams, ij: vec2<i32>, outer: bool) -> u32 {
    let column = ij.x + select(0, i32(params.inner.z), outer);
    let at = vec2<i32>(i32(params.inner.z + params.apron.z) + column / 4, ij.y);
    return u32(round(textureLoad(landuse, at, 0)[column % 4] * 255.0));
}

fn volcanic_uv(field: vec4<f32>, xz: vec2<f32>) -> vec2<f32> {
    return clamp(xz / field.x + vec2<f32>(0.5), vec2<f32>(0.0), vec2<f32>(1.0)) * (field.z - 1.0);
}

fn volcanic_at(params: TerrainParams, xz: vec2<f32>) -> u32 {
    let outer = max(abs(xz.x), abs(xz.y)) > params.inner.x * 0.5;
    let uv = volcanic_uv(select(params.inner, params.apron, outer), xz);
    return volcanic_byte(params, vec2<i32>(floor(uv + vec2<f32>(0.5))), outer);
}

fn deposit_tint(code: u32, snow: f32) -> vec4<f32> {
    let deposit = code & 7u;
    let stage = (code >> 3u) & 3u;
    // Ice (7) is painted on its own (`glacier_at`).
    if deposit == 0u || deposit == 7u || stage >= 2u { return vec4<f32>(0.0); }
        let colours = array<vec3<f32>, 7>(
            vec3<f32>(0.0), vec3<f32>(0.024, 0.021, 0.020), vec3<f32>(0.15, 0.142, 0.137),
            vec3<f32>(0.13, 0.108, 0.091), vec3<f32>(0.104, 0.079, 0.056),
            vec3<f32>(0.63, 0.61, 0.55), vec3<f32>(0.69, 0.51, 0.067)
        );
    // Exposed slopes and sparse scrub share the catalogue's material codes.
    // Keep the older basalt lighter than a newly emplaced flow.
    // Apply snow before interpolating. A bare basalt crater next to snow
    // otherwise exposes a whole square of the coarse grid at a time.
    if (code & 128u) != 0u {
        if stage == 1u { return vec4<f32>(0.235, 0.191, 0.118, 1.0) * (0.64 * (1.0 - snow)); }
        if deposit == 1u { return vec4<f32>(0.068, 0.061, 0.059, 1.0); }
        if deposit == 2u { return vec4<f32>(0.204, 0.174, 0.151, 1.0) * (1.0 - snow); }
    }
    let opacity = select(1.0, 0.55, stage == 1u) * (1.0 - snow);
    return vec4<f32>(colours[deposit] * opacity, opacity);
}

// The deposits' colour at xz over its weight, and the share of the ground under glacier ice:
// the ice's stage counts the quarters of its texel that are free of it
// (`region::glaciers::GlacierIce::surface`).
struct Deposits {
    tint: vec4<f32>,
    ice: f32,
}

fn deposits_at(params: TerrainParams, xz: vec2<f32>, snow: f32) -> Deposits {
    let outer = max(abs(xz.x), abs(xz.y)) > params.inner.x * 0.5;
    let field = select(params.inner, params.apron, outer);
    let uv = volcanic_uv(field, xz);
    let first = min(floor(uv), vec2<f32>(field.z - 2.0));
    var out: Deposits;
    for (var i = 0u; i < 4u; i++) {
        let corner = vec2<u32>(i & 1u, i >> 1u);
        let near = select(1.0 - (uv - first), uv - first, corner == vec2<u32>(1u));
        let share = near.x * near.y;
        let code = volcanic_byte(params, vec2<i32>(first) + vec2<i32>(corner), outer);
        out.tint += share * deposit_tint(code, snow);
        if (code & 7u) == 7u {
            out.ice += share * (1.0 - 0.25 * f32((code >> 3u) & 3u));
        }
    }
    return out;
}

// Bare glacier ice: its colour, and in w how much of the ground it covers where `share` of the
// land round it is ice. The edge follows the half share, ragged with noise; stones off the slopes
// lie along it. Crevasses open across the flow, along the height contours, where the ice runs
// over a steeper bed.
fn glacier_at(xz: vec2<f32>, share: f32, height: f32, slope: f32, footprint: f32) -> vec4<f32> {
    if share <= 0.2 {
        return vec4<f32>(0.0);
    }
    var n = vec3<f32>(0.0);
    var close = vec4<f32>(0.0);
    var crevasse = 0.0;
    let steep = smoothstep(0.05, 0.28, slope);
    let seen = steep * octave_weight(footprint * slope, CREVASSE_FALL_M);
    let n_scales = vec4<f32>(420.0, 90.0, 21.0, 6.5);
    let n_seeds = vec4<u32>(1101u, 1102u, 1103u, 1105u);
    let c_scales = vec4<f32>(1.8, 0.5, MELT_CHANNEL_M, 1.0);
    let c_seeds = vec4<u32>(1106u, 1107u, 1108u, 1104u);
    for (var i = 0u; i < 8u; i += 1u) {
        var scale = 1.0;
        var seed = 1104u;
        var q = xz;
        var weight = 0.0;
        if i < 4u {
            scale = n_scales[i];
            seed = n_seeds[i];
            weight = octave_weight(footprint, scale);
            q = xz / scale;
        } else if i < 7u {
            let j = i - 4u;
            scale = c_scales[j];
            seed = c_seeds[j];
            weight = octave_weight(footprint, scale);
            q = xz / scale;
        } else if seen > 0.0 {
            weight = 1.0;
            q = vec2<f32>((height + 9.0 * n.y + 3.0 * n.z) / CREVASSE_FALL_M, xz.x / 160.0 + xz.y / 210.0);
        }
        var sample = 0.0;
        if weight > 0.0 {
            sample = gradient_noise2(vec2<i32>(floor(q)), fract(q), seed) * weight;
        }
        if i < 3u {
            n[i] = sample;
        } else if i < 7u {
            close[i - 3u] = sample;
        } else {
            crevasse = sample;
        }
    }
    let ragged = share + 0.10 * n.x + 0.08 * n.y + 0.03 * n.z;
    let cover = smoothstep(0.46, 0.54, ragged);
    let stones = (1.0 - smoothstep(0.58, 0.78, ragged + 0.14 * n.x)) * (0.7 + 0.5 * n.z);
    var ice = mix(GLACIER_ICE, GLACIER_BLUE, clamp(0.4 + 0.9 * n.x + 0.5 * n.y, 0.0, 1.0));
    // Close by, grit and melted hollows roughen the ice, and meltwater runs in narrow channels.
    let grit = 0.12 * n.y + 0.22 * n.z + 0.32 * close.x + 0.42 * close.y + 0.35 * close.z;
    ice *= clamp(1.0 + grit, 0.55, 1.4);
    let channel = (1.0 - smoothstep(0.02, 0.07, abs(close.w + 0.25 * close.x)))
        * octave_weight(footprint, 0.1 * MELT_CHANNEL_M);
    ice = mix(ice, MELTWATER, 0.6 * channel);
    if seen > 0.0 {
        let open = smoothstep(0.16, 0.42, crevasse);
        ice = mix(ice, CREVASSE, 0.75 * seen * open);
    }
    return vec4<f32>(mix(ice, MORAINE, clamp(stones, 0.0, 1.0)), cover);
}

fn landuse_texel(at: vec2<i32>) -> vec4<f32> {
    let v = textureLoad(landuse, at, 0) * 255.0;
    return select(v / 254.0, vec4<f32>(0.0), v > vec4<f32>(254.5));
}

// The land-use shares of one field at xz, bilinear over its four surrounding texels like
// field_tints; `column` is the field's first column in the shared texture.
fn field_landuse(field: vec4<f32>, column: i32, xz: vec2<f32>) -> vec4<f32> {
    let last = field.z - 1.0;
    let uv = clamp((xz + vec2<f32>(field.x * 0.5)) / field.y, vec2<f32>(0.0), vec2<f32>(last));
    let c0 = min(floor(uv), vec2<f32>(last - 1.0));
    let f = uv - c0;
    let i = vec2<i32>(c0) + vec2<i32>(column, 0);
    var out = vec4<f32>(0.0);
    for (var c = 0u; c < 4u; c += 1u) {
        let corner = vec2<i32>(i32(c & 1u), i32(c >> 1u));
        let wx = select(1.0 - f.x, f.x, (c & 1u) != 0u);
        let wy = select(1.0 - f.y, f.y, (c >> 1u) != 0u);
        out += wx * wy * landuse_texel(i + corner);
    }
    return out;
}

// The land-use shares `[cropland, pasture, built, clearing]` at xz, blended between the fields
// exactly as tints_at blends.
fn landuse_at(params: TerrainParams, xz: vec2<f32>) -> vec4<f32> {
    let a = max(abs(xz.x), abs(xz.y));
    let s = smoothstep(params.inner.w, params.apron.w, a);
    var out = vec4<f32>(0.0);
    for (var k = 0u; k < 2u; k += 1u) {
        let weight = select(1.0 - s, s, k == 1u);
        if weight > 0.0 {
            out += weight * field_landuse(
                select(params.inner, params.apron, k == 1u),
                select(0, i32(params.inner.z), k == 1u),
                xz,
            );
        }
    }
    return out;
}

// One forest texel's packed kind and cover (`material::forest_kind_byte`,
// `material::forest_cover_byte`), two texels to an RGBA texel in the columns after the volcanic
// bytes; `ij` in its field's texels, `outer` the apron.
fn forest_bytes(params: TerrainParams, ij: vec2<i32>, outer: bool) -> vec2<u32> {
    let shares = i32(params.inner.z + params.apron.z);
    let column = ij.x + select(0, i32(params.inner.z), outer);
    let at = vec2<i32>(shares + (shares + 3) / 4 + column / 2, ij.y);
    let t = textureLoad(landuse, at, 0);
    let pair = select(t.xy, t.zw, column % 2 == 1);
    return vec2<u32>(round(pair * 255.0));
}

// A packed kind, weighted by whether the map knows it: (needleleaved share × known, deciduous
// share × known, known).
fn forest_kind(byte: u32) -> vec3<f32> {
    if byte == 0u {
        return vec3<f32>(0.0);
    }
    return vec3<f32>(f32(byte >> 4u) / 15.0, f32((byte & 15u) - 1u) / 14.0, 1.0);
}

// A packed cover, weighted by whether the map holds the stop's cover: (cover × known, known).
fn forest_cover(byte: u32) -> vec2<f32> {
    if byte == 0u {
        return vec2<f32>(0.0);
    }
    return vec2<f32>(f32(byte - 1u) / 254.0, 1.0);
}

// The forest map at a point: its kind (forest_kind's weighting) and its cover (forest_cover's).
struct ForestAt {
    kind: vec3<f32>,
    cover: vec2<f32>,
}

// The forest map at xz: bilinear over the four texels round it in each field, and blended between
// the fields, in one loop as `surface_at` reads the surface.
fn forest_at(params: TerrainParams, xz: vec2<f32>) -> ForestAt {
    let outer = smoothstep(params.inner.w, params.apron.w, max(abs(xz.x), abs(xz.y)));
    var out: ForestAt;
    for (var i = 0u; i < 8u; i++) {
        let apron = i >= 4u;
        let field = select(params.inner, params.apron, apron);
        let last = field.z - 1.0;
        let uv = clamp((xz + vec2<f32>(field.x * 0.5)) / field.y, vec2<f32>(0.0), vec2<f32>(last));
        let first = min(floor(uv), vec2<f32>(last - 1.0));
        let corner = vec2<u32>(i & 1u, (i >> 1u) & 1u);
        let near = select(1.0 - (uv - first), uv - first, corner == vec2<u32>(1u));
        let share = near.x * near.y * select(1.0 - outer, outer, apron);
        if share > 0.0 {
            let bytes = forest_bytes(params, vec2<i32>(first) + vec2<i32>(corner), apron);
            out.kind += share * forest_kind(bytes.x);
            out.cover += share * forest_cover(bytes.y);
        }
    }
    return out;
}

// The canopy cover and colour where the map's closed forest passes the biome's own canopy (the
// constants' docs): `surf.flags.x` raised toward the map's closed share, and the canopy it gains
// in the map's kind of forest's green. Mirrored by `crate::terrain::material::mapped_canopy`.
fn mapped_canopy(surf: Surface, forest: ForestAt) -> vec4<f32> {
    let own = surf.flags.x;
    if forest.cover.y <= 0.0 {
        return vec4<f32>(surf.canopy, own);
    }
    let closed = clamp(forest.cover.x / forest.cover.y / FOREST_CLOSED_COVER, 0.0, 1.0);
    let open_biome = 1.0 - smoothstep(FOREST_RAISE_COVER.x, FOREST_RAISE_COVER.y, own);
    let gain = max(closed - own, 0.0) * forest.cover.y * open_biome;
    if gain <= 0.0 {
        return vec4<f32>(surf.canopy, own);
    }
    var needle = 0.0;
    var deciduous = 0.0;
    if forest.kind.z > 0.0 {
        needle = forest.kind.x / forest.kind.z;
        deciduous = forest.kind.y / forest.kind.z;
    }
    let larch = larch_share(needle, deciduous);
    let green = mix(mix(mix(surf.mangrove, surf.lush, deciduous), surf.conifer, needle), LARCH_LINEAR, larch);
    let cover = own + gain;
    return vec4<f32>(mix(surf.canopy, green, gain / cover), cover);
}

// The larch share of a forest of needleleaved share `needle` and deciduous share `deciduous`:
// its deciduous trees counted broadleaved first (`forests::Forest::larch`).
fn larch_share(needle: f32, deciduous: f32) -> f32 {
    return clamp(deciduous - (1.0 - needle), 0.0, needle);
}

// The canopy colour the forest map's kind turns `surf`'s toward (the constants' docs), from
// forest_at's `kind`. Mirrored by `crate::terrain::material::forest_canopy`.
fn forest_canopy(surf: Surface, kind: vec3<f32>) -> vec3<f32> {
    if kind.z <= 0.0 {
        return surf.canopy;
    }
    let needle = kind.x / kind.z;
    let deciduous = kind.y / kind.z;
    let larch = larch_share(needle, deciduous);
    let own = surf.own_needle;
    let more = max(needle - own, 0.0) / max(1.0 - own, 1e-3);
    let fewer = max(own - needle, 0.0) / max(own, 1e-3);
    var canopy = mix(surf.canopy, surf.conifer, more);
    canopy = mix(canopy, surf.lush, fewer);
    canopy *= 1.0 + DECIDUOUS_LIGHT * (deciduous - larch);
    canopy = mix(canopy, LARCH_LINEAR, larch);
    return mix(surf.canopy, canopy, FOREST_KIND_TINT * kind.z);
}

// How much region-local xz lies in a settlement's clearing (0..1): 1 a few metres inside one of
// the rects in its bucket of the window, fading out at the rect's wobbled edge, 0 elsewhere and
// outside the window (`crate::terrain::clearings::cleared_at` mirrors it without the wobble).
struct SettlementLand {
    cover: vec3<f32>, // village, field, lane
    strip: vec3<f32>, // across-lane distance, strip width, farm key
    // A wall's verge (cells.w 2): crop parcels there turn to grass.
    verge: f32,
    // A landmark's clearing (cells.w 1: a pad, a precinct, the open ground round a ground mark):
    // no field track crosses it.
    open: f32,
    // Such a clearing that is mown lawn (cells.w LAWN_CODE).
    lawn: f32,
    // Such a clearing that is paved (cells.w FORECOURT_CODE).
    forecourt: f32,
    // References in this bucket, populated only within a parcel diagonal of an open landmark.
    parcel_refs: vec2<u32>,
    // References in this bucket, populated only within a parcel diagonal (and the grazing
    // margin) of a village's outline.
    town_refs: vec2<u32>,
    // A city district's paved ground (cells.w 3): how much, its street code
    // (`fabric::Surface::code`) and how far inside its square's edge (m).
    paved: f32,
    street_code: u32,
    paved_inside_m: f32,
    // The paved rect's own axes at xz (OrientedRect::to_local; m): a cemetery's rows run
    // along its first. A ball field's run in from the corner at home plate.
    paved_uv: vec2<f32>,
    // The paved rect's half extents (m) along those axes.
    paved_half: vec2<f32>,
    // A ringed temple city's rings (cells.w 4) over xz: 1 inside its square, and its temple
    // (centre x, z) with the city's axes (cos, sin of its turn).
    ringed: f32,
    ring: vec4<f32>,
    // A bazaar street's rect (cells.w 5) over xz: 1 inside it, and xz in its axes (along it
    // from its middle, across it) with its half length and half width.
    bazaar: f32,
    bazaar_at: vec4<f32>,
}

// Whether a paved rect's code is a soccer or cricket field's, and whether it is a ball field's.
fn is_sport_field(code: u32) -> bool {
    return (code & (COURT | SPORT_FIELD)) == SPORT_FIELD;
}

fn is_ball_field(code: u32) -> bool {
    return (code & (COURT | BALL_FIELD)) == BALL_FIELD && ((code >> 4u) & 0xfu) == 12u;
}

fn settlement_clearing(xz: vec2<f32>) -> SettlementLand {
    var land: SettlementLand;
    let head = terrain_patch(CLEARING_SLOT);
    if head.cells.x == 0u {
        return land;
    }
    let n = i32(head.morph.w);
    let b = vec2<i32>(floor((xz - head.morph.xy) / head.morph.z));
    if b.x < 0 || b.y < 0 || b.x >= n || b.y >= n {
        return land;
    }
    let bucket = u32(b.y * n + b.x);
    var packed = patch_cell(CLEARING_SLOT + 1u + bucket / 4u, bucket % 4u);
    let subs = CLEARING_SLOT + 1u + CLEARING_BUCKET_SLOTS;
    if (packed & 0xffffu) == 0xffffu {
        // A busy bucket (a metro's car parks), split: the sub-bucket's own list.
        let corner = head.morph.xy + vec2<f32>(b) * head.morph.z;
        let s = min(vec2<u32>(floor((xz - corner) / (head.morph.z / f32(CLEARING_SUB)))), vec2<u32>(CLEARING_SUB - 1u));
        let e = (packed >> 16u) * CLEARING_SUB * CLEARING_SUB + s.y * CLEARING_SUB + s.x;
        packed = patch_cell(subs + e / 4u, e % 4u);
    }
    let count = packed & 0xffffu;
    if count == 0u {
        return land;
    }
    let start = packed >> 16u;
    let refs = subs + CLEARING_SUB_SLOTS;
    let rects = refs + CLEARING_REF_SLOTS;
    let wander = brushes(
        xz,
        vec4<f32>(CLEARING_WOBBLE_SCALE_M, CLEARING_SWING_SCALE_M, CLEARING_SWING_SCALE_M / 3.0, 1.0),
        vec4<u32>(0x5e771eu, 0x9a1d5eu, 0x9a1d5fu, 0u),
        vec4<f32>(CLEARING_WOBBLE_M, 0.7, 0.3, 0.0),
    );
    let wobble = wander.x;
    // `k` steps before the body: stepped by a `for` past a `continue`, it stayed 0 for good on
    // Mesa's software renderer (London 1820, 2026-12-24).
    var k = 0u;
    while k < count {
        let r = start + k;
        k += 1u;
        let i = patch_cell(refs + r / 4u, r % 4u);
        let rect = terrain_patch(rects + i);
        let d = xz - rect.morph.xy;
        if rect.cells.w == OUTLINE_CODE {
            let fade = clearing_fade(length(d) - outline_radius(rect.cells, rect.morph.z, d) + wobble);
            land.cover.x = max(land.cover.x, fade);
            if length(d) <= rect.morph.z + TOWN_PARCEL_MARGIN_M + MAX_PARCEL_DIAGONAL_M {
                land.town_refs = vec2<u32>(start, count);
            }
            continue;
        }
        let c = bitcast<f32>(rect.cells.x);
        let s = bitcast<f32>(rect.cells.y);
        // OrientedRect::to_local.
        let uv = vec2<f32>(d.x * c - d.y * s, d.x * s + d.y * c);
        let out = abs(uv) - rect.morph.zw;
        var dist = max(out.x, out.y);
        // A plain clearing has no lane (cells.z 0); a district's cells.z is its street code, and
        // no field's strip width has the bits 3 (a denormal).
        if rect.cells.z == 0u || rect.cells.w == 3u {
            // A landmark's wide clearing (a precinct) also wanders on the scale of its size,
            // so the desert or grass it leaves has no ruled edge.
            let wide = max(min(rect.morph.z, rect.morph.w) - CLEARING_WIDE_M, 0.0);
            var swing = 0.0;
            if rect.cells.w != 0u && wide > 0.0 && dist > -2.0 * CLEARING_SWING_M && dist < 2.0 * CLEARING_SWING_M {
                // Inward only: the trees keep off the rectangle itself
                // (`SettlementField::in_crown_reach`), so painted bare ground swung out past it
                // would carry them.
                swing = min(CLEARING_SWING_SHARE * wide, CLEARING_SWING_M)
                    * (0.5 + 0.5 * (wander.y + wander.z));
            }
            if rect.cells.w == 5u {
                if dist <= 0.0 {
                    land.bazaar = 1.0;
                    land.bazaar_at = vec4<f32>(uv, rect.morph.zw);
                }
            } else if rect.cells.w == 4u {
                if dist <= 0.0 {
                    land.ringed = 1.0;
                    land.ring = vec4<f32>(rect.morph.xy, c, s);
                }
            } else if rect.cells.w == 3u {
                let sport = is_sport_field(rect.cells.z);
                if sport && (rect.cells.z & SPORT_CRICKET) != 0u && min(rect.morph.z, rect.morph.w) >= CRICKET_OVAL_M {
                    // A cricket ground is the oval in its rect.
                    let at = length(uv / rect.morph.zw);
                    dist = at * (at - 1.0) / max(length(uv / (rect.morph.zw * rect.morph.zw)), 1e-5);
                }
                // Districts tile the city edge to edge: no wobble, the nearer edge wins. A rect
                // laid over its district (a green street, STREET_OVER) wins wherever it reaches,
                // and no district takes its ground back.
                let fade = clearing_fade(dist - CLEARING_FADE_M);
                let over = (rect.cells.z & STREET_OVER) != 0u;
                let held = (land.street_code & STREET_OVER) != 0u && land.paved >= 1.0;
                // Courts keep their lines where a playground or a lawn is mapped over them.
                let courts = (land.street_code & COURT) != 0u && (rect.cells.z & COURT) == 0u;
                // A soccer or cricket field keeps its lines under all but courts, a ball field
                // and a smaller such field, and never covers a ball field's infield.
                let larger = rect.morph.z * rect.morph.w >= land.paved_half.x * land.paved_half.y;
                let fields = held && select(
                    is_sport_field(land.street_code) && (rect.cells.z & (COURT | BALL_FIELD)) == 0u,
                    is_ball_field(land.street_code) || (is_sport_field(land.street_code) && larger),
                    sport,
                );
                if (over && dist <= 0.0 && !courts && !fields)
                    || (!held && (fade > land.paved || (fade >= 1.0 && -dist > land.paved_inside_m))) {
                    land.paved = fade;
                    land.street_code = rect.cells.z;
                    land.paved_inside_m = -dist;
                    land.paved_uv = uv;
                    land.paved_half = rect.morph.zw;
                    if (rect.cells.z & (COURT | BALL_FIELD)) == BALL_FIELD {
                        // Its paint starts at home plate's corner.
                        let end = vec2<bool>((rect.cells.z & BALL_FAR_END) != 0u, (rect.cells.z & BALL_RIGHT) != 0u);
                        land.paved_uv = rect.morph.zw - uv * select(vec2<f32>(-1.0), vec2<f32>(1.0), end);
                    }
                }
            } else if rect.cells.w == 2u {
                land.verge = max(land.verge, clearing_fade(dist + wobble));
            } else {
                let fade = clearing_fade(dist + wobble + swing);
                land.cover.x = max(land.cover.x, fade);
                if rect.cells.w == 1u || rect.cells.w == LAWN_CODE || rect.cells.w == FORECOURT_CODE {
                    land.open = max(land.open, fade);
                    if rect.cells.w == LAWN_CODE {
                        land.lawn = max(land.lawn, fade);
                    } else if rect.cells.w == FORECOURT_CODE {
                        land.forecourt = max(land.forecourt, fade);
                    }
                    if dist <= MAX_PARCEL_DIAGONAL_M {
                        land.parcel_refs = vec2<u32>(start, count);
                    }
                }
            }
        } else {
            let lane = bitcast<f32>(rect.cells.z);
            let strip = bitcast<f32>(rect.cells.w);
            // A field track (strip 0) is a lane alone, out across the painted fields.
            let field = select(0.0, 1.0 - smoothstep(-1.5, 0.0, dist), strip > 0.0);
            if field > land.cover.y {
                land.cover.y = field;
                land.strip = vec3<f32>(uv.y, strip, floor(rect.morph.x / 10.0));
            }
            // YARD_M from the first strip back to the last house.
            if uv.x >= -rect.morph.z - 34.0 && uv.x <= rect.morph.z {
                land.cover.z = max(land.cover.z, 1.0 - smoothstep(0.35 * lane, 0.65 * lane, abs(uv.y)));
                // The fields stop at a track's grass verges (its rect's width, where the crops
                // and trees keep off), so it runs between them, not over them.
                if strip <= 0.0 {
                    let verge = 1.0 - smoothstep(rect.morph.w, rect.morph.w + TRACK_VERGE_FADE_M, abs(uv.y));
                    land.cover.x = max(land.cover.x, verge);
                }
            }
        }
    }
    return land;
}

// A village outline's radius (m) along `d` from its centre: the straight reading between the two
// sectors round its bearing (Outline::radius_toward).
fn outline_radius(cells: vec4<u32>, far_m: f32, d: vec2<f32>) -> f32 {
    let n = f32(OUTLINE_SECTORS);
    let t = fract(atan2(d.y, d.x) / (2.0 * PI) + 1.0) * n;
    let i = min(u32(floor(t)), OUTLINE_SECTORS - 1u);
    let j = (i + 1u) % OUTLINE_SECTORS;
    let a = f32((cells[i / 4u] >> (8u * (i % 4u))) & 0xffu);
    let b = f32((cells[j / 4u] >> (8u * (j % 4u))) & 0xffu);
    return mix(a, b, fract(t)) * far_m / 255.0;
}

// The clearing's fade by the signed distance outside a rect (m): 1 CLEARING_FADE_M inside it,
// 0 at its edge.
fn clearing_fade(out_m: f32) -> f32 {
    return 1.0 - smoothstep(-CLEARING_FADE_M, 0.0, out_m);
}

// A unit hash of a parcel or block (0..1).
fn unit_hash(cell: vec2<i32>, seed: u32) -> f32 {
    return f32(hash3(vec3<i32>(cell, 0), seed) >> 8u) / 16777216.0;
}

// parcels::parcel_hash. Arithmetic shift rounds negative coordinates down too.
fn parcel_hash(keyed: vec2<i32>) -> f32 {
    let h = unit_hash(keyed, 0x51a7e7u);
    let group = keyed >> vec2<u32>(2u);
    return select(unit_hash(group, 0x51a7e8u), h / 0.0625, h < 0.0625);
}

struct Fields {
    // The farmed colour, and how much of the ground it covers (0 where the parcel is left).
    colour: vec3<f32>,
    weight: f32,
    // How much of the farmed ground is bare tilled soil (the rest is grass or crops).
    tilled: f32,
    // How much of it is under a crop, tilled or grown.
    crop: f32,
    // What the land use leaves of the canopy cover: none on a farmed parcel, and on a wild one
    // enough that the parcels together keep 1 - clearing, as the trees do
    // (`timefly_core::vegetation::place::clearing_factor`).
    cover: f32,
}

// How much of a pixel `footprint` metres across at region-local `xz` the ground marks cover
// (0..1 each): x the paler ground of a stroke's line (its half-width going from cells.x at its
// start to cells.y at its end) or a fill's triangle, softened over the pixel and scaled by the
// mark's strength (cells.z); y a painted canal's water (cells.w 2, its half-width cells.x) and
// z its quays' stone edges (cells.y wide past the water), w exposed chalk (cells.w 3).
// A line thinner than the pixel shows
// as its share of it, so a figure or a canal fades rather than shimmers with range
// (`crate::terrain::marks::covers_at` mirrors it, but for `dug`). Where real water is `dug` for a
// bridge, a canal as wide as it isn't painted too: it showed past the quays as a green stripe
// (the Rialto, 2026-12-23). The narrow ones that run into it still are.
struct GroundMarks {
    cover: vec4<f32>,
    // How far the painted water is a lake's (`POND_WATER`), not a canal's.
    pond: f32,
}

fn ground_marks(xz: vec2<f32>, footprint: f32, dug: bool) -> GroundMarks {
    let none = GroundMarks(vec4<f32>(0.0), 0.0);
    let head = terrain_patch(MARK_SLOT);
    if head.cells.x == 0u {
        return none;
    }
    let n = i32(head.morph.w);
    let b = vec2<i32>(floor((xz - head.morph.xy) / head.morph.z));
    if b.x < 0 || b.y < 0 || b.x >= n || b.y >= n {
        return none;
    }
    let bucket = u32(b.y * n + b.x);
    var packed = patch_cell(MARK_SLOT + 1u + bucket / 4u, bucket % 4u);
    let subs = MARK_SLOT + 1u + MARK_BUCKET_SLOTS;
    if (packed & 0xffffu) == 0xffffu {
        // A busy bucket, split: the sub-bucket's own list.
        let corner = head.morph.xy + vec2<f32>(b) * head.morph.z;
        let s = min(vec2<u32>(floor((xz - corner) / (head.morph.z / f32(MARK_SUB)))), vec2<u32>(MARK_SUB - 1u));
        let e = (packed >> 16u) * MARK_SUB * MARK_SUB + s.y * MARK_SUB + s.x;
        packed = patch_cell(subs + e / 4u, e % 4u);
    }
    let count = packed & 0xffffu;
    if count == 0u {
        return none;
    }
    let start = packed >> 16u;
    let refs = subs + MARK_SUB_SLOTS;
    let marks = refs + MARK_REF_SLOTS;
    let aa = max(0.5 * footprint, 0.05);
    var cover = vec4<f32>(0.0);
    var fill = 0.0;
    var pond = 0.0;
    var k = 0u;
    while k < count {
        let r = start + k;
        k += 1u;
        let i = patch_cell(refs + r / 4u, r % 4u);
        let m = terrain_patch(marks + i);
        let a = m.morph.xy;
        let e = m.morph.zw - a;
        if m.cells.w == 2u {
            let t = clamp(dot(xz - a, e) / max(dot(e, e), 1e-6), 0.0, 1.0);
            let d = length(xz - (a + e * t));
            let half = mix(bitcast<f32>(m.cells.x), bitcast<f32>(m.cells.z), t);
            if dug && half > DUG_CANAL_HALF_M { continue; }
            let outer = half + bitcast<f32>(m.cells.y);
            let water = clamp((half + aa - d) / (2.0 * aa), 0.0, 1.0) * min(half / aa, 1.0);
            let edge = clamp((outer + aa - d) / (2.0 * aa), 0.0, 1.0) * min(outer / aa, 1.0);
            cover.y = max(cover.y, water);
            if water > 0.0 {
                pond = max(pond, smoothstep(POND_HALF_M.x, POND_HALF_M.y, half));
            }
            cover.z = max(cover.z, max(edge - water, 0.0));
        } else if m.cells.w == 0u {
            let t = clamp(dot(xz - a, e) / max(dot(e, e), 1e-6), 0.0, 1.0);
            let half = mix(bitcast<f32>(m.cells.x), bitcast<f32>(m.cells.y), t);
            let d = length(xz - (a + e * t));
            cover.x = max(cover.x, bitcast<f32>(m.cells.z)
                * clamp((half + aa - d) / (2.0 * aa), 0.0, 1.0) * min(half / aa, 1.0));
        } else {
            let c = vec2<f32>(bitcast<f32>(m.cells.x), bitcast<f32>(m.cells.y));
            let bb = m.morph.zw;
            let e1 = c - bb;
            let e2 = a - c;
            let out = max(
                max(
                    dot(xz - a, vec2<f32>(e.y, -e.x)) / max(length(e), 1e-6),
                    dot(xz - bb, vec2<f32>(e1.y, -e1.x)) / max(length(e1), 1e-6),
                ),
                dot(xz - c, vec2<f32>(e2.y, -e2.x)) / max(length(e2), 1e-6),
            );
            // Adjacent triangles share the pixel at their common edge. Sum
            // their coverage up to one filled area, keeping strokes independent.
            let strength = bitcast<f32>(m.cells.z);
            let coverage = strength * clamp((aa - out) / (2.0 * aa), 0.0, 1.0);
            if m.cells.w == 3u {
                cover.w = min(1.0, cover.w + coverage);
            } else {
                fill = min(strength, fill + coverage);
            }
        }
    }
    cover.x = max(cover.x, fill);
    // A quay edge never paints over another canal's water.
    cover.z = min(cover.z, 1.0 - cover.y);
    return GroundMarks(cover, pond);
}

// A golf course's ground at xz (terrain/golf.rs): `rgb` its colour, `a` how far it covers the
// pixel whatever lies there (the mown ground, the hazards and a collar of rough); `rough` how far
// its rough reaches over open land; and the shares of sand and water. Of a tank circuit, the
// share of dirt and how deep in it the pixel's rut is.
struct Golf {
    ground: vec4<f32>,
    rough: f32,
    sand: f32,
    water: f32,
    dirt: f32,
    rut: f32,
}

fn golf_ground(xz: vec2<f32>, footprint: f32) -> Golf {
    var out = Golf(vec4<f32>(GOLF_ROUGH, 0.0), 0.0, 0.0, 0.0, 0.0, 0.0);
    let head = terrain_patch(GOLF_SLOT);
    if head.cells.x == 0u {
        return out;
    }
    let n = i32(head.morph.w);
    let b = vec2<i32>(floor((xz - head.morph.xy) / head.morph.z));
    if b.x < 0 || b.y < 0 || b.x >= n || b.y >= n {
        return out;
    }
    let bucket = u32(b.y * n + b.x);
    let packed = patch_cell(GOLF_SLOT + 1u + bucket / 4u, bucket % 4u);
    let count = packed & 0xffffu;
    if count == 0u {
        return out;
    }
    let start = packed >> 16u;
    let refs = GOLF_SLOT + 1u + GOLF_BUCKET_SLOTS;
    let strokes = refs + GOLF_REF_SLOTS;
    let aa = max(0.5 * footprint, 0.15);
    // The rough's edge wanders, so a course doesn't lie in the land as a row of capsules.
    let rough_n = brushes(
        xz, vec4<f32>(31.0, 6.0, 1.0, 1.0), vec4<u32>(0x601fu, 0x601eu, 0u, 0u),
        vec4<f32>(9.0, 0.10 * octave_weight(footprint, 6.0), 0.0, 0.0),
    );
    let wander = rough_n.x;
    var collar = 0.0;
    var fairway = 0.0;
    var band = 0.0;
    var fine = vec2<f32>(0.0);
    var tracks = 1e6;
    var dirt_ready = false;
    var dirt_n = vec4<f32>(0.0);
    var k = 0u;
    while k < count {
        let r = start + k;
        k += 1u;
        let s = terrain_patch(strokes + patch_cell(refs + r / 4u, r % 4u));
        let a = s.morph.xy;
        let e = s.morph.zw - a;
        let t = clamp(dot(xz - a, e) / max(dot(e, e), 1e-6), 0.0, 1.0);
        let half = mix(bitcast<f32>(s.cells.x), bitcast<f32>(s.cells.y), t);
        let off = xz - (a + e * t);
        let d = length(off) - half;
        // A shape thinner than the pixel shows as its share of it.
        let share = clamp((aa - d) / (2.0 * aa), 0.0, 1.0) * min(half / aa, 1.0);
        let reach = bitcast<f32>(s.cells.z);
        if reach > 0.0 {
            out.rough = max(out.rough, 1.0 - smoothstep(0.55 * reach, reach, d + wander));
            collar = max(collar, 1.0 - smoothstep(GOLF_COLLAR_M.x, GOLF_COLLAR_M.y, d + 0.3 * wander));
        }
        switch s.cells.w {
            case 0u: {
                if share > fairway {
                    fairway = share;
                    // The bands run along the fairway, counted from its middle.
                    let side = dot(xz - a, vec2<f32>(-e.y, e.x)) / max(length(e), 1e-3);
                    band = sin(3.14159 * side / GOLF_BAND_M);
                }
            }
            case 1u: { fine.x = max(fine.x, share); }
            case 2u: { fine.y = max(fine.y, share); }
            case 3u: { out.sand = max(out.sand, share); }
            case 4u: { out.water = max(out.water, share); }
            case 6u: {
                // Its edge is ragged, where tanks swung wide.
                if !dirt_ready {
                    dirt_n = brushes(
                        xz, vec4<f32>(7.0, 1.7, 23.0, 1.0), vec4<u32>(0x6020u, 0x6021u, 0x6022u, 0u),
                        vec4<f32>(1.6, 0.5, 1.5, 0.0),
                    );
                    dirt_ready = true;
                }
                let ragged = d + dirt_n.x + dirt_n.y;
                out.dirt = max(out.dirt, clamp((aa + 0.5 - ragged) / (2.0 * aa + 1.0), 0.0, 1.0));
                tracks = min(tracks, length(off));
            }
            // A paddock's meadow (golf.rs, Shape::Meadow): its rough and collar alone.
            default: {}
        }
    }
    let seen = octave_weight(footprint, GOLF_BAND_M) * f32(head.cells.z);
    let mown = GOLF_FAIRWAY * (1.0 + GOLF_BAND_TONE * clamp(3.0 * band, -1.0, 1.0) * seen);
    var c = GOLF_ROUGH * (1.0 + rough_n.y);
    c = mix(c, mown, fairway);
    c = mix(c, mix(GOLF_FAIRWAY, GOLF_GREEN, 0.35), fine.y);
    // A green lies over its fairway, inside a fringe of it; the hazards lie over both.
    c = mix(c, GOLF_GREEN, fine.x);
    out.water *= 1.0 - fine.x;
    out.sand *= (1.0 - fine.x) * (1.0 - out.water);
    c = mix(c, GOLF_SAND, out.sand);
    if out.dirt > 0.0 {
        // A pair of ruts under the column's tracks, and older ones that wander beside them.
        let old = tracks + dirt_n.z;
        let fresh = smoothstep(0.42, 0.24, abs(tracks - DIRT_RUT_M));
        let worn = smoothstep(0.4, 0.15, abs(old - 2.0 * DIRT_RUT_M));
        out.rut = max(fresh, 0.55 * worn) * octave_weight(footprint, 1.5);
    }
    let shapes = max(max(fairway, max(fine.x, fine.y)), max(out.sand, out.water));
    out.ground = vec4<f32>(c, max(collar, shapes));
    return out;
}

// The roofscape of built-over ground at xz (city fabric, far band; the land use's built share,
// which a city's footprint raises and HYDE gives for the modern towns): blocks of houses
// between streets, each district's blocks turned their own way, each house's roof its own
// colour, its ridge darker. As the pixel footprint outgrows the houses and then the streets,
// the colour fades to their mean, so a city reads from the air without sparkle. Returns the
// colour and its weight.
// Where a ringed temple city's pixel lies in its plan (`ring_cell`): how much street covers it,
// whether it is in the temple's court, its block, and where in the block (m along it from its
// start, and across it from the band's inner street).
struct RingCell {
    street: f32,
    court: f32,
    block: vec2<i32>,
    along: f32,
    across: f32,
}

// `uv` (m east and south of the temple, in the city's axes) in a ringed city's plan, as
// `temple_town::city_ring_blocks` lays it: square bands of two house rows back to back between
// car streets, the north and south sides running out over the corners, each side cut by the
// axial street and evenly by cross lanes about every RING_BLOCK_M.
fn ring_cell(uv: vec2<f32>, footprint: f32) -> RingCell {
    var out: RingCell;
    let a = abs(uv);
    let r = max(a.x, a.y);
    out.court = 1.0 - smoothstep(RING_COURT_HALF_M - 2.0, RING_COURT_HALF_M, r);
    let pitch = 2.0 * RING_HOUSE_DEPTH_M + RING_CAR_STREET_M;
    // The car streets' middles: the first just outside the court's wall, then every pitch.
    let s = r - RING_COURT_HALF_M - 0.5 * RING_CAR_STREET_M;
    var street = aa_line(abs(s - round(s / pitch) * pitch), RING_CAR_STREET_M, footprint)
        * step(RING_COURT_HALF_M, r);
    street = max(street, aa_line(min(a.x, a.y), RING_AXIAL_STREET_M, footprint) * step(RING_COURT_HALF_M, r));
    let first = RING_COURT_HALF_M + RING_CAR_STREET_M;
    let k = max(floor((r - first) / pitch), 0.0);
    let inner = first + k * pitch;
    // North and south sides take the band's corners.
    let ns = a.y >= inner;
    let along = select(a.y, a.x, ns);
    let reach = select(inner, inner + 2.0 * RING_HOUSE_DEPTH_M, ns);
    let gap = 0.5 * RING_AXIAL_STREET_M;
    let len = reach - gap;
    let n = max(round((len + RING_CROSS_LANE_M) / (RING_BLOCK_M + RING_CROSS_LANE_M)), 1.0);
    let step_m = (len + RING_CROSS_LANE_M) / n;
    let t = along - gap;
    let i = floor(t / step_m);
    let f = t - i * step_m;
    // The lane closing block i, the last block's none.
    let lane = aa_line(abs(f - (step_m - 0.5 * RING_CROSS_LANE_M)), RING_CROSS_LANE_M, footprint)
        * step(i, n - 2.0);
    out.street = max(street, lane);
    out.block = vec2<i32>(
        i32(k) * 8 + select(0, 4, ns) + select(0, 2, uv.x < 0.0) + select(0, 1, uv.y < 0.0),
        i32(i),
    );
    out.along = f;
    out.across = select(a.x, a.y, ns) - inner;
    return out;
}

// Where a pixel lies on a bazaar street (`bazaar_cell`): how much open street and how much
// pavilion roof covers it, and which pavilion (its side, and its index from the gateway).
struct BazaarCell {
    street: f32,
    roof: f32,
    bay: vec2<i32>,
}

// `at` (a bazaar street's rect's `bazaar_at`) on the street as `temple_town::colonnades` lays
// it: the open street down the middle, the pavilions in a row along each side from
// BAZAAR_START_M, BAZAAR_GAP_M apart, as many as fit, and the clear ground beyond them.
fn bazaar_cell(at: vec4<f32>, footprint: f32) -> BazaarCell {
    var out: BazaarCell;
    let length = 2.0 * at.z;
    let half_open = at.w - BAZAAR_DEPTH_M - BAZAAR_CLEAR_M;
    let across = abs(at.y);
    out.street = 1.0 - smoothstep(half_open - 0.5 * footprint, half_open + 0.5 * footprint, across);
    let run = length - BAZAAR_START_M;
    let n = floor((run + BAZAAR_GAP_M) / (BAZAAR_BAY_M + BAZAAR_GAP_M));
    if n < 1.0 {
        return out;
    }
    let step_m = (run + BAZAAR_GAP_M) / n;
    let t = at.x + at.z - BAZAAR_START_M;
    let i = floor(t / step_m);
    let f = t - i * step_m;
    let bay = step_m - BAZAAR_GAP_M;
    let along = aa_line(abs(f - 0.5 * bay), bay, footprint) * step(0.0, i) * step(i, n - 1.0);
    let deep = aa_line(abs(across - half_open - 0.5 * BAZAAR_DEPTH_M), BAZAAR_DEPTH_M, footprint);
    out.roof = along * deep;
    out.bay = vec2<i32>(select(0, 1, at.y < 0.0), i32(i));
    return out;
}

// The brushes a town's ground is painted with: `roofs` its outline's edge and its quarters' and
// roofs' tones (`town_at`), `lawns` a lawn's mown patches, its tone and the wear on all its ground
// (`garden_lots`, `city_ground`).
struct TownBrushes {
    roofs: vec3<f32>,
    lawns: vec3<f32>,
}

fn town_brushes(xz: vec2<f32>) -> TownBrushes {
    let roof_scales = vec3<f32>(180.0, 900.0, 44.0);
    let roof_seeds = vec3<u32>(0x70a1u, 0x70a7u, 0x70b2u);
    let lawn_scales = vec3<f32>(7.0, 40.0, 6.0);
    let lawn_seeds = vec3<u32>(0x5ab5u, 0x5ab4u, 0x57e7u);
    var roofs = vec3<f32>(0.0);
    var lawns = vec3<f32>(0.0);
    for (var i = 0u; i < 6u; i += 1u) {
        let j = select(i - 3u, i, i < 3u);
        let scale = select(lawn_scales[j], roof_scales[j], i < 3u);
        let seed = select(lawn_seeds[j], roof_seeds[j], i < 3u);
        let v = brush(xz, scale, seed);
        if i < 3u {
            roofs[i] = v;
        } else {
            lawns[i - 3u] = v;
        }
    }
    return TownBrushes(roofs, lawns);
}

fn town_weight(roofs: vec3<f32>, built: f32) -> f32 {
    return smoothstep(TOWN_BUILT.x, TOWN_BUILT.y, built + 0.12 * roofs.x);
}

fn town_at(
    xz: vec2<f32>,
    roofs: vec3<f32>,
    wander: mat2x2<f32>,
    built: f32,
    footprint: f32,
    land: SettlementLand,
    camera_distance: f32,
    streets: f32,
) -> vec4<f32> {
    let ringed = land.ringed;
    let ring = land.ring;
    let weight = town_weight(roofs, built);
    if weight <= 0.0 {
        return vec4<f32>(0.0);
    }
    // The era's palette: historic roofs, or a present-day city's (METRO_ROOF_GRAVEL above).
    let metro = look.plants.w;
    let roof_tile = mix(ROOF_TILE, METRO_ROOF_LIGHT, metro);
    let roof_slate = mix(ROOF_SLATE, METRO_ROOF_TAR, metro);
    let roof_brown = mix(ROOF_BROWN, METRO_ROOF_GRAVEL, metro);
    let street_tone = mix(STREET, METRO_STREET, metro);
    let yard_tone = mix(YARD, METRO_YARD, metro);
    // Quarters differ a little in tone, so the mass of roofs isn't one flat sheet from afar.
    let quarter = 1.0 + 0.14 * roofs.y;
    let mean_roof = 0.4 * roof_tile + 0.3 * roof_slate + 0.3 * roof_brown;
    let street_share = TOWN_STREET_M * (TOWN_BLOCK_M.x + TOWN_BLOCK_M.y)
        / (TOWN_BLOCK_M.x * TOWN_BLOCK_M.y);
    let yard_share = TOWN_YARD_M / TOWN_BLOCK_M.y;
    let mean = mix(mix(mean_roof, yard_tone, yard_share), street_tone, street_share) * quarter;
    if land.bazaar > 0.0 {
        // A bazaar street: its open street, its colonnades' flat roofs, and the bare ground the
        // houses leave beside them (`fabric::bazaars`).
        let bc = bazaar_cell(land.bazaar_at, footprint);
        let roof = BAZAAR_ROOF * (0.9 + 0.18 * unit_hash(bc.bay, 0x70d1u)) * quarter;
        var colour = mix(BAZAAR_STREET * quarter, roof, bc.roof);
        colour = mix(colour, BAZAAR_STREET * quarter, bc.street);
        colour = mix(mean, colour, octave_weight(footprint, BAZAAR_DEPTH_M));
        return vec4<f32>(colour, weight);
    }
    if ringed > 0.0 {
        // A ringed temple city: the roofs in its rings' blocks, its streets where its houses
        // leave them, and the temple's court open (`fabric::rings`).
        let d = xz - ring.xy;
        let rc = ring_cell(vec2<f32>(d.x * ring.z - d.y * ring.w, d.x * ring.w + d.y * ring.z), footprint);
        // Two rows of houses back to back, each its frontage along the street.
        let back = select(0, 1, rc.across > RING_HOUSE_DEPTH_M);
        let house = vec2<i32>(i32(floor(rc.along / RING_HOUSE_M)), back);
        let house_cell = rc.block * 64 + house;
        let ring_seeds = vec4<u32>(0x70c1u, 0x70c2u, 0x70c3u, 0x70c4u);
        var rh = vec4<f32>(0.0);
        for (var i = 0u; i < 4u; i += 1u) {
            rh[i] = unit_hash(select(house_cell, rc.block, i < 2u), ring_seeds[i]);
        }
        let bh = rh.x;
        let block_roof = mix(
            select(select(roof_brown, roof_slate, bh < 0.7), roof_tile, bh < 0.4),
            mean_roof,
            0.45,
        ) * (0.88 + 0.22 * rh.y) * quarter;
        let h = rh.z;
        var roof = select(select(roof_brown, roof_slate, h < 0.75), roof_tile, h < 0.5);
        roof = mix(roof, block_roof, 0.5) * (0.8 + 0.35 * rh.w) * quarter;
        var colour = mix(block_roof, roof, octave_weight(footprint, RING_HOUSE_M));
        colour = mix(mean, colour, octave_weight(footprint, 2.0 * RING_HOUSE_DEPTH_M));
        colour = mix(colour, street_tone, rc.street * TOWN_STREET_STRENGTH);
        colour = mix(colour, RING_COURT * quarter, rc.court);
        return vec4<f32>(colour, weight);
    }
    // A surveyed road grid and a second grid of roofs and lanes crossing
    // it read as brickwork. Keep the quarter's tone and finer grain between
    // the real streets, even where the survey includes no buildings.
    let ground = mix(mean, METRO_ROOF_TAR * quarter, 0.63)
        * (1.0 + 0.22 * roofs.z);
    if streets >= 1.0 {
        return vec4<f32>(ground, weight);
    }
    // In a district with its own pavement, the painted lanes would run
    // diagonally through the real streets. Bring them back beyond the district.
    let pavement = land.paved * (1.0 - smoothstep(TOWN_NEAR_M.y, 2100.0, camera_distance));
    let street_strength = TOWN_STREET_STRENGTH * (1.0 - pavement);
    let p = xz + wander * TOWN_STREET_WARP_M;
    // The main streets: along most of the districts' edges, wide enough to read from high up;
    // an edge's stretch is left out now and then, so they don't close into a grid.
    let district = vec2<i32>(floor(p / TOWN_DISTRICT_M));
    let dp = fract(p / TOWN_DISTRICT_M) * TOWN_DISTRICT_M;
    let to_x = min(dp.x, TOWN_DISTRICT_M - dp.x);
    let to_z = min(dp.y, TOWN_DISTRICT_M - dp.y);
    let blocks_seen = octave_weight(footprint, TOWN_BLOCK_M.y);
    var keep = vec2<f32>(0.0);
    var angle_h = 0.0;
    let dist_count = select(2u, 3u, blocks_seen > 0.0);
    for (var i = 0u; i < dist_count; i += 1u) {
        var cell = district;
        var seed = 0x70a4u;
        if i == 0u {
            cell += vec2<i32>(select(0, 1, dp.x > 0.5 * TOWN_DISTRICT_M), 0);
            seed = 0x70adu;
        } else if i == 1u {
            cell += vec2<i32>(0, select(0, 1, dp.y > 0.5 * TOWN_DISTRICT_M));
            seed = 0x70aeu;
        }
        let v = unit_hash(cell, seed);
        if i == 0u {
            keep.x = select(0.0, 1.0, v < 0.7);
        } else if i == 1u {
            keep.y = select(0.0, 1.0, v < 0.7);
        } else {
            angle_h = v;
        }
    }
    let main = max(
        aa_line(to_x, TOWN_MAIN_STREET_M, footprint) * keep.x,
        aa_line(to_z, TOWN_MAIN_STREET_M, footprint) * keep.y,
    ) * street_strength;
    if blocks_seen <= 0.0 {
        return vec4<f32>(mix(mix(mean, street_tone, main), ground, streets), weight);
    }
    let angle = (angle_h - 0.5) * 1.2;
    let axis = vec2<f32>(cos(angle), sin(angle));
    let q = vec2<f32>(dot(p, axis), dot(p, vec2<f32>(-axis.y, axis.x)));
    // Rows of blocks, each row's blocks their own length and set off from the next row's, so
    // the cross lanes jog instead of running straight through.
    let row = i32(floor(q.y / TOWN_BLOCK_M.y));
    let row_key = vec2<i32>(row, district.x * 977 + district.y);
    let row_seeds = vec3<u32>(0x70afu, 0x70b0u, 0x70b1u);
    var row_hash = vec3<f32>(0.0);
    for (var i = 0u; i < 3u; i += 1u) {
        row_hash[i] = unit_hash(row_key, row_seeds[i]);
    }
    let block_len = TOWN_BLOCK_M.x * (0.6 + 0.8 * row_hash.x);
    let shift = block_len * row_hash.y;
    let size = vec2<f32>(block_len, TOWN_BLOCK_M.y);
    let bq = vec2<f32>((q.x + shift) / block_len, q.y / TOWN_BLOCK_M.y);
    let block = vec2<i32>(floor(bq)) + vec2<i32>(0, district.x * 7919 + district.y * 104729);
    let f = fract(bq) * size;
    let lane = TOWN_STREET_M * (0.6 + 0.6 * row_hash.z);
    let to_street = min(min(f.x, size.x - f.x), min(f.y, size.y - f.y));
    let street = aa_line(to_street, lane, footprint) * street_strength;
    // Two rows of houses back to back along the block's long sides.
    let back = select(0, 1, f.y > 0.5 * TOWN_BLOCK_M.y);
    let house = vec2<i32>(i32(floor(f.x / TOWN_HOUSE_M)), back);
    let house_cell = block * 64 + house;
    let block_seeds = vec3<u32>(0x70a9u, 0x70aau, 0x70a8u);
    let house_seeds = vec2<u32>(0x70a5u, 0x70a6u);
    var block_hash = vec3<f32>(0.0);
    var house_hash = vec2<f32>(0.0);
    for (var i = 0u; i < 5u; i += 1u) {
        let cell = select(house_cell, block, i < 3u);
        let seed = select(house_seeds[select(0u, i - 3u, i >= 3u)], block_seeds[min(i, 2u)], i < 3u);
        let v = unit_hash(cell, seed);
        if i < 3u {
            block_hash[i] = v;
        } else {
            house_hash[i - 3u] = v;
        }
    }
    // Each block's roofs lean to one material (a row rebuilt at once, a parish of slate), so
    // blocks read apart before their houses do.
    let bh = block_hash.x;
    let block_roof = mix(
        select(select(roof_brown, roof_slate, bh < 0.7), roof_tile, bh < 0.4),
        mean_roof,
        0.45,
    ) * (0.88 + 0.22 * block_hash.y) * quarter;
    let garden = select(0.0, 1.0, block_hash.z < 0.7);
    var block_mean = mix(mix(block_roof, mean_roof * quarter, 0.35), yard_tone * quarter, yard_share * garden);
    let h = house_hash.x;
    var roof = select(select(roof_brown, roof_slate, h < 0.75), roof_tile, h < 0.5);
    roof = mix(roof, block_roof, 0.5) * (0.8 + 0.35 * house_hash.y) * quarter;
    // Each row's ridge runs along the middle of its houses; the roof's two slopes catch the
    // light differently, which reads before the ridge line does.
    let row_mid = select(0.25, 0.75, back == 1) * TOWN_BLOCK_M.y;
    let ridge = 1.0 - smoothstep(0.3, 1.2, abs(f.y - row_mid));
    roof *= 1.0 - 0.25 * ridge * octave_weight(footprint, 2.0);
    let slope_side = select(0.9, 1.06, f.y > row_mid);
    block_mean *= mix(1.0, slope_side, octave_weight(footprint, 0.25 * TOWN_BLOCK_M.y));
    roof *= slope_side;
    let yard = aa_line(abs(f.y - 0.5 * TOWN_BLOCK_M.y), TOWN_YARD_M, footprint) * garden;
    roof = mix(roof, yard_tone * quarter, yard);
    let houses_seen = octave_weight(footprint, TOWN_HOUSE_M);
    var colour = mix(block_mean, roof, houses_seen);
    colour = mix(mean, colour, blocks_seen);
    colour = mix(colour, street_tone, max(street * blocks_seen, main));
    return vec4<f32>(mix(colour, ground, streets), weight);
}

// A park's lawn, mown paler in patches (`patches`, a brush).
fn park_lawn(patches: f32) -> vec3<f32> {
    return mix(PARK_LAWN, PARK_LAWN_PALE, 0.5 * smoothstep(-0.4, 0.6, patches));
}

// A city district's street ground at xz (city fabric, near band): the main streets' surface
// within half their width of the district's edge, the lanes' elsewhere (`fabric::Surface::code`),
// each with its stones where the pixel is small enough to see them.
fn city_ground(xz: vec2<f32>, lawns: vec3<f32>, code: u32, inside_m: f32, uv: vec2<f32>, half_m: vec2<f32>, footprint: f32) -> vec3<f32> {
    let main_m = f32((code >> 8u) & 0xffu);
    // The surround of a ball field, or a soccer or cricket field, is the turf it is played on.
    let turf = is_ball_field(code) || is_sport_field(code);
    let surface = select((code >> 4u) & 0xfu, code & 0xfu, inside_m < 0.5 * main_m && !turf);
    // The surface's own patches: one brush, at its scale and seed.
    var patch_m = PLANTING_SCALE_M;
    var patch_seed = 0x9ee7u;
    switch surface {
        case 8u, 12u: { patch_m = 11.0; patch_seed = 0x1a3au; }
        case 9u: { patch_m = 2.5; patch_seed = 0x5a4du; }
        case 11u, 13u: { patch_m = 4.0; patch_seed = 0x10a1u; }
        case 14u: { patch_seed = 0x6a7eu; }
        case 15u: { patch_seed = 0x91a2u; }
        default: {}
    }
    var patches = 0.0;
    if surface >= 7u {
        patches = brush(xz, patch_m, patch_seed);
    }
    var colour = SURFACE_EARTH;
    var stone_m = 0.0;
    switch surface {
        case 1u: { colour = SURFACE_COBBLES; stone_m = 0.16; }
        case 2u: { colour = SURFACE_SETTS; stone_m = 0.22; }
        case 3u: { colour = SURFACE_STONE; stone_m = 0.7; }
        case 4u: { colour = SURFACE_MACADAM; }
        case 5u: { colour = SURFACE_PLASTER; }
        case 6u: {
            // Garden lots under detached houses (`garden_lots`; the terrain fragment calls it
            // itself with the land's dryness).
            colour = garden_lots(lawns, footprint, 1.0, LAWN);
        }
        case 7u: {
            // Beds of shrubs and grass in the paving, softened as the pixel outgrows them.
            let bed = smoothstep(PLANTING_EDGE.x, PLANTING_EDGE.y, patches);
            let seen = octave_weight(footprint, PLANTING_SCALE_M);
            colour = mix(SURFACE_GREENWAY, SURFACE_PLANTING, mix(PLANTING_SHARE, bed, seen));
        }
        case 8u: {
            // A park's lawn, a path along its edge.
            colour = park_lawn(patches);
            let path = 1.0 - smoothstep(PARK_PATH_M - 0.5 * footprint, PARK_PATH_M + 0.5 * footprint, inside_m);
            colour = mix(colour, PARK_PATH, path);
        }
        case 11u, 13u: {
            if (code & COURT) != 0u {
                colour = court_ground(patches, code, uv, half_m, footprint);
                break;
            }
            // A car park's asphalt, a forecourt's concrete; scuffed and stained, a kerb round it.
            let stain = 0.9 + 0.12 * patches * octave_weight(footprint, 4.0);
            colour = select(LOT_CONCRETE, LOT_ASPHALT, surface == 11u) * stain;
            let into = inside_m - 0.5 * main_m;
            let kerb = 1.0 - smoothstep(LOT_KERB_M - 0.5 * footprint, LOT_KERB_M + 0.5 * footprint, into);
            colour = mix(colour, LOT_KERB, kerb * min(1.0, LOT_KERB_M / max(footprint, 1e-3)));
        }
        case 12u: {
            // A ball field lies on its park's lawn, with no edge of its own.
            if is_ball_field(code) {
                colour = ball_field(park_lawn(patches), uv - 0.5 * main_m, (code & BALL_FULL_SIZE) != 0u, footprint);
                break;
            }
            let into = inside_m - 0.5 * main_m;
            if is_sport_field(code) {
                if (code & SPORT_CRICKET) != 0u {
                    colour = cricket_field(uv, half_m - 0.5 * main_m, code, into, footprint);
                } else {
                    colour = soccer_field(uv, half_m - 0.5 * main_m, footprint);
                }
                break;
            }
            // A playing field: turf mown in rounds, its white line in from its surround.
            let round = smoothstep(0.35, 0.65, abs(fract(into / PITCH_MOWN_M) - 0.5) * 2.0);
            colour = mix(PITCH_TURF, PITCH_TURF_PALE, mix(0.5, round, octave_weight(footprint, PITCH_MOWN_M)));
            let off = abs(into - PITCH_LINE_IN_M);
            let line = 1.0 - smoothstep(0.5 * PITCH_LINE_M, 0.5 * PITCH_LINE_M + footprint, off);
            colour = mix(colour, PITCH_LINE, line * min(1.0, PITCH_LINE_M / max(footprint, 1e-3)));
        }
        case 14u: {
            // A cemetery: lawn in rows of headstones (`graves`).
            colour = graves(patches, lawns.z, uv, footprint);
        }
        case 15u: {
            // A plaza: slabs (their joints below), a few beds of shrubs and grass.
            let bed = smoothstep(PLANTING_EDGE.x, PLANTING_EDGE.y, patches - 0.35);
            let seen = octave_weight(footprint, PLANTING_SCALE_M);
            colour = mix(SURFACE_PLAZA, SURFACE_PLANTING, mix(PLAZA_BEDS, bed, seen));
            stone_m = PLAZA_SLAB_M;
        }
        case 9u, 10u: {
            // A play area: sand and gravel, or rubber in one of its tones; a kerb round it.
            if surface == 9u {
                colour = PLAY_SAND * (0.92 + 0.1 * patches);
            } else {
                colour = PLAY_RUBBER[min((code >> PLAY_TONE_SHIFT) & 3u, 2u)];
            }
            let into = inside_m - 0.5 * main_m;
            let kerb = 1.0 - smoothstep(PLAY_KERB_M - 0.5 * footprint, PLAY_KERB_M + 0.5 * footprint, into);
            colour = mix(colour, PLAY_KERB, kerb * min(1.0, PLAY_KERB_M / max(footprint, 1e-3)));
        }
        default: {}
    }
    // Wear and dirt on the scale of a few metres, whatever the surface.
    colour *= 0.9 + 0.12 * lawns.z;
    if stone_m > 0.0 {
        let seen = octave_weight(footprint, stone_m);
        if seen > 0.0 {
            // Rows along the district's streets, every other moved half a stone: round cobbles,
            // setts twice as long as they are wide, and slabs.
            let size = stone_m * select(vec2<f32>(1.0), vec2<f32>(0.5, 1.0), surface == 2u);
            let row = floor(uv.x / size.x);
            let at = vec2<f32>(uv.x / size.x, uv.y / size.y + 0.5 * (row - 2.0 * floor(0.5 * row)));
            let stone = vec2<i32>(floor(at));
            let f = abs(fract(at) - 0.5);
            let from_edge = select(0.5 - max(f.x, f.y), 0.56 - length(f), surface == 1u);
            let joint = 1.0 - smoothstep(0.0, select(0.1, 0.2, surface == 1u), from_edge);
            let tone = 0.8 + 0.4 * unit_hash(stone, 0x57e8u);
            colour = mix(colour, colour * tone * (1.0 - 0.5 * joint), seen);
        }
    }
    return colour;
}

// How much of a pixel `footprint` m across a shape covers whose edge is `d` m off (inside below 0).
fn edge_cover(d: f32, footprint: f32) -> f32 {
    return clamp(0.5 - d / max(footprint, 1e-3), 0.0, 1.0);
}

// A ball field on its `turf` at `corner` (m along the first- and third-base sides in from the
// corner behind home plate): the infield's clay out to its arc, the grass square inside the base
// paths, the mound, the chalked foul lines and the bases. The stadiums' is modelled
// (`timefly_landmarks::stadium::BallField`), to the same measures.
fn ball_field(turf: vec3<f32>, corner: vec2<f32>, full_size: bool, footprint: f32) -> vec3<f32> {
    let size = select(BALL_YOUTH, 1.0, full_size);
    let q = (corner - select(BALL_HOME_IN_M.y, BALL_HOME_IN_M.x, full_size)) / size;
    let f = footprint / size;
    let near = min(q.x, q.y);
    let far = max(q.x, q.y);
    let rubber = q - BALL_RUBBER_M;
    let to_rubber = length(rubber);
    let to_plate = length(q);
    var clay = edge_cover(max(to_rubber - BALL_INFIELD_M, -BALL_FOUL_CLAY_M - near), f);
    clay = max(clay, edge_cover(to_plate - BALL_ROUND_M, f));
    // The nearest of the plate and the bases, by symmetry about the infield's middle.
    let base = abs(q - 0.5 * BALL_BASE_M) - 0.5 * BALL_BASE_M;
    let grass = max(max(BALL_PATH_M - near, far - BALL_BASE_M + BALL_PATH_M), BALL_ROUND_M - length(base));
    clay *= 1.0 - edge_cover(grass, f);
    var colour = mix(turf, BALL_CLAY * (0.94 + 0.1 * brush(q, 3.0, 0xba11u)), clay);
    colour = mix(colour, BALL_MOUND, edge_cover(to_rubber - BALL_MOUND_M, f));
    // Lines thinner than a pixel fade to the share of it they cover.
    let chalk = 1.0 - smoothstep(0.5 * PITCH_LINE_M, 0.5 * PITCH_LINE_M + f, abs(near));
    var white = chalk * min(1.0, PITCH_LINE_M / max(f, 1e-3)) * edge_cover(-far, f);
    let bag = edge_cover(max(abs(base.x), abs(base.y)) - 0.3, f) * min(1.0, 0.6 / max(f, 1e-3));
    let along = vec2<f32>(rubber.x - rubber.y, rubber.x + rubber.y) * 0.7071;
    let slab = edge_cover(max(abs(along.x) - 0.31, abs(along.y) - 0.1), f) * min(1.0, 0.2 / max(f, 1e-3));
    white = max(white, max(bag, slab));
    return mix(colour, PITCH_LINE, white);
}

// A field's turf, mown in stripes across `along` (m from its middle).
fn striped_turf(along: f32, footprint: f32) -> vec3<f32> {
    let stripe = smoothstep(0.45, 0.55, abs(fract(0.5 * along / PITCH_MOWN_M) - 0.5) * 2.0);
    return mix(PITCH_TURF, PITCH_TURF_PALE, mix(0.5, stripe, octave_weight(footprint, PITCH_MOWN_M)));
}

// A soccer field at `uv` (m) from its middle, its goals at the ends of its first axis, filling a rect
// of `half_m` half extents. One of 90 by 45 m or more has the Laws of the Game's own measures, a
// smaller one those of a 100 by 64 m field at its own size (as youth fields have); one too small for
// penalty areas has futsal's lines. `a` is the distance in from the goal line, `y` off the long
// axis, `d` to the nearest line's middle and `spot` to the nearest mark's.
fn soccer_field(uv: vec2<f32>, half_m: vec2<f32>, footprint: f32) -> vec3<f32> {
    let whole = 2.0 * half_m;
    let small = whole.x < 45.0 || whole.y < 27.0;
    let full = whole.x >= 90.0 && whole.y >= 45.0;
    let share = whole / select(vec2<f32>(100.0, 64.0), vec2<f32>(40.0, 20.0), small);
    let size = select(min(1.0, min(share.x, share.y)), 1.0, full);
    let q = abs(uv) / size;
    let h = (half_m - FIELD_LINE_IN_M) / size;
    let f = footprint / size;
    let a = h.x - q.x;
    let y = q.y;
    let out = max(-a, y - h.y);
    var d = min(min(abs(out), q.x), abs(length(q) - select(9.15, 3.0, small)));
    if small {
        d = min(d, abs(length(vec2<f32>(a, max(y - 1.5, 0.0))) - 6.0));
    } else {
        d = min(d, min(abs(max(a - 16.5, y - 20.16)), abs(max(a - 5.5, y - 9.16))));
        d = min(d, abs(length(vec2<f32>(a, y - h.y)) - 1.0));
        d = min(d, max(16.5 - a, abs(length(vec2<f32>(a - 11.0, y)) - 9.15)));
    }
    let spot = min(length(q), length(vec2<f32>(a - select(11.0, 6.0, small), y)));
    let line = FIELD_LINE_M / size;
    let dot_m = 1.2 * line;
    let white = max(aa_line(d, line, f), edge_cover(spot - dot_m, f) * min(1.0, 2.0 * dot_m / max(f, 1e-3)));
    return mix(striped_turf(uv.x, footprint), PITCH_LINE, white * edge_cover(out - 0.5 * line, f));
}

// A cricket ground at `uv` (m) from its middle, `into` in from its edge: the boundary line, the inner
// ring of a full-size one, the mown square and, down its wicket's direction, the pitch with its
// creases, by the Laws of Cricket. A rect too small for a boundary is a pitch alone. `x` is the
// distance along the pitch from its middle, `y` off its long axis.
fn cricket_field(uv: vec2<f32>, half_m: vec2<f32>, code: u32, into: f32, footprint: f32) -> vec3<f32> {
    let turn = f32(code >> WICKET_SHIFT) * 3.14159265 / 256.0;
    let axis = vec2<f32>(cos(turn), sin(turn));
    let along = vec2<f32>(dot(uv, axis), dot(uv, vec2<f32>(-axis.y, axis.x)));
    let least = min(half_m.x, half_m.y);
    let oval = least >= CRICKET_OVAL_M;
    let size = clamp(select(half_m.x / 12.0, least / 40.0, oval), 0.5, 1.0);
    let q = abs(along) / size;
    let f = footprint / size;
    let x = q.x;
    let y = q.y;
    var colour = striped_turf(along.y, footprint);
    var white = 0.0;
    if oval {
        colour = mix(colour, CRICKET_SQUARE, edge_cover(max(x - 12.5, y - 11.0), f));
        var edge = abs(into - 1.0);
        if least >= CRICKET_RING_M {
            edge = min(edge, abs(length(vec2<f32>(max(x - 10.06, 0.0), y)) - 27.43));
        }
        white = aa_line(edge, FIELD_LINE_M, footprint);
    }
    colour = mix(colour, CRICKET_STRIP, edge_cover(max(x - 11.4, y - 1.525), f));
    // The bowling crease, the popping crease and the return creases.
    var d = max(abs(x - 10.06), y - 1.32);
    d = min(d, max(abs(x - 8.84), y - 1.83));
    d = min(d, max(abs(y - 1.32), abs(x - 10.06) - 1.22));
    white = max(white, aa_line(d, 0.08, f));
    return mix(colour, PITCH_LINE, white);
}

// A block of courts at `uv` (m) from its middle, `half_m` its half extents (`city::courts`): the
// colour inside each court's lines and round them, and the lines, to each game's rules. A court
// smaller than full size has everything smaller. `a` is the distance in from the end line or the
// wall, `y` the distance off the court's long axis, `d` the distance to the nearest line's middle.
fn court_ground(patches: f32, code: u32, uv: vec2<f32>, half_m: vec2<f32>, footprint: f32) -> vec3<f32> {
    let game = (code >> COURT_LAYOUT_SHIFT) & 7u;
    let look = (code >> COURT_LOOK_SHIFT) & 7u;
    if game >= 6u {
        let past = abs(uv) - half_m + POOL_DECK_M;
        return mix(COURT_OUT[look], POOL_WATER, edge_cover(max(past.x, past.y), footprint));
    }
    let cell = 2.0 * half_m / vec2<f32>(f32(code >> COURT_ALONG_SHIFT), f32((code >> COURT_ACROSS_SHIFT) & 15u));
    let full = COURT_M[game];
    let size = min(1.0, min(cell.x / full.x, cell.y / full.y));
    let p = (fract((uv + half_m) / cell) - 0.5) * cell / size;
    let f = footprint / size;
    let y = abs(p.y);
    var a = 0.5 * full.x - abs(p.x);
    if game == 2u || game == 3u {
        // `Courts::start_m`.
        a = p.x + 0.5 * full.x + 0.3 * (cell.x / size - full.x);
    } else if game == 4u {
        a = abs(p.x);
    }
    let long = select(select(0.5 * full.x, full.x, game == 2u || game == 3u), 10.36, game == 4u);
    // How far outside the court: its far side is a line only where the court ends there.
    let out = max(max(-a, y - 0.5 * full.y), a - long);
    var d = abs(out);
    var key = 1e6;
    if game == 0u {
        let service = a - 5.485;
        d = min(d, min(abs(y - 4.115), max(abs(service), y - 4.115)));
        d = min(d, max(y, -service));
    } else if game <= 2u {
        let line = a - 5.8;
        key = max(line, y - 2.44);
        let ring = length(vec2<f32>(line, y)) - 1.83;
        let centre = length(vec2<f32>(a - long, y)) - 1.83;
        let three = select(length(vec2<f32>(a - 1.6, y)) - 6.75, y - 6.6, a < 3.015);
        d = min(min(d, abs(key)), min(abs(three), min(abs(ring), abs(centre))));
    } else if game <= 4u {
        d = min(d, abs(a - 4.88));
    } else {
        let mouth = length(vec2<f32>(a, max(y - 1.5, 0.0)));
        d = min(d, abs(mouth - 6.0));
        if fract((y - a) / 0.9) < 0.5 {
            d = min(d, abs(mouth - 9.0));
        }
    }
    let inside = edge_cover(out, f);
    var colour = mix(COURT_OUT[look], COURT_IN[look], inside * (1.0 - edge_cover(key, f)));
    colour *= 0.95 + 0.07 * patches * octave_weight(footprint, 4.0);
    // The line is on the inside of the edge, so that half of it shows past `out`.
    let lines = aa_line(d, COURT_LINE_M, f) * edge_cover(out - COURT_LINE_M, f);
    return mix(colour, PITCH_LINE, lines);
}

// A cemetery's ground at xz (`Surface::Graves`), `uv` in its mapped rect's axes (m): lawn in
// sections between grass paths, rows of headstones along the rect's long side in each, every
// stone its own tone and a little off its plot's line, some plots empty. Far off, where the
// stones are too small to see, the lawn takes on their mean.
fn graves(patches: f32, wear: f32, uv: vec2<f32>, footprint: f32) -> vec3<f32> {
    let mown = smoothstep(-0.4, 0.6, patches) * octave_weight(footprint, 9.0);
    let lawn = mix(PARK_LAWN, PARK_LAWN_PALE, 0.35 * mown);
    // The sections and the paths between them.
    let section = vec2<i32>(floor(uv / GRAVE_SECTION_M));
    let sp = uv - vec2<f32>(section) * GRAVE_SECTION_M;
    let to_path = min(min(sp.x, GRAVE_SECTION_M.x - sp.x), min(sp.y, GRAVE_SECTION_M.y - sp.y));
    let path = aa_line(to_path, 2.0 * GRAVE_PATH_M, footprint);
    // Each section's plots: a stone at the head of each, set off a little.
    let plot = vec2<i32>(floor(sp / GRAVE_PLOT_M));
    let key = plot + section * 997;
    let f = sp - (vec2<f32>(plot) + 0.5) * GRAVE_PLOT_M;
    var gh = vec4<f32>(0.0);
    var gh4 = 0.0;
    for (var i = 0u; i < 5u; i += 1u) {
        let v = unit_hash(key, 0x6a71u + i);
        if i < 4u {
            gh[i] = v;
        } else {
            gh4 = v;
        }
    }
    let jitter = (gh.xy - 0.5) * vec2<f32>(0.3, 0.2);
    // The stone stands at the head of its plot, its shadow a stone's depth behind it.
    let stone_c = (vec2<f32>(plot) + 0.5) * GRAVE_PLOT_M + jitter + vec2<f32>(0.0, 0.3 * GRAVE_PLOT_M.y);
    let at = f - jitter - vec2<f32>(0.0, 0.3 * GRAVE_PLOT_M.y);
    let q = abs(at) - 0.5 * GRAVE_STONE_M;
    let qs = abs(at - vec2<f32>(0.0, GRAVE_STONE_M.y)) - 0.5 * GRAVE_STONE_M;
    let soft = 0.5 * footprint;
    let stone_in = stone_c.x - 0.5 * GRAVE_STONE_M.x >= GRAVE_PATH_M
        && stone_c.x + 0.5 * GRAVE_STONE_M.x <= GRAVE_SECTION_M.x - GRAVE_PATH_M
        && stone_c.y - 0.5 * GRAVE_STONE_M.y >= GRAVE_PATH_M
        && stone_c.y + 1.5 * GRAVE_STONE_M.y <= GRAVE_SECTION_M.y - GRAVE_PATH_M;
    let present = select(0.0, 1.0, stone_in && gh.z >= GRAVE_EMPTY);
    let stone = (1.0 - smoothstep(-soft, soft, max(q.x, q.y))) * present;
    let shadow = (1.0 - smoothstep(-soft, soft, max(qs.x, qs.y))) * present;
    let tone = mix(GRAVE_GRANITE, GRAVE_MARBLE, gh.w) * (0.9 + 0.2 * gh4);
    var near = mix(lawn * (1.0 - GRAVE_SHADOW * shadow * (1.0 - stone)), tone, stone);
    // The sections' grass walks: plain lawn (the mapped drives are the roads'; painted grey,
    // the walks read as a street grid laid over the cemetery in the second renders).
    near = mix(near, lawn, path);
    // Past where the stones resolve, their rows: a line as deep as a stone and its shadow down
    // each row, as much of it covered as the stones fill the row, thinned with distance to its
    // mean (`aa_line`), so the rows still stripe the lawn from the air (Green-Wood's first
    // renders read as plain lawn). The walks between sections stay lawn.
    let row_y = (f32(plot.y) + 0.5) * GRAVE_PLOT_M.y + 0.3 * GRAVE_PLOT_M.y;
    let row_in = row_y - 0.5 * GRAVE_STONE_M.y >= GRAVE_PATH_M
        && row_y + 1.5 * GRAVE_STONE_M.y <= GRAVE_SECTION_M.y - GRAVE_PATH_M;
    let fill = (1.0 - GRAVE_EMPTY) * GRAVE_STONE_M.x / GRAVE_PLOT_M.x;
    let row = aa_line(abs(f.y - 0.3 * GRAVE_PLOT_M.y), 2.0 * GRAVE_STONE_M.y, footprint)
        * fill
        * (1.0 - path)
        * select(0.0, 1.0, row_in);
    let row_tone = mix(lawn * (1.0 - GRAVE_SHADOW), 0.5 * (GRAVE_MARBLE + GRAVE_GRANITE), 0.6);
    let far = mix(lawn, row_tone, row);
    let seen = octave_weight(footprint, GRAVE_STONE_M.y);
    return mix(far, near, seen) * (0.94 + 0.08 * wear);
}

// A garden suburb's ground at xz (city fabric, near band, `Surface::Garden`): mown lawn, a
// shade paler in patches. Its hard standing is laid with its houses (`HardStanding`, drawn
// as concrete beside each), not painted: noise patches of it lay anywhere on the lawn, houses
// or none, and read from the air as pale stains (Katy 1991 renders, 2026-12-17). Far out,
// where the pads are too small to see, the lawn takes on their mean.
// `grassy` (0..1, the land's canopy cover read through CLEARING_GRASS_COVER) turns the lawns to
// gravel and the land's own `ground` where it is too dry for one.
// `lawns` is `town_brushes`'.
fn garden_lots(lawns: vec3<f32>, footprint: f32, grassy: f32, ground: vec3<f32>) -> vec3<f32> {
    let mown = smoothstep(-0.4, 0.6, lawns.x) * octave_weight(footprint, 7.0);
    let dry = mix(YARD_GRAVEL, ground, 0.5);
    let lawn_scale = clamp(dot(ground, LUMA) / 0.14, 0.62, 1.08);
    let yard = mix(dry, mix(LAWN, LAWN_PALE, 0.35 * mown + 0.15 + 0.12 * lawns.y) * lawn_scale, grassy);
    let hard_seen = octave_weight(footprint, HARD_SCALE_M);
    let colour = mix(yard, CONCRETE, HARD_SHARE * (1.0 - hard_seen));
    // Wear and dirt on the scale of a few metres.
    return colour * (0.92 + 0.1 * lawns.z);
}

// How much of a pixel `footprint` metres across, `dist` metres from the centre line of a line
// `width` metres wide, the line covers: its full colour where the pixel is smaller than the
// line, thinned in proportion beyond, so a street reads from afar without shimmering.
fn aa_line(dist: f32, width: f32, footprint: f32) -> f32 {
    let w = max(width, footprint);
    return (width / w) * (1.0 - smoothstep(0.5 * w - 0.5 * footprint, 0.5 * w + 0.5 * footprint, dist));
}

// Check both pairs of separating axes. A parcel touching the grounds becomes meadow
// all the way to its own field edges. The clearing itself keeps its original footprint.
fn parcel_meets_landmark(centre: vec2<f32>, axis: vec2<f32>, half_size: vec2<f32>, bucket: vec2<u32>) -> bool {
    let refs = CLEARING_SLOT + 1u + CLEARING_BUCKET_SLOTS + CLEARING_SUB_SLOTS;
    let side = vec2<f32>(-axis.y, axis.x);
    var k = bucket.x;
    let end = bucket.x + bucket.y;
    while k < end {
        let r = k;
        k += 1u;
        let i = patch_cell(refs + r / 4u, r % 4u);
        let rect = terrain_patch(refs + CLEARING_REF_SLOTS + i);
        if rect.cells.w != 1u && rect.cells.w != LAWN_CODE { continue; }
        let along = vec2<f32>(bitcast<f32>(rect.cells.x), -bitcast<f32>(rect.cells.y));
        let across = vec2<f32>(-along.y, along.x);
        let d = centre - rect.morph.xy;
        let h = rect.morph.zw;
        let c = abs(dot(axis, along));
        let s = abs(dot(axis, across));
        if abs(dot(d, along)) <= h.x + dot(half_size, vec2<f32>(c, s))
            && abs(dot(d, across)) <= h.y + dot(half_size, vec2<f32>(s, c))
            && abs(dot(d, axis)) <= half_size.x + dot(h, vec2<f32>(c, s))
            && abs(dot(d, side)) <= half_size.y + dot(h, vec2<f32>(s, c)) {
            return true;
        }
    }
    return false;
}

// Whether the parcel (centre, unit long axis, half sizes) comes within TOWN_PARCEL_MARGIN_M of
// a village outline in the bucket: its nearest point to the outline's centre lies inside the
// outline's radius toward it plus the margin (`Outline::meets_rect`).
fn parcel_meets_town(centre: vec2<f32>, axis: vec2<f32>, half_size: vec2<f32>, bucket: vec2<u32>) -> bool {
    let refs = CLEARING_SLOT + 1u + CLEARING_BUCKET_SLOTS + CLEARING_SUB_SLOTS;
    let side = vec2<f32>(-axis.y, axis.x);
    var k = bucket.x;
    let end = bucket.x + bucket.y;
    while k < end {
        let r = k;
        k += 1u;
        let i = patch_cell(refs + r / 4u, r % 4u);
        let town = terrain_patch(refs + CLEARING_REF_SLOTS + i);
        if town.cells.w != OUTLINE_CODE { continue; }
        let d = town.morph.xy - centre;
        let local = vec2<f32>(dot(d, axis), dot(d, side));
        let near = clamp(local, -half_size, half_size);
        if all(near == local) {
            return true;
        }
        let out = centre + axis * near.x + side * near.y - town.morph.xy;
        if length(out) - outline_radius(town.cells, town.morph.z, out) <= TOWN_PARCEL_MARGIN_M {
            return true;
        }
    }
    return false;
}

const BLOOMS: u32 = 4u;

const SEED_DRIFT: u32 = 0xda15u;
// The heights (m) over which a bloom gives out, and how soft the noise makes a drift's edge.
const BLOOM_FADE_M: f32 = 60.0;
const DRIFT_EDGE: f32 = 0.08;

// The land in bloom at xz, `height` m above the sea (`vegetation::blooms`): its colour, and how
// much it hides of the open ground or, where trees are in flower, of the canopy, which covers
// `canopy` of the ground.
fn bloom_over(xz: vec2<f32>, height: f32, canopy: f32, footprint: f32) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    var i = 0u;
    while i < BLOOMS {
        let idx = i;
        i += 1u;
        let box = look.blooms[3u * idx];
        let bloom = look.blooms[3u * idx + 1u];
        let grows = look.blooms[3u * idx + 2u];
        if bloom.w <= 0.0 { break; }
        if any(xz < box.xy) || any(xz >= box.zw) { continue; }
        var share = canopy;
        if grows.z > 0.0 {
            share = (1.0 - canopy) * smoothstep(grows.x - BLOOM_FADE_M, grows.x + BLOOM_FADE_M, height)
                * (1.0 - smoothstep(grows.y - BLOOM_FADE_M, grows.y + BLOOM_FADE_M, height));
            if share > 0.0 {
                let p = planet_position_m(
                    xz, look.frame_center.xyz, look.frame_north.xyz, look.frame_east.xyz, look.frame_center.w
                );
                let noise = planet_noise(p, grows.z, SEED_DRIFT);
                let drift = smoothstep(grows.w - DRIFT_EDGE, grows.w + DRIFT_EDGE, noise);
                let mean = clamp(0.5 - 1.6 * grows.w, 0.0, 1.0);
                share *= mix(mean, drift, octave_weight(footprint, grows.z));
            }
        }
        if share * bloom.w > out.w { out = vec4<f32>(bloom.rgb, share * bloom.w); }
    }
    return out;
}

// Whether the region's part `i` with flower fields holds xz.
fn in_flower_box(i: u32, xz: vec2<f32>) -> bool {
    let box = look.flowers[2u * i];
    return all(xz >= box.xy) && all(xz < box.zw);
}

// The mean colour of a field of this flower (FLOWER_*).
fn flower_mean(flower: f32) -> vec3<f32> {
    if flower == FLOWER_SUNFLOWER { return SUNFLOWERS; }
    if flower == FLOWER_TULIP { return TULIPS_MEAN; }
    if flower == FLOWER_ROSE { return ROSES; }
    if flower == FLOWER_POPPY { return mix(RIPE_CROP, POPPIES, POPPY_SHARE); }
    if flower == FLOWER_LAVENDER { return mix(LAVENDER_LANE, LAVENDER, LAVENDER_ROW_SHARE); }
    return RAPESEED;
}

// `orchards::packed`: a colour in one number.
fn unpacked(code: f32) -> vec3<f32> {
    let bits = u32(code);
    let root = vec3<f32>(f32(bits >> 16u), f32((bits >> 8u) & 255u), f32(bits & 255u)) / 255.0;
    return root * root;
}

// The orchard that the parcel of this `key` at xz is, if any: its crowns' colour, and 1.
// `q` is xz along and across the rows (m).
fn orchard_at(xz: vec2<f32>, key: vec2<i32>, q: vec2<f32>, footprint: f32) -> vec4<f32> {
    let roll = unit_hash(key, SEED_CROP);
    var i = 0u;
    while i < FLOWER_FIELDS {
        let idx = i;
        i += 1u;
        let field = look.flowers[2u * idx + 1u];
        if field.y <= 0.0 { break; }
        if field.z != FLOWER_ORCHARD || roll >= field.y || !in_flower_box(idx, xz) { continue; }
        let off = length((fract(q / ORCHARD_ROW_M) - 0.5) * ORCHARD_ROW_M);
        let crown = 1.0 - smoothstep(ORCHARD_CROWN_M - 0.7, ORCHARD_CROWN_M + 0.5, off);
        let crowns = mix(ORCHARD_SHARE, crown, octave_weight(footprint, ORCHARD_ROW_M));
        return vec4<f32>(mix(ORCHARD_GRASS, unpacked(field.w), crowns), 1.0);
    }
    return vec4<f32>(0.0);
}

// The colour of the grown field of this `key` at xz, `across` its rows (m): RIPE_CROP, or its
// flowers where the CPU plants some (`crops::choose`).
fn grown_colour(xz: vec2<f32>, key: vec2<i32>, across: f32, footprint: f32) -> vec3<f32> {
    let roll = unit_hash(key, SEED_CROP);
    var i = 0u;
    while i < FLOWER_FIELDS {
        let idx = i;
        i += 1u;
        let field = look.flowers[2u * idx + 1u];
        if field.y <= 0.0 { break; }
        if roll < field.x || roll >= field.y || !in_flower_box(idx, xz) { continue; }
        if field.z == FLOWER_ORCHARD { continue; }
        if field.z == FLOWER_POPPY {
            let patches = weighted_brush(xz, POPPY_PATCH_M, 0x70b1u, footprint, 1.0);
            return mix(RIPE_CROP, POPPIES, clamp(POPPY_SHARE + 0.6 * patches, 0.1, 0.9));
        }
        if field.z == FLOWER_LAVENDER {
            let row = cos(across * (2.0 * PI / LAVENDER_ROW_M)) * octave_weight(footprint, LAVENDER_ROW_M);
            return mix(LAVENDER_LANE, LAVENDER, LAVENDER_ROW_SHARE + (1.0 - LAVENDER_ROW_SHARE) * row);
        }
        if field.z != FLOWER_TULIP { return flower_mean(field.z); }
        let band = i32(floor((across + 0.4) / TULIP_BAND_M));
        let pick = unit_hash(vec2<i32>(band + key.x * 31, key.y), SEED_TULIP);
        let colour = TULIPS[min(u32(pick * f32(TULIP_COLOURS)), TULIP_COLOURS - 1u)];
        return mix(TULIPS_MEAN, colour, octave_weight(footprint, TULIP_BAND_M));
    }
    return RIPE_CROP;
}

// The mean colour of the crop fields round xz, for where the parcels are too small to tell: of
// those sown, a third each tilled, young and grown.
fn mean_crop_colour(xz: vec2<f32>) -> vec3<f32> {
    var mean = RIPE_CROP;
    var orchard = vec4<f32>(0.0);
    var i = 0u;
    while i < FLOWER_FIELDS {
        let idx = i;
        i += 1u;
        let field = look.flowers[2u * idx + 1u];
        if field.y <= 0.0 { break; }
        if !in_flower_box(idx, xz) { continue; }
        if field.z == FLOWER_ORCHARD {
            orchard = vec4<f32>(mix(ORCHARD_GRASS, unpacked(field.w), ORCHARD_SHARE), field.y);
            continue;
        }
        mean = mix(mean, flower_mean(field.z), field.y - field.x);
    }
    return mix((TILLED_SOIL + YOUNG_CROP + mean) / 3.0, orchard.rgb, orchard.a);
}

// A mapped field is already one parcel. Its boundary and cover come from the
// survey tree; only actual arable fields carry rows, parallel to their long axis.
fn mapped_field(xz: vec2<f32>, code: u32, ground: vec3<f32>, footprint: f32) -> Fields {
    var out: Fields;
    let tint = f32(code >> 11u) / 255.0;
    out.weight = FIELD_STRENGTH;
    out.cover = 0.0;
    out.colour = mix(ground, PASTURE, 0.60) * (0.92 + 0.16 * tint);
    if (code & 7u) == 2u {
        let angle = f32(((code >> 3u) & 255u) - 1u) * (PI / 180.0);
        let across = dot(xz, vec2<f32>(-sin(angle), cos(angle)));
        let rows = sin(across * (2.0 * PI / CROP_ROW_M)) * octave_weight(footprint, CROP_ROW_M);
        out.tilled = select(0.0, 1.0, tint < 0.25);
        out.crop = 1.0;
        // The planted rows' key (`crops::surveyed_key`).
        var crop = TILLED_SOIL;
        if tint >= 0.66 {
            crop = grown_colour(xz, vec2<i32>(i32(code >> 11u), 0), across, footprint);
        } else if tint >= 0.25 {
            crop = YOUNG_CROP;
        }
        out.colour = crop * (1.0 + 0.12 * rows);
    }
    out.colour *= 1.0 + 0.09 * weighted_brush(xz, 38.0, 0x6d33u, footprint, 1.0);
    return out;
}

// A solar farm's ground (timefly_core::settlement::solar, whose Rows this reads from the surveyed
// code): `rgb` its colour over `ground`, with its rows of panels or mirrors as they lie, a road
// across them every SOLAR_BLOCK_M. Close by the rows stand over their own paint, which is then
// the shade under them.
// Cover::Solar.
const SOLAR_COVER: u32 = 6u;
const SOLAR_PITCH_M: array<f32, 8> = array<f32, 8>(5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.0, 17.0);
const SOLAR_WIDTH_M: vec3<f32> = vec3<f32>(3.9, 2.3, 5.8);
const SOLAR_BLOCK_M: f32 = 186.0;
const SOLAR_ROAD_M: f32 = 6.0;
// The panels stand themselves to here (FACES_M in the settlement scene's solar.rs).
const SOLAR_STAND_M: vec2<f32> = vec2<f32>(900.0, 1200.0);
// Glass over dark blue silicon, and mirrors under the sky: bluer than they are, for the warm sun.
const SOLAR_PANEL: vec3<f32> = vec3<f32>(0.018, 0.042, 0.11);
const SOLAR_MIRROR: vec3<f32> = vec3<f32>(0.11, 0.2, 0.34);
// A field of mirrors on posts covers this much of its ground.
const SOLAR_FIELD_SHARE: f32 = 0.34;
fn solar_ground(xz: vec2<f32>, code: u32, ground: vec3<f32>, footprint: f32, near: f32) -> vec3<f32> {
    let kind = (code >> 11u) & 3u;
    let solar_n = brushes(
        xz, vec4<f32>(21.0, 160.0, 1.0, 1.0), vec4<u32>(0x501au, 0x501bu, 0u, 0u),
        vec4<f32>(
            0.07 * octave_weight(footprint, 21.0),
            select(0.0, 0.25 * octave_weight(footprint, 160.0), kind == 3u),
            0.0, 0.0,
        ),
    );
    let graded = ground * (1.0 + solar_n.x);
    if kind == 3u {
        let mottle = 1.0 + solar_n.y;
        return mix(graded, SOLAR_MIRROR, SOLAR_FIELD_SHARE * mottle);
    }
    var pitches = SOLAR_PITCH_M;
    var widths = SOLAR_WIDTH_M;
    let pitch = pitches[(code >> 13u) & 7u];
    let angle = f32(((code >> 3u) & 255u) - 1u) * (PI / 180.0);
    let axis = vec2<f32>(cos(angle), sin(angle));
    let along = dot(xz, axis);
    let across = dot(xz, vec2<f32>(-axis.y, axis.x));
    let off = abs(fract(across / pitch) - 0.5) * pitch;
    // Once a pixel holds a row and its gap, their mean.
    // From afar the rows, which stand up, hide some of the ground between them.
    let width = widths[kind] * mix(1.45, 1.0, near);
    let row = mix(aa_line(off, width, min(footprint, pitch)), width / pitch,
        smoothstep(0.35 * pitch, 0.9 * pitch, footprint));
    let road = abs(fract((along - 0.5 * SOLAR_ROAD_M) / SOLAR_BLOCK_M + 0.5) - 0.5) * SOLAR_BLOCK_M;
    let covered = row * (1.0 - aa_line(road, SOLAR_ROAD_M, footprint));
    let glass = select(SOLAR_PANEL, SOLAR_MIRROR, kind == 2u);
    return mix(graded, mix(glass, graded * 0.35, near), covered);
}

// The parcels at xz for the cropland and pasture shares, over `ground` (the pasture keeps some
// of its hue). Rows and the parcels' edges fade as the pixel footprint (m) outgrows them; far
// enough out, a parcel's colour fades toward the shares' mean, so the farmed land keeps its tone
// without the parcels' sparkle.
fn fields_at(
    xz: vec2<f32>,
    crop: f32,
    pasture: f32,
    clearing: f32,
    wood: f32,
    ground: vec3<f32>,
    footprint: f32,
    strip: vec3<f32>,
    parcel_refs: vec2<u32>,
    town_refs: vec2<u32>,
) -> Fields {
    var out: Fields;
    out.colour = ground;
    out.weight = 0.0;
    out.tilled = 0.0;
    out.crop = 0.0;
    out.cover = 1.0 - clamp(clearing, 0.0, 1.0);
    if crop + pasture <= 0.002 {
        return out;
    }
    // The warped block lattice (parcels::block_coords).
    let wander = brushes(
        xz,
        vec4<f32>(BLOCK_WARP_SCALE_M, BLOCK_WARP_SCALE_M, WOOD_EDGE_SCALE_M, 1.0),
        vec4<u32>(0x51a7e1u, 0x51a7e2u, 0x51a7ebu, 0u),
        vec4<f32>(BLOCK_WARP_M, BLOCK_WARP_M, 1.0, 0.0),
    );
    let warp = wander.xy;
    let b = (xz + warp) / PARCEL_BLOCK_M;
    let block = vec2<i32>(floor(b));
    let angle = unit_hash(block, 0x51a7e3u) * PI;
    let axis = vec2<f32>(cos(angle), sin(angle));
    let q = vec2<f32>(dot(xz, axis), dot(xz, vec2<f32>(-axis.y, axis.x)));
    let size = PARCEL_M * vec2<f32>(
        0.6 + 0.8 * unit_hash(block, 0x51a7e5u),
        0.7 + 0.6 * unit_hash(block, 0x51a7e6u),
    );
    let parcel = vec2<i32>(floor(q / size));
    let h = parcel_hash(parcel + block * 4096);
    var reserved_parcel = false;
    if parcel_refs.y > 0u && strip.y <= 0.0 {
        let mid = (vec2<f32>(parcel) + 0.5) * size;
        let centre = axis * mid.x + vec2<f32>(-axis.y, axis.x) * mid.y;
        reserved_parcel = parcel_meets_landmark(centre, axis, size * 0.5, parcel_refs);
        if reserved_parcel && h < crop + pasture {
            out.colour = mix(ground, PASTURE, 0.7);
            out.weight = FIELD_STRENGTH;
            out.cover = 0.0;
            return out;
        }
    }
    // A wild parcel by a village is its grazing (TOWN_PARCEL_MARGIN_M).
    var grazed = false;
    if town_refs.y > 0u && strip.y <= 0.0 && h >= crop + pasture {
        let mid = (vec2<f32>(parcel) + 0.5) * size;
        let centre = axis * mid.x + vec2<f32>(-axis.y, axis.x) * mid.y;
        grazed = parcel_meets_town(centre, axis, size * 0.5, town_refs);
    }
    var key = parcel + block * 4096;
    if strip.y > 0.0 {
        key = vec2<i32>(i32(floor(strip.x / strip.y)), i32(strip.z));
    }
    let kind = unit_hash(key, 0x51a7e9u);
    let across_rows = select(q.y, strip.x, strip.y > 0.0);
    // The crop: tilled soil, young or ripe, by the parcel's own hash.
    let crop_colour = select(
        select(grown_colour(xz, key, across_rows, footprint), YOUNG_CROP, kind < 0.66),
        TILLED_SOIL,
        kind < 0.33,
    );
    // Or an orchard, whatever the parcel's tilth: only on the regional parcels.
    var orchard = vec4<f32>(0.0);
    if strip.y <= 0.0 && h < crop { orchard = orchard_at(xz, key, q, footprint); }
    let tilled = select(0.0, 1.0, kind < 0.33) * (1.0 - orchard.a);
    // Rows across the parcel's short side, light and dark, faded below two pixels a row.
    let rows = octave_weight(footprint, CROP_ROW_M);
    let row = sin(across_rows * (2.0 * PI / CROP_ROW_M));
    let rowed = mix(crop_colour * (1.0 + 0.14 * row * rows), orchard.rgb, orchard.a);
    let pasture_colour = mix(ground, PASTURE, 0.7) * (0.92 + 0.16 * kind);
    // The parcel's edges: a darker bund or hedge line a couple of metres wide.
    var edge_dist = min(
        min(q.x - f32(parcel.x) * size.x, f32(parcel.x + 1) * size.x - q.x),
        min(q.y - f32(parcel.y) * size.y, f32(parcel.y + 1) * size.y - q.y),
    );
    if strip.y > 0.0 {
        edge_dist = abs(fract(strip.x / strip.y + 0.5) - 0.5) * strip.y;
    }
    let edge = (1.0 - smoothstep(0.8, 2.5, edge_dist)) * octave_weight(footprint, 3.0);
    let is_crop = select(0.0, 1.0, h < crop);
    let is_pasture = select(0.0, 1.0, h >= crop && (h < crop + pasture || grazed));
    var colour = rowed * is_crop + pasture_colour * is_pasture
        + ground * (1.0 - is_crop - is_pasture);
    var weight = (is_crop + is_pasture) * FIELD_STRENGTH;
    // Far out the parcels sparkle; blend toward their mean colour and share instead.
    let far = 1.0 - octave_weight(footprint, select(size.y, strip.y, strip.y > 0.0));
    let mean_crop = mean_crop_colour(xz);
    let mean = (mean_crop * crop + mix(ground, PASTURE, 0.7) * pasture) / max(crop + pasture, 1e-3);
    colour = mix(colour, mean, far);
    weight = mix(weight, min(crop + pasture, 1.0) * FIELD_STRENGTH, far);
    colour = colour * (1.0 - 0.25 * edge * (is_crop + is_pasture));
    // The track along the block's edge, wherever there is farming, faded below a pixel or so.
    let bf = fract(b) * PARCEL_BLOCK_M;
    let track_dist = min(min(bf.x, PARCEL_BLOCK_M - bf.x), min(bf.y, PARCEL_BLOCK_M - bf.y));
    let track = select(1.0, 0.0, strip.y > 0.0 || reserved_parcel) * (1.0 - smoothstep(0.5 * TRACK_M, TRACK_M, track_dist))
        * octave_weight(footprint, TRACK_M) * smoothstep(0.02, 0.15, crop + pasture);
    out.colour = mix(colour, TRACK, track);
    out.weight = mix(weight, FIELD_STRENGTH, track);
    out.tilled = mix(tilled * is_crop, crop / 3.0, far);
    out.crop = mix(is_crop, crop, far);
    let farm = min(crop + pasture, 1.0);
    // Only where there is a wood to stop (the biome's canopy cover, `wood`) does a wild parcel
    // keep a grassy margin beside a field: in open country it read as a pale halo round every
    // field (bug shots of Harappa, 2026-12-04). The rest of the wild ground carries the margin's
    // share of the wood (`parcels::wood_margin_share`), as the trees do.
    let wooded = smoothstep(WOOD_MARGIN_COVER.x, WOOD_MARGIN_COVER.y, wood);
    let margin_share = WOOD_MARGIN_NEAR_EDGE * farm * wooded;
    let wild_cover = clamp(out.cover / max((1.0 - farm) * (1.0 - margin_share), 1e-3), 0.0, 1.0);
    // A wood that meets a field stops at a ragged line up to two WOOD_EDGE_M inside its
    // parcel, wandering over tens of metres, with a grassy margin out to the field; a wood that
    // meets another wild parcel runs on unbroken. The parcel across the nearest edge decides.
    let lo = q - vec2<f32>(parcel) * size;
    let hi = vec2<f32>(parcel + 1) * size - q;
    var across = parcel - vec2<i32>(1, 0);
    var across_d = lo.x;
    if hi.x < across_d { across = parcel + vec2<i32>(1, 0); across_d = hi.x; }
    if lo.y < across_d { across = parcel - vec2<i32>(0, 1); across_d = lo.y; }
    if hi.y < across_d { across = parcel + vec2<i32>(0, 1); }
    let across_farmed = select(
        0.0, 1.0, parcel_hash(across + block * 4096) < crop + pasture,
    );
    let wild = 1.0 - is_crop - is_pasture;
    let ragged = WOOD_EDGE_M * (1.0 + wander.z);
    let margin = wild * across_farmed * (1.0 - smoothstep(ragged - 1.5, ragged + 1.5, edge_dist))
        * (1.0 - far) * wooded;
    out.cover = mix(wild_cover * wild, out.cover, far) * (1.0 - margin);
    out.colour = mix(out.colour, pasture_colour, margin);
    out.weight = mix(out.weight, FIELD_STRENGTH, margin);
    // A sparse grazing share can cross a whole holding's threshold mid-field
    // (Angkor). Blend that fringe into the local grass instead of tracing the
    // land-use grid's contours. Keep planted strips and village grazing distinct.
    if strip.y <= 0.0 && !grazed && farm < 0.12 {
        let sparse = 1.0 - smoothstep(0.04, 0.12, farm);
        let fringe = smoothstep(0.0, 0.035, farm - h);
        let grazing = is_pasture * (1.0 - 0.32 * fringe);
        let blend = sparse * max(grazing, margin * 0.85) * (1.0 - far);
        out.weight *= 1.0 - blend;
        out.cover = mix(out.cover, wild_cover, blend);
    }
    return out;
}

// Gradient noise at a world-space scale. noise.wesl wants an integer cell plus a fraction
// (lattice_split); the quotient of region-local metres (within +-1.7e6) by a 9 m scale or more
// stays below 2^18, where f32 still resolves a cell to 1/64, so floor and fraction are exact
// enough without f64.
fn brush(xz: vec2<f32>, scale_m: f32, seed: u32) -> f32 {
    let q = xz / scale_m;
    let c = floor(q);
    return gradient_noise3(vec3<i32>(i32(c.x), i32(c.y), 0), vec3<f32>(q - c, 0.37), seed);
}

// Up to four `brush`es at one place, each times its weight and not read where that is none. One
// call in a loop: the noise is long, and drivers write it out at each call.
fn brushes(xz: vec2<f32>, scales_m: vec4<f32>, seeds: vec4<u32>, weights: vec4<f32>) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    for (var i = 0u; i < 4u; i++) {
        if weights[i] > 0.0 {
            out[i] = weights[i] * brush(xz, scales_m[i], seeds[i]);
        }
    }
    return out;
}

fn cached_brush_corner(
    packed: u32, shift: vec2<u32>, offset: vec3<f32>,
) -> vec2<f32> {
    let ids = (vec2<u32>(packed) >> shift) & vec2<u32>(15u);
    return vec2<f32>(dot(GRADIENTS[ids.x], offset), dot(GRADIENTS[ids.y], offset));
}

fn cached_brush_slice(
    corners: vec4<u32>, shift: vec2<u32>, frac: vec2<f32>, uv: vec2<f32>, z: f32,
) -> vec2<f32> {
    var vals = mat4x2<f32>();
    for (var c = 0u; c < 4u; c += 1u) {
        vals[c] = cached_brush_corner(
            corners[c], shift, vec3<f32>(frac - vec2<f32>(f32(c & 1u), f32(c >> 1u)), z),
        );
    }
    let row_a = vals[0] + (vals[1] - vals[0]) * uv.x;
    let row_b = vals[2] + (vals[3] - vals[2]) * uv.x;
    return row_a + (row_b - row_a) * uv.y;
}

// The same slice of gradient_noise3 as brush(), with the lattice gradient indices read
// from a shared buffer. Each channel selects one seed's packed byte. The climate warp
// reads both seeds together, and repeated shifts let the compiler keep one channel.
fn cached_brush(xz: vec2<f32>, scale_m: f32, shift: vec2<u32>) -> vec2<f32> {
    let q = xz / scale_m;
    let base = floor(q);
    let frac = q - base;
    let width = coarse_noise(0u);
    let cell = vec2<u32>(vec2<i32>(base) + vec2<i32>(i32(width / 2u)));
    let i = 1u + cell.y * width + cell.x;
    var corners = vec4<u32>(0u);
    for (var c = 0u; c < 4u; c += 1u) {
        corners[c] = coarse_noise(i + (c & 1u) + (c >> 1u) * width);
    }
    let uv = vec2<f32>(fade(frac.x), fade(frac.y));
    var lower = vec2<f32>(0.0);
    var upper = vec2<f32>(0.0);
    for (var k = 0u; k < 2u; k += 1u) {
        let slice = cached_brush_slice(corners, shift + vec2<u32>(4u * k), frac, uv, 0.37 - f32(k));
        if k == 0u {
            lower = slice;
        } else {
            upper = slice;
        }
    }
    return (lower + (upper - lower) * fade(0.37)) * NOISE_SCALE;
}

// Fades a noise octave out as it shrinks below a couple of pixels, so it never aliases.
fn octave_weight(footprint_m: f32, scale_m: f32) -> f32 {
    return 1.0 - smoothstep(0.25, 0.6, footprint_m / scale_m);
}

// An octave that has fully faded out contributes zero without evaluating gradient noise.
fn weighted_brush(xz: vec2<f32>, scale_m: f32, seed: u32, footprint_m: f32, detail: f32) -> f32 {
    let weight = octave_weight(footprint_m, scale_m) * detail;
    if weight <= 0.0 {
        return 0.0;
    }
    return brush(xz, scale_m, seed) * weight;
}

// Tonal variation between distant stands, including on the simplified terrain tier.
// Only evaluate scales that still span several pixels at this viewing angle.
fn stand_noise(xz: vec2<f32>, scale: f32, footprint: f32, seed: u32) -> f32 {
    let weight = octave_weight(footprint, scale);
    if weight <= 0.0 {
        return 0.0;
    }
    let q = xz / scale;
    return weight * gradient_noise2(vec2<i32>(floor(q)), fract(q), seed);
}

// Up to four `stand_noise`s at one place, as `brushes`: none where a scale is 0.
fn stand_noises(xz: vec2<f32>, scales: vec4<f32>, footprint: f32, seeds: vec4<u32>) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    for (var i = 0u; i < 4u; i++) {
        if scales[i] > 0.0 {
            out[i] = stand_noise(xz, scales[i], footprint, seeds[i]);
        }
    }
    return out;
}

// Gradient noise at a planet-fixed position p (m, from planet_position_m), so the pattern stays
// put whichever region centre the place is entered from (the sand-sea mask, the dune warp, the
// stony plain and the band warp; not the dunes' crest phase, see desert_at). |p| is about
// 6.4e6 m, so p / scale_m fits an i32 cell for any scale; at scales of 30 m or more the f32
// fraction resolves a cell to 1/64 or better, which is plenty for value noise.
fn planet_noise(p: vec3<f32>, scale_m: f32, seed: u32) -> f32 {
    let q = p / scale_m;
    let c = floor(q);
    return gradient_noise3(vec3<i32>(c), q - c, seed);
}

// Up to four `planet_noise`s at one place, as `brushes`.
fn planet_noises(p: vec3<f32>, scales_m: vec4<f32>, seeds: vec4<u32>, weights: vec4<f32>) -> vec4<f32> {
    var out = vec4<f32>(0.0);
    for (var i = 0u; i < 4u; i++) {
        if weights[i] > 0.0 {
            out[i] = weights[i] * planet_noise(p, scales_m[i], seeds[i]);
        }
    }
    return out;
}

// The slope at which bands on dry, bare ground reach full weight (BAND_FULL_SLOPE in material.rs);
// they ramp in from look.patterns.w (0.06), so steeper ground reads stronger and level plains none.
const BAND_FULL_SLOPE: f32 = 0.2;

// Rock strata (spec §5.5). Each layer cuts the warped height into cells of its own thickness and
// gives every cell a random (value, hue) in -1..1; three layers at 0.4, 1 and 1.7 times
// look.patterns.y (14, 35 and 60 m) overlap into bands of mixed thickness (10-60 m), so the
// stack does not read as stripes. A layer fades out as the vertical extent of a pixel
// (`vertical_m`) approaches its thickness, so the bands never alias.
fn band_layer(h: f32, thickness_m: f32, seed: u32, vertical_m: f32) -> vec2<f32> {
    let cell = i32(floor(h / thickness_m));
    var ab = vec2<f32>(0.0);
    for (var k = 0u; k < 2u; k += 1u) {
        ab[k] = f32(hash3(vec3<i32>(cell, i32(k), 0), seed + k) >> 8u) / 8388608.0 - 1.0;
    }
    return ab * octave_weight(vertical_m, thickness_m);
}

// The strata's colour factor at the planet position p and true height: value +-20 % and a
// warm-cool hue of a few percent, per band. The height is warped by km-scale planet noise of
// amplitude look.patterns.z, so the layers dip and fold, the same way on every visit.
fn band_tint(p: vec3<f32>, height: f32, vertical_m: f32) -> vec3<f32> {
    let warp = look.patterns.z
        * dot(planet_noises(
            p, vec4<f32>(4000.0, 1300.0, 1.0, 1.0), vec4<u32>(301u, 303u, 0u, 0u), vec4<f32>(0.7, 0.3, 0.0, 0.0),
        ), vec4<f32>(1.0));
    let h = height + warp;
    let t = look.patterns.y;
    let thickness = t * vec3<f32>(0.4, 1.0, 1.7);
    let seeds = vec3<u32>(311u, 317u, 331u);
    let shares = vec3<f32>(0.35, 0.45, 0.55);
    var both = vec2<f32>(0.0);
    for (var i = 0u; i < 3u; i++) {
        both += shares[i] * band_layer(h, thickness[i], seeds[i], vertical_m);
    }
    both = clamp(both, vec2<f32>(-1.0), vec2<f32>(1.0));
    return (1.0 + 0.2 * both.x)
        * mix(vec3<f32>(1.03, 1.0, 0.96), vec3<f32>(0.97, 1.0, 1.04), 0.5 + 0.5 * both.y);
}

// The sand seas (spec §5.3). The mask is planet-position noise at look.patterns.x (40 km) and a
// third of it; above SAND_SEA_EDGE's centre (0.14, the 70th percentile of the mask over the
// sphere) lies sand sea, so about 30 % of desert ground is erg and the rest stony plain.
// The seeds (213, 225) are arbitrary; this pair puts the Sahara review scenes' centre (23 N, 10 E)
// on an erg with stony plain in view, so both looks can be checked.
const SAND_SEA_DETAIL: f32 = 0.5;
const SAND_SEA_EDGE: vec2<f32> = vec2<f32>(0.10, 0.18);
// Dune heights (m): the main and small crests. Shading only; the geometry stays the height field.
const DUNE_HEIGHT_M: f32 = 25.0;
const DUNE_SMALL_HEIGHT_M: f32 = 6.0;
// The share of a dune's cycle taken by the windward face; the lee (slip face) takes the rest,
// so windward to lee is 4:1 and the lee is four times as steep.
const DUNE_WINDWARD: f32 = 0.8;
// Forward-difference step (m) for the warp's gradient (the warp's finest scale is 600 m).
const DUNE_WARP_STEP_M: f32 = 40.0;
// Sand seas lie on flat ground: the erg fades out between these true slopes (rise over run) and
// the desert there is stony plain, so the dunes' tilt never rides on a hillside's. Mirrored as
// DUNE_SLOPE in material.rs.
const DUNE_SLOPE: vec2<f32> = vec2<f32>(0.03, 0.07);
// How far the dunes may turn a face away from the sun: this share of the way from facing straight
// up to the terminator, counting the terrain's own (exaggerated) tilt (bound_dune_tilt). At 0.25
// a slip face turned from the sun keeps about three quarters of level ground's sunlight, above
// the ramp's shade step, so it reads as soft shade and never as a black line (0.4-0.5 still
// dropped into the step at the Grand Canyon plateau edge). Mirrored as DUNE_AWAY_LIMIT in
// material.rs, whose bound_dune_tilt mirror is property-tested.
const DUNE_AWAY_LIMIT: f32 = 0.25;
const PI: f32 = 3.14159265;

// The static warps of the dunes at p: x the main crests', in main cycles, so they wander and
// fork; y the small crests' own, in small cycles. Planet-fixed and time-independent, so the creep
// (the phase alone moves) is exactly periodic.
fn dune_warp(p: vec3<f32>) -> vec2<f32> {
    let n = planet_noises(
        p, vec4<f32>(5000.0, 1800.0, 600.0, 1.0), vec4<u32>(227u, 229u, 233u, 0u), vec4<f32>(0.75, 0.3, 0.6, 0.0),
    );
    return vec2<f32>(n.x + n.y, n.z);
}

// The dune profile at phase u (any real; one cycle per crest): x the height (0 in the trough,
// 1 on the crest), y its derivative d/du. The windward face rises over DUNE_WINDWARD of the cycle
// and the slip face falls over the rest, both as half cosines, so crest and trough are smooth
// (no aliasing edge) and the lee is steeper by DUNE_WINDWARD / (1 - DUNE_WINDWARD).
fn dune_profile(u: f32) -> vec2<f32> {
    let f = fract(u);
    let lee = f >= DUNE_WINDWARD;
    let span = select(DUNE_WINDWARD, 1.0 - DUNE_WINDWARD, lee);
    let s = select(f, 1.0 - f, lee) / span;
    let slope = 0.5 * PI * sin(PI * s) / span;
    return vec2<f32>(0.5 - 0.5 * cos(PI * s), select(slope, -slope, lee));
}

// The profile's band-limited stand-in for when the slip face is too narrow to draw: one
// sinusoid per cycle with its crest where dune_profile's is, so the sharp profile can fade into
// it without the crests jumping.
fn dune_profile_soft(u: f32) -> vec2<f32> {
    let a = 2.0 * PI * (u - DUNE_WINDWARD);
    return vec2<f32>(0.5 + 0.5 * cos(a), -PI * sin(a));
}

// The desert's look at one pixel: the sand-sea weight, the dunes' normal tilt (per unit sand-sea
// weight, before the masks; like the fragment's `gradient`, minus the height's rise over run),
// the crest tone (-0.5 trough .. 0.5 crest, faded) and the stony plain's gravel and mottling.
struct Desert {
    sea: f32,
    gradient: vec2<f32>,
    tone: f32,
    gravel: f32,
    mottle: f32,
}

// xz is the region-local position, p its planet position; footprint the pixel's size (m); worked
// the cropland plus built share, which turns the sand sea to stony plain (FARMED_ERG_GONE). It is
// weighed here, not on the result, so the stony plain's detail below is drawn wherever it shows.
fn desert_at(
    xz: vec2<f32>, p: vec3<f32>, footprint: f32, slope: f32, fine_detail: f32, medium_detail: f32,
    worked: f32,
) -> Desert {
    var d: Desert;
    let seas = planet_noises(
        p, vec4<f32>(look.patterns.x, look.patterns.x / 3.0, 1.0, 1.0), vec4<u32>(213u, 225u, 0u, 0u),
        vec4<f32>(1.0, SAND_SEA_DETAIL, 0.0, 0.0),
    );
    let mask = seas.x + seas.y;
    let raw_sea = smoothstep(SAND_SEA_EDGE.x, SAND_SEA_EDGE.y, mask)
        * (1.0 - smoothstep(FARMED_ERG_GONE.x, FARMED_ERG_GONE.y, worked));
    d.sea = raw_sea * (1.0 - smoothstep(DUNE_SLOPE.x, DUNE_SLOPE.y, slope));
    d.gradient = vec2<f32>(0.0);
    d.tone = 0.0;
    d.gravel = 0.0;
    d.mottle = 0.0;

    // --no-dunes (wind.w = 0) skips all of it: one test of a uniform the whole frame shares, so
    // every pixel takes the same branch. The sand sea stays (the mask above) as flat, still sand.
    if look.wind.w > 0.5 {
        // The local frame: +x east, +z south, so a planet direction v moves region-local xz by
        // (dot(v, east), -dot(v, north)). W is fixed per region (tangent at the centre); across the
        // region it stays within a degree or two of the local tangent plane.
        let east = look.frame_east.xyz;
        let north = look.frame_north.xyz;
        let t = globals.time;

        // Each octave's sharp profile fades out as its slip face (a fifth of a spacing, the sharpest
        // feature) shrinks below a couple of pixels. The main crests then carry on as a sinusoid,
        // which fades as a whole cycle gets that small, so from 40 km a sand sea is a faint
        // corrugation; the small crests are gone by then.
        let sharp_w = octave_weight(footprint, 0.2 * look.dunes.x);
        let main_w = octave_weight(footprint, 0.5 * look.dunes.x);
        let small_w = octave_weight(footprint, 0.2 * look.dunes.y);
        if d.sea > 0.0 && main_w > 0.0 {
            // The warps, one step east, one step south and here, and their gradients (forward
            // differences).
            var warps = mat3x2<f32>();
            for (var i = 0u; i < 3u; i++) {
                let aside = select(vec3<f32>(0.0), east, i == 0u) - select(vec3<f32>(0.0), north, i == 1u);
                warps[i] = dune_warp(p + aside * DUNE_WARP_STEP_M);
            }
            let w0 = warps[2].x;
            let s0 = warps[2].y;
            let warp_grad = vec2<f32>(warps[0].x - w0, warps[1].x - w0) / DUNE_WARP_STEP_M;
            let small_warp_grad = vec2<f32>(warps[0].y - s0, warps[1].y - s0) / DUNE_WARP_STEP_M;
            // Angular displacement from the uniform's origin. Using the
            // half-angle formula for latitude retains metre-scale precision.
            let radius = look.frame_center.w;
            let ang = length(xz) / radius;
            let sinc = select(sin(ang) / ang, 1.0 - ang * ang / 6.0, ang < 1e-3);
            let c = look.frame_center.xyz;
            let h = length(c.xz);
            let tangent = (east * xz.x - north * xz.y) * (sinc / radius);
            let half_sine = sin(0.5 * ang);
            let delta = tangent - 2.0 * half_sine * half_sine * c;
            let point = c + delta;
            let horizontal = max(length(point.xz), 1e-6);
            let angles = vec2<f32>(
                atan2(dot(delta, east), h * cos(ang) + dot(tangent.xz, vec2<f32>(east.z * -1.0, east.x))),
                2.0 * atan2(delta.y, horizontal + h)
            );
            let latitude = degrees(atan2(point.y, horizontal));
            let band = clamp((latitude + 65.0) / 30.0, 0.0, 5.0);
            let first = u32(floor(band));
            let blend = smoothstep(0.0, 1.0 / 3.0, fract(band));
            let last = min(first + 1u, 5u);
            // A single evaluation outside a transition belt.
            let start = select(first, last, blend >= 1.0);
            let end = select(last, first, blend <= 0.0);
            for (var belt = start; belt <= end; belt += 1u) {
                let weight = select(blend, 1.0 - blend, belt == first);
                let mix_weight = select(weight, 1.0, start == end);
                let wave = look.dune_waves[2u * belt];
                let u = wave.z + dot(angles, wave.xy) + w0 - t / look.dunes.z;
                let big = mix(dune_profile_soft(u), dune_profile(u), sharp_w) * main_w;
                let grad = vec2<f32>(wave.x / horizontal, -wave.y) / radius + warp_grad;
                d.gradient -= mix_weight * DUNE_HEIGHT_M * big.y * grad;
                d.tone += mix_weight * (big.x - 0.5 * main_w);
                if small_w > 0.0 {
                    let ratio = look.dunes.x / look.dunes.y;
                    let wave2 = look.dune_waves[2u * belt + 1u];
                    let u2 = wave2.z + dot(angles, wave2.xy) + w0 * ratio + s0 - t / look.dunes.w;
                    let small = dune_profile(u2);
                    let grad2 = vec2<f32>(wave2.x / horizontal, -wave2.y) / radius + warp_grad * ratio + small_warp_grad;
                    d.gradient -= mix_weight * DUNE_SMALL_HEIGHT_M * small_w * small.y * grad2;
                    d.tone += mix_weight * 0.4 * (small.x - 0.5) * small_w;
                }
            }
        }
    }

    // The stony plain: darker gravel patches (desert pavement) at 2.5 km and 700 m, and a
    // mottling at 150 m and 35 m.
    if d.sea < 1.0 {
        let scales = vec4<f32>(2500.0, 700.0, 150.0, 35.0);
        let seen = 1.0 - smoothstep(vec4<f32>(0.25), vec4<f32>(0.6), footprint / scales);
        let plain = planet_noises(
            p, scales, vec4<u32>(239u, 241u, 251u, 257u),
            seen * vec4<f32>(1.0, 0.35 * medium_detail, fine_detail, 0.6 * fine_detail),
        );
        d.gravel = smoothstep(-0.25, 0.45, plain.x + plain.y);
        d.mottle = plain.z + plain.w;
    }
    return d;
}

// The close-range colour (M4 Task 5), `timefly_core::terrain::detail::close_range_tint`: litter
// and soil under canopy, grain on sand, speckle on rock and a little brush, from two octaves of
// the integer-cell noise (64 and 16 finest cells), fading in as the pixel footprint falls below
// CLOSE_RANGE_FOOTPRINT_M.y and as the relief's coarsest octave comes in with the LOD. Each term
// is linear in the noise, so a texel keeps its mean colour.
const CLOSE_RANGE_SHIFTS = vec2<u32>(6u, 4u);
const CLOSE_RANGE_SEEDS = vec2<u32>(0x7f1e0d11u, 0x7f1e0d12u);
const CLOSE_RANGE_FOOTPRINT_M = vec2<f32>(1.0, 2.0);
const CLOSE_LITTER = vec3<f32>(0.2, 0.15, 0.05);
const CLOSE_GRAIN: f32 = 0.1;
const CLOSE_SPECKLE: f32 = 0.16;
const CLOSE_BRUSH: f32 = 0.04;
// The canopy floor (design §5.3): up to this much darker times the canopy cover, inside the same
// fade, the cheap stand-in for the shade under trees...
const CANOPY_FLOOR_SHADE: f32 = 0.25;
// ...in forest only: it comes in with the cover over these bounds, the forest stands' own gate
// (`stands` in `paint`), so open country (savanna, scrub, sparse desert shrubs) keeps its
// palette. Its sparse plants cannot hide the shade's edge, which drew a dark disc round the
// camera on open sand (2026-12-03). `timefly_core::terrain::detail::CANOPY_FLOOR_FOREST`.
const CANOPY_FLOOR_FOREST = vec2<f32>(0.6, 0.82);

// ...only where the plants are drawn: it fades out with the distance from the camera over the
// shrubs' range and crossfade band (look.plants.xy), so its edge is where the understorey's is
// (ruling R5-6; a footprint gate drew a darker band following a camera 150-300 m up).
// `timefly_core::terrain::detail::canopy_floor_fade`.
fn canopy_floor_fade(distance: f32) -> f32 {
    return 1.0 - smoothstep(
        look.plants.x - 0.5 * look.plants.y, look.plants.x + 0.5 * look.plants.y, distance,
    );
}

struct CloseRange {
    // The colour's per-channel factor (mean about 1 over a texel).
    factor: vec3<f32>,
    // The canopy floor's darkening: the colour times 1 - shade.
    shade: f32,
}

// `quad` is the finest quad; `cell` and `offset` the pixel's whole finest cells and fraction.
fn close_range(
    cell: vec2<u32>,
    offset: vec2<f32>,
    quad: f32,
    footprint: f32,
    cover: f32,
    sand: f32,
    rock: f32,
    snow: f32,
    relief: f32,
    canopy: f32,
    noise_detail: f32,
) -> CloseRange {
    // Fading in with the pixel's footprint and, like the relief, with its LOD: only where some
    // relief is drawn (within about a kilometre of a low camera), which also bounds its cost.
    let fade = (1.0 - smoothstep(CLOSE_RANGE_FOOTPRINT_M.x, CLOSE_RANGE_FOOTPRINT_M.y, footprint))
        * relief;
    let forest = smoothstep(CANOPY_FLOOR_FOREST.x, CANOPY_FLOOR_FOREST.y, cover);
    let shade = CANOPY_FLOOR_SHADE * cover * forest * fade * canopy;
    let noise_fade = fade * noise_detail;
    if noise_fade <= 0.0 {
        return CloseRange(vec3<f32>(1.0), shade);
    }
    let fine_cell = f32(1u << CLOSE_RANGE_SHIFTS.y) * quad;
    var cn = vec2<f32>(0.0);
    for (var i = 0u; i < 2u; i += 1u) {
        cn[i] = cell_octave_noise(cell, offset, CLOSE_RANGE_SHIFTS[i], CLOSE_RANGE_SEEDS[i]);
    }
    let n64 = cn.x;
    let n16 = cn.y * octave_weight(footprint, fine_cell);
    let litter = cover * (0.65 * n64 + 0.35 * n16);
    let value = sand * CLOSE_GRAIN * (0.35 * n64 + 0.65 * n16)
        + rock * CLOSE_SPECKLE * (0.3 * n64 + 0.7 * n16)
        + CLOSE_BRUSH * n16;
    let k = noise_fade * (1.0 - snow);
    return CloseRange(vec3<f32>(1.0) + k * (litter * CLOSE_LITTER + vec3<f32>(value)), shade);
}

// What `paint` returns: the albedo (linear), the snow cover (0..1, which lights differently),
// the dune weight (sand sea, less rock and snow, 0..1) and the dunes' normal tilt in region-local
// xz (already weighted), which adds to the fragment's shading tilt.
struct Paint {
    albedo: vec3<f32>,
    snow: f32,
    sand: f32,
    dune_gradient: vec2<f32>,
    // The natural surfaces' weights (sum 1): soil, sand, rock face (xyz of the first), gravel,
    // grass, moss (of the second), as NATURAL_*'s order.
    natural_a: vec3<f32>,
    natural_b: vec3<f32>,
    // The share of still water lit as the real water is: the painted canals and lakes.
    water: f32,
    // A river bank's rise per metre along x and z.
    bank_climb: vec2<f32>,
}

// The painted albedo (linear) at xz for the ground there without its detail relief
// (`ground_heights`), the flat-terrain slope (rise over run), the pixel footprint (m), the
// pixel's whole finest cells and fraction (for the close-range colour), the relief's coarsest
// octave weight there, the pixel's distance from the camera (m), the canyon's rock layer and the
// river there.
fn paint(
    params: TerrainParams,
    xz: vec2<f32>,
    heights: GroundHeights,
    slope: f32,
    footprint: f32,
    cell: vec2<u32>,
    offset: vec2<f32>,
    relief: f32,
    camera_distance: f32,
    strata_rock: vec4<f32>,
    river: RiverNear,
) -> Paint {
    let height = heights.height;
    // Keep the large patterns in place. Fade the finer octaves first, then the medium ones.
    let reduction = params.origin.w;
    let fine_detail = 1.0 - smoothstep(0.0, 0.65, reduction);
    let medium_detail = 1.0 - smoothstep(0.35, 1.0, reduction);
    // The class boundaries come from 1.85 km climate data and read as stair-steps; warping the
    // lookup with two noise scales turns them into ragged, brushy edges (the heights are not
    // warped, so the land and sea stay where the data put them).
    let coarse_brush_weight = octave_weight(footprint, 2500.0);
    let cb_count = select(1u, 2u, coarse_brush_weight > 0.0);
    var warp = vec2<f32>(0.0);
    var n2k = 0.0;
    for (var cb_i = 0u; cb_i < cb_count; cb_i += 1u) {
        let cb_scale = select(3000.0, 2500.0, cb_i == 1u);
        let cb_shift = select(vec2<u32>(0u, 8u), vec2<u32>(16u), cb_i == 1u);
        let cb_val = cached_brush(xz, cb_scale, cb_shift);
        if cb_i == 0u {
            warp = cb_val * 1100.0;
        } else {
            n2k = cb_val.x * coarse_brush_weight;
        }
    }
    let fine_warp_weight = octave_weight(footprint, 600.0) * medium_detail;
    // With the two tones the paint is brushed with below, plus the fine canopy grain.
    let stroke_scales = vec4<f32>(600.0, 600.0, 400.0, 60.0);
    let stroke_seeds = vec4<u32>(107u, 109u, 11u, 23u);
    let stroke_weights = vec4<f32>(
        vec2<f32>(280.0 * fine_warp_weight),
        octave_weight(footprint, 400.0) * medium_detail,
        octave_weight(footprint, 60.0) * fine_detail,
    );
    var strokes = vec4<f32>(0.0);
    var n9 = 0.0;
    for (var si = 0u; si < 5u; si += 1u) {
        let idx = min(si, 3u);
        let w = select(stroke_weights[idx], octave_weight(footprint, 9.0) * fine_detail, si == 4u);
        if w > 0.0 {
            let scale = select(stroke_scales[idx], 9.0, si == 4u);
            let seed = select(stroke_seeds[idx], 37u, si == 4u);
            let val = brush(xz, scale, seed) * w;
            if si < 4u {
                strokes[si] = val;
            } else {
                n9 = val;
            }
        }
    }
    warp += strokes.xy;
    var surf = surface_at(params, xz + warp);
    // A canyon's rock layers colour its rock (`strata_rock`, premultiplied by the zone's weight).
    surf.rock = surf.rock * (1.0 - strata_rock.a) + strata_rock.rgb;
    // Green banks in dry land: toward the era's broadleaf canopy, by the unwarped riparian
    // weight (the ecology field's distance to the river is the river's own). The overlays painted
    // after it (the strata and rock bands on dry slopes, the desert's sand and stony plain) give
    // way to it by the same weight, so the ribbon reads on a carved valley side as on the flat.
    let tints = tints_at(params, xz);
    let bank = river_bank_at(river, footprint);
    let gallery = bank.x * (1.0 - look.sky_horizon.w);
    let riparian = max(tints.x, gallery);
    let lush = max(RIPARIAN_TINT * tints.x, GALLERY_TINT * gallery);
    // The gallery greens its grass less than its trees, so the bank's canopy stands out as dark
    // clumps over a lighter sward instead of one even lawn.
    let lush_ground = max(RIPARIAN_TINT * tints.x, GALLERY_GROUND_TINT * gallery);
    surf.ground = mix(surf.ground, surf.lush, lush_ground);
    surf.canopy = mix(surf.canopy, surf.lush, lush);
    // The forest map's kind of trees, read unwarped like the riparian green (the map is finer
    // than the climate classes): conifer or broadleaf green, lighter where deciduous.
    let forest = forest_at(params, xz);
    surf.canopy = forest_canopy(surf, forest.kind);
    // Where the map's forest is closer than the biome's own canopy, its forest.
    let map_canopy = mapped_canopy(surf, forest);
    surf.canopy = map_canopy.rgb;
    surf.flags.x = map_canopy.w;
    // Mangrove forest on the tidal mud, read unwarped like the riparian green: the map is finer
    // than the climate classes the warp breaks up.
    let mangrove = smoothstep(MANGROVE_STAND.x, MANGROVE_STAND.y, tints.y);
    surf.ground = mix(surf.ground, MANGROVE_MUD, mangrove);
    surf.canopy = mix(surf.canopy, surf.mangrove, mangrove);
    surf.flags.x = mix(surf.flags.x, MANGROVE_COVER, mangrove);
    surf.sand *= 1.0 - mangrove;
    // Land use (M5 Task 9): the farmed parcels take the canopy, as they take the plants, and the
    // wild ones between keep the forest.
    let district = settlement_clearing(xz);
    var land = district.cover;
    var lu = mix(landuse_at(params, xz), vec4<f32>(1.0, 0.0, 0.0, 1.0), land.y);
    // A city's outline: its built share read a little way off along a smooth warp, so an edge
    // stepped like its footprint's cells (a present-day metro's are 300 m, as coarse as the
    // texels: Cairo's desert edge drew in squares) wanders as a real one does. Only the built
    // share moves; the farmed shares and the clearing keep the ground the plants were placed by.
    // The town's two wander noises (columns: a broad one and a cell-sized one), shared with the
    // streets in town_at so the outline costs one more land-use read and no more noise.
    var wander = mat2x2<f32>(vec2<f32>(0.0), vec2<f32>(0.0));
    if lu.z > 0.0 {
        let broad_and_small = brushes(
            xz, vec4<f32>(1100.0, 1100.0, 300.0, 300.0), vec4<u32>(0x70a2u, 0x70a3u, 0x70abu, 0x70acu),
            vec4<f32>(1.0),
        );
        wander = mat2x2<f32>(broad_and_small.xy, broad_and_small.zw);
        // A town of the past keeps close to its houses (PAST_TOWN_EDGE).
        let past = (1.0 - look.plants.w) * (1.0 - look.sun.w);
        let reach = TOWN_EDGE_WARP_M * mix(1.0, PAST_TOWN_WARP_SHARE, past);
        let built = landuse_at(params, xz + wander * reach).z;
        let edge = mix(1.0, smoothstep(PAST_TOWN_EDGE.x, PAST_TOWN_EDGE.y, built), past);
        lu.z = built * edge * (1.0 - land.y);
    }
    // The dated boundary is sampled at the fragment, after HYDE and city-edge warping.
    // Its holes and uncovered neighbours keep the original sample.
    let surveyed_code = surveyed_land_at(xz);
    let surveyed = surveyed_code & 7u;
    let mapped = surveyed_roof_cell(xz);
    // The same coastal fade also weights town ground. Suppressing generated
    // fields inside a roof cell must not disable that fade at the cell edge.
    let suppressed_fields = surveyed == 0u && mapped != 0u && lu.x + lu.y > 0.002;
    if surveyed != 0u {
        land.y = 0.0;
        // A landmark's lawn lies over the mapped parcel (Lumphini Park's is a park).
        if surveyed != 5u { land.x *= smoothstep(0.0, 0.5, district.lawn); }
        lu = surveyed_shares(surveyed);
        if surveyed == 1u && surf.flags.y < 0.5 {
            surf.flags.x = max(0.8, surf.flags.x);
        }
    } else if mapped != 0u {
        // Only coarse HYDE shares and generated farm strips yield to a dated building block.
        // A mapped agricultural parcel, pasture, garden or plaza keeps its own land cover above.
        lu = vec4<f32>(0.0, 0.0, lu.zw);
        land.z = 0.0;
    }
    // Along a wall's verge a crop parcel turns to grass, as a headland would: the parcels keep
    // their outlines and the wild ground between them stays as it was (zeroing the farmed shares
    // instead bared the land's own ground: sand in Ningxia, forest floor at Badaling).
    let verge = district.verge;
    lu = vec4<f32>(lu.x * (1.0 - verge), lu.y + lu.x * verge, lu.zw);
    // So too on a river's headland (`river_bank_at`): the crop stops short of the bank's green
    // with a sharp edge and grass beyond it. Taking the fields away there instead bared the land's
    // own ground, a dark band of red earth along Madagascar's banks.
    let headland = 1.0 - bank.y;
    lu = vec4<f32>(lu.x * bank.y, lu.y + lu.x * headland, lu.zw);
    // Under ice (7) the land keeps its neighbours' use: the ice covers it, and taking it away
    // ringed a glacier in the texels' squares of closed forest.
    let covered = volcanic_at(params, xz);
    if (covered & 32u) != 0u && (covered & 7u) != 7u {
        lu = vec4<f32>(0.0);
    }
    var farm: Fields;
    if surveyed == SOLAR_COVER {
        // Neither fields nor trees.
        farm.colour = surf.ground;
    } else if (surveyed_code >> 3u) != 0u {
        farm = mapped_field(xz, surveyed_code, surf.ground, footprint);
    } else {
        farm = fields_at(xz, lu.x, lu.y, lu.w, surf.flags.x, surf.ground, footprint, district.strip,
            select(vec2<u32>(0u), district.parcel_refs, surveyed == 0u),
            select(vec2<u32>(0u), district.town_refs, surveyed == 0u));

    }
    // Off the sea's edge: no field in the strip the swash washes over (the shore flag is read
    // unwarped, so lake shores and low plains inland keep theirs). There the parcels give back
    // the canopy they took, so a removed field leaves no bare outline among its wild neighbours.
    let sea_margin = heights.sea_margin;
    // Give the canopy back where the slope excludes cultivation, just as on beaches.
    // Nor on a river's gallery strip, where the clearing leaves the bank's wood too.
    let field_margin = sea_margin * (1.0 - gallery) * (1.0 - smoothstep(0.075, 0.16, slope));
    // A settlement's clearing carries neither forest nor fields: its own open ground.
    let settled = land.x;
    let wild = 1.0 - clamp(lu.w, 0.0, 1.0) * (1.0 - gallery);
    // The cover the land would carry without the clearing, to paint the clearing's grass only
    // where it took the trees away.
    let cover_free = max(min(surf.flags.x * (1.0 + GALLERY_GAIN * gallery), 1.0), GALLERY_COVER * gallery)
        * mix(wild, farm.cover, field_margin);
    // The clearing takes the canopy away only where the land is wooded: on open grass or scrub
    // its scattered trees' mottle stays, so the village's ground reads as the land round it
    // rather than a smooth lawn (the Malagasy highlands, 2026-12-16).
    let wooded = smoothstep(CLEARING_GRASS_COVER.x, CLEARING_GRASS_COVER.y, cover_free);
    let cover = cover_free * (1.0 - settled * wooded);
    let ice = surf.flags.y;
    let shore = surf.flags.z;
    let barren = surf.flags.w;

    let n400 = strokes.z;
    let n60 = strokes.w;

    // Canopy over ground in brushy patches: where the patch noise falls under the cover.
    // The mask stays soft and never quite closes, so forests keep a few glades and light.
    let patches = 0.5 + 0.55 * (0.55 * n2k + 0.3 * n400 + 0.15 * n60);
    let canopy = 0.9 * smoothstep(-0.25, 0.25, cover - patches);
    // The canopy the clearing took away.
    let canopy_cleared = 0.9 * smoothstep(-0.25, 0.25, cover_free - patches) - canopy;
    var c = mix(surf.ground, surf.canopy, canopy);
    // Tree-scale breakup inside the canopy: crowns lit and shaded.
    c = c * (1.0 + canopy * 0.12 * (n60 + 0.8 * n9));

    // As clusters shrink away, maintain the visible pattern of dense forest on
    // the ground. The cover gates this layer so open country keeps its palette.
    let stands = look.plants.z * smoothstep(0.32, 0.72, cover) * canopy
        * smoothstep(600.0, 2200.0, camera_distance);
    let mottles = stand_noises(
        xz, vec4<f32>(select(vec2<f32>(0.0), vec2<f32>(34.0, 135.0), stands > 0.0), 13.0, 0.0),
        footprint, vec4<u32>(619u, 631u, 641u, 0u),
    );
    c *= 1.0 + stands * (0.62 * mottles.x + 0.36 * mottles.y);

    // Keep crown-scale contrast as the last tree meshes fade. The simplified tier
    // drops both fine brush octaves, so carry the pattern through to the fields too.
    let grain = mottles.z;

    // Sand along non-Barren shores, just above the sea. The shore flag marks texels near sea
    // level in a coast's coarse cells, where the sea may stand (the generator's own sea test),
    // so a low plain inland gets none; it is read through the warp, so the height bounds keep
    // the sand at the coast.
    let beach_shore = max(shore, heights.shore);
    let made = shore_ground_at(params, xz);
    let beach = beach_shore * made.z * (1.0 - barren) * (1.0 - smoothstep(1.0, 9.0, height + 6.0 * n60))
        * (1.0 - mangrove);
    // What that shore is made of: ledges of bare rock, higher and more ragged than any beach and
    // off built ground above it, then shingle, then sand. Part shares break into patches.
    var ledge = 0.0;
    var pebbles = 0.0;
    if beach_shore > 0.0 {
        let ragged = 0.35 * n60 + 0.2 * n9;
        let up = 1.0 - smoothstep(LEDGE_TOP_M.x, LEDGE_TOP_M.y, height + 6.0 * n60 + 3.0 * n9);
        let built_over = min(max(settled, smoothstep(0.02, 0.2, lu.z)), 1.0);
        let strand = 1.0 - smoothstep(LEDGE_TOWN_M.x, LEDGE_TOWN_M.y, height + 3.0 * n60);
        ledge = smoothstep(0.05, 0.5, beach_shore) * made.z * (1.0 - barren) * (1.0 - mangrove) * up
            * smoothstep(0.38, 0.62, made.x + ragged * made.x * (1.0 - made.x) * 4.0)
            * max(strand, 1.0 - built_over);
        let loose = made.y / max(1.0 - made.x, 1e-3);
        // A shingle bank ends at its crest rather than thinning out into the grass.
        pebbles = smoothstep(0.35, 0.75, beach) * (1.0 - ledge)
            * smoothstep(0.35, 0.65, loose - 1.6 * ragged * loose * (1.0 - loose));
    }
    // A river's bank, out of the towns, whose rivers run between quays.
    let bank_face = bank_face_at(river, footprint, 0.6 * n9 + 0.4 * n60);
    let bank_cover = bank_face.cover * (1.0 - smoothstep(0.1, 0.4, lu.z)) * (1.0 - ledge);
    // No crop, grass or paving is laid over them.
    let bared = max(max(max(beach, ledge), pebbles), bank_cover);
    c = mix(c, BEACH_SAND, beach * 0.6 * (1.0 - ledge) * (1.0 - pebbles));
    c = mix(c, SHINGLE * (1.0 + 0.15 * n60 + 0.2 * n9), pebbles * 0.9);
    // The rock of a biome is a dry slope's, stained by its soil; the sea washes it clean, and
    // joints and hollows mottle it.
    let joints = mix(1.0, smoothstep(0.0, 0.1, abs(n9)), JOINT_DARK * fine_detail * octave_weight(footprint, 9.0));
    let washed = mix(surf.rock, WASHED_ROCK, 0.85) * (1.0 + 0.22 * n60 + 0.3 * n9) * joints;
    c = mix(c, washed, ledge);
    c = mix(c, bank_face.colour * (1.0 + 0.1 * n60 + 0.14 * n9), bank_cover);
    let tide = 1.0 - smoothstep(TIDE_TOP_M.x, TIDE_TOP_M.y, height + 0.5 * n9);
    c *= 1.0 - TIDE_DARK * tide * max(ledge, 0.5 * pebbles);

    // Microbial mats: a green-grey tint on Barren-era shores, in patches.
    let near_sea = 1.0 - smoothstep(10.0, 20.0, abs(height));
    let mats = shore * barren * near_sea * smoothstep(-0.25, 0.25, n400 + 0.5 * n60);
    c = mix(c, MICROBIAL_MAT, mats * 0.55);

    // Rock above a slope of 0.6 (31 degrees), with a ragged edge (applied after the deserts).
    let rock = smoothstep(0.5, 0.7, slope + 0.12 * n60 + 0.06 * n9);

    // Rock strata (spec §5.5), applied before the snow so snow edges keep their full cover: on
    // cliffs, and on slopes of dry or bare ground (exposure >= 0.8) with a weight that grows from
    // look.patterns.w to BAND_FULL_SLOPE, scaled by how exposed the rock is. Not under canopy
    // (a true zero), on beaches, on microbial mats (an era signature) or on dune sand (below).
    // The weight also fades with the strata's visibility, so ground too far away to show bands
    // keeps its own colour instead of turning rock-coloured.
    let moderate = smoothstep(0.7, 0.8, surf.exposure)
        * smoothstep(look.patterns.w, BAND_FULL_SLOPE, slope);
    let vertical_m = slope * footprint;
    let visible = octave_weight(vertical_m, 1.7 * look.patterns.y);
    let band_ground = surf.exposure * max(rock, moderate) * (1.0 - min(canopy / 0.9, 1.0))
        * (1.0 - beach) * (1.0 - mats) * visible * (1.0 - riparian);

    // Deserts (spec §5.3): sand seas with creeping dunes, and stony plain elsewhere. The sand
    // weight blends like every other surface value, so desert edges stay soft. No dunes under
    // the sea (the water plane covers height < 0) or on beaches; rock and snow are masked below.
    // Nor on a river's green bank (RIPARIAN_DESERT_GONE), and the erg turns to stony plain on
    // farmed and built land (FARMED_ERG_GONE).
    var dune_sea = 0.0;
    var dune_gradient = vec2<f32>(0.0);
    let desert_ground = surf.sand * (1.0 - canopy) * (1.0 - beach) * smoothstep(0.0, 2.0, height)
        * (1.0 - smoothstep(0.0, RIPARIAN_DESERT_GONE, riparian));
    // The planet position, once, for the desert and the strata (pixels needing neither skip it).
    var pp = vec3<f32>(0.0);
    var stony_ground = 0.0;
    if desert_ground > 0.0 || band_ground > 0.0 {
        pp = planet_position_m(
            xz, look.frame_center.xyz, look.frame_north.xyz, look.frame_east.xyz, look.frame_center.w
        );
    }
    if desert_ground > 0.0 {
        let desert = desert_at(xz, pp, footprint, slope, fine_detail, medium_detail, lu.x + lu.z);
        let sea = desert.sea;
        dune_sea = desert_ground * sea;
        dune_gradient = desert.gradient;
        // Erg: the ground colour, lighter on crests and darker in the interdune troughs.
        let erg = 1.0 + 0.2 * desert.tone;
        // Stony plain: gravel patches toward the darker, greyer rock colour, and mottling.
        let plain = desert_ground * (1.0 - sea);
        stony_ground = plain * (0.25 + 0.5 * desert.gravel);
        let gravel = mix(c, surf.rock * 0.8, 0.35 * desert.gravel);
        let stony = gravel * (1.0 + 0.18 * desert.mottle);
        c = mix(c, stony, plain);
        c = c * mix(1.0, erg, dune_sea);
    }

    // Fields and pasture (M5 Task 9) on open, gentle ground: not under the canopy that is
    // left, on beaches, mats or sand seas, nor on slopes steeper than about 1 in 7, nor at the
    // sea's edge.
    let farmable = (1.0 - canopy) * (1.0 - bared) * (1.0 - mats) * (1.0 - dune_sea);
    var field_weight = 0.0;
    var field_tilled = 0.0;
    var field_crop = 0.0;
    // The field the clearing took away.
    var field_cleared = 0.0;
    if farmable > 0.0 && lu.x + lu.y > 0.002 {
        field_cleared = farm.weight * farmable * field_margin * settled;
        field_weight = farm.weight * farmable * field_margin * (1.0 - settled);
        field_tilled = farm.tilled;
        field_crop = farm.crop;
        c = mix(c, farm.colour, field_weight);
    }
    // Meadow on the wild parcels the clearing bared beyond the fields (MEADOW_GREEN's docs), where
    // the land grows wood: grass, as a settlement's clearing is.
    let farmed_share = lu.x + lu.y + lu.z;
    let wild_cleared = clamp((lu.w - farmed_share) / max(1.0 - farmed_share, 0.05), 0.0, 1.0);
    if wild_cleared > 0.0 {
        let grassy = smoothstep(CLEARING_GRASS_COVER.x, CLEARING_GRASS_COVER.y, surf.flags.x);
        let meadow = wild_cleared * grassy * farmable * (1.0 - field_weight);
        c = mix(c, mix(surf.ground, PASTURE, MEADOW_GREEN), meadow * FIELD_STRENGTH);
    }
    // Land in bloom, off the crops, the towns and the clearings: grazed moors and hills flower too.
    let bloom = bloom_over(xz, height, canopy, footprint);
    if bloom.a > 0.0 {
        let open = (1.0 - bared) * (1.0 - mats) * (1.0 - dune_sea) * (1.0 - settled)
            * (1.0 - clamp(field_crop + lu.z, 0.0, 1.0));
        c = mix(c, bloom.rgb * (1.0 + 0.16 * n60 + 0.2 * n9), bloom.a * open);
    }
    if surveyed == SOLAR_COVER {
        c = mix(c, solar_ground(xz, surveyed_code, c, footprint, 1.0 - smoothstep(SOLAR_STAND_M.x, SOLAR_STAND_M.y, camera_distance)),
            (1.0 - bared) * (1.0 - settled));
    }
    // Built ground, its edges, a laid district and a campus are painted with these.
    var town_brush: TownBrushes;
    if lu.z > TOWN_BUILT.x - 0.12 || district.paved > 0.0 || district.lawn > 0.0 || district.forecourt > 0.0 {
        town_brush = town_brushes(xz);
    }
    // The clearing is the village's own ground, never field or forest (both are gone above).
    // Where it took a field away it is grazed grass, a pasture parcel's colour weighed as the
    // field was, with the field's grain: from afar it has the farmland's tone round it, without
    // parcels or crops (a pale bare-ground oval sat among the Malagasy highlands' pastures,
    // 2026-12-16). Where it took trees away it is grass only where the land grows wood; on open
    // grass or in dry country it keeps the land's own colour, so it doesn't read as a flat lawn
    // (the Giza plateau, 2026-12-08).
    if settled > 0.0 {
        let grazed = mix(surf.ground, PASTURE, 0.7) * (0.96 + 0.08 * (n400 + n60));
        c = mix(c, grazed, field_cleared * (1.0 - bared));
        let grassy = smoothstep(CLEARING_GRASS_COVER.x, CLEARING_GRASS_COVER.y, surf.flags.x);
        let removed = smoothstep(0.0, CLEARING_REMOVED_FULL, canopy_cleared);
        let tone = dot(c, LUMA) / max(dot(surf.ground, LUMA), 0.02);
        let green = mix(c, PASTURE * tone, 0.7);
        c = mix(c, green, grassy * removed * FIELD_STRENGTH * (1.0 - bared));
        // A campus's grounds are mown whatever they took: in a town, whose built share grows
        // neither wood nor field, the paint above left them bare soil (Waterloo, 2026-12-22).
        // They are the lawn of the garden suburb round them, so no edge shows between the two.
        if district.lawn > 0.0 {
            let lawn = garden_lots(town_brush.lawns, footprint, 1.0 - surf.sand, surf.ground);
            c = mix(c, lawn, smoothstep(0.0, 0.5, district.lawn) * (1.0 - beach));
        }
        // A desert city's forecourts: without their paving the hotels stood on bare sand.
        if district.forecourt > 0.0 {
            let slabs = SURFACE_PLAZA * (0.9 + 0.1 * town_brush.lawns.x + 0.08 * town_brush.lawns.z);
            c = mix(c, slabs, smoothstep(0.0, 0.5, district.forecourt) * (1.0 - beach));
        }
    }
    c *= 1.0 + grain * (0.16 * reduction + 0.78 * stands + 0.22 * (field_weight + field_cleared));
    // A city's built-over ground: its roofscape (city fabric), outside the settlements' own
    // clearings, whose houses stand there themselves, and off a verge: a skyline's open ground
    // (Central Park), whose edge the land use's built cells straddle, is grass to its edge.
    // Near the camera, carry the district ground up to the walls on both
    // sides of a survey boundary. Otherwise 12 m cells outline diagonal roofs.
    let near = district.paved * (1.0 - smoothstep(TOWN_NEAR_M.x, TOWN_NEAR_M.y, camera_distance));
    let detached = (district.street_code & 0xfu) == 6u;
    // A garden suburb's lots reach as far as its built ground does, not only the near band:
    // past it the lawn stopped in a ring round the camera, with the roofscape's brown beyond.
    // Where a district is laid (the settlement tiles near the camera) it says; past them, the
    // region's city does (`look.sun.w`), so the lawn carries to the horizon with no edge where
    // the districts end. A laid district that isn't one (a dense core) keeps its roofscape.
    // A rect laid over its district (a park, a civic lot's ground) in a garden-suburb region
    // keeps the lawn round it far off, not the roofscape.
    let over = (district.street_code & STREET_OVER) != 0u;
    let garden = select(select(look.sun.w * (1.0 - district.paved), look.sun.w, over), district.paved, detached);
    var garden_ground = c;
    if garden > 0.0 && lu.z > TOWN_BUILT.x - 0.12 {
        let grassy = smoothstep(CLEARING_GRASS_COVER.x, CLEARING_GRASS_COVER.y, surf.flags.x);
        garden_ground = garden_lots(town_brush.lawns, footprint, grassy * (1.0 - surf.sand), surf.ground);
    }
    // A district paved with stone (cobbles, setts, slabs) is paved so up to its houses' walls,
    // not to the edge of their 12 m cells.
    let lane_code = district.street_code & 0xfu;
    let stones = lane_code >= 1u && lane_code <= 3u;
    // A playground's park (its lawn and play area, `settlement::playgrounds`) is laid over the
    // ground round it wherever it reaches, mapped blocks and open land too: the mapped ones
    // stand between present-day buildings, often in a park.
    // A civic lot's car park, forecourt or field (`civic`) is wide enough to read from far off.
    let lot_ground = ((district.street_code >> 4u) & 0xfu) >= 11u;
    // So is a Maya patio's plastered floor (`maya::patio_district`), which ends in a clean line.
    let patio = lane_code == 8u && ((district.street_code >> 4u) & 0xfu) == 5u;
    let edge = 0.2 + 0.5 * footprint;
    let floor_share = select(1.0, smoothstep(-edge, edge, district.paved_inside_m), patio);
    let park_weight = select(near, district.paved, lot_ground || patio) * floor_share
        * select(0.0, 1.0, over && lane_code >= 8u && lane_code <= 10u);
    // The district's own ground, wherever one of the uses below shows it.
    var district_ground = garden_ground;
    let laid = !detached && lu.z > TOWN_BUILT.x - 0.12;
    if park_weight > 0.0 || (near > 0.0 && (laid || (stones && mapped != 0u))) {
        district_ground = city_ground(
            xz, town_brush.lawns, district.street_code, district.paved_inside_m,
            district.paved_uv, district.paved_half, footprint,
        );
    }
    // Street reservations outlive the meshes. Ease back to the
    // roofscape across the chunks at the edge of the road draw range.
    var streets = 0.0;
    if lu.z > TOWN_BUILT.x - 0.12 {
        let range = distance(xz, to_local(params, params.camera.xz));
        let diagonal = SURVEY_CHUNK_M * sqrt(2.0);
        let road_fade = smoothstep(SURVEY_MESH_M - diagonal, SURVEY_MESH_M + 2.0 * diagonal, range);
        streets = surveyed_streets(xz) * (1.0 - road_fade);
    }
    // Mapped streets have their own surface. Keep the generic paving
    // close to the eye so it doesn't wash out their contrast from above.
    let mapped_paving = select(0.0, streets, !detached && !over && (district.street_code & 0xfu) == 4u);
    let paving = near * (1.0 - mapped_paving * smoothstep(300.0, 650.0, camera_distance));
    // A golf course's rough, over fields, scrub and sand; the town's own ground lies over it.
    let golf = golf_ground(xz, footprint);
    c = mix(c, golf.ground.rgb, golf.rough * sea_margin * (1.0 - beach));
    if mapped != 0u {
        // An OHM block's paved/earth substrate between real houses. Do not manufacture roofs,
        // streets or yard patches inside the surveyed neighborhood. Outside urban land the
        // regional ground and land cover remain visible in mapped courtyards.
        // Only where its houses stand close (`mapped_roofs::PAVED`): round a lone house in a park
        // or a garden the lawn runs to its walls, not a pad of its cells. Its cells skip the town
        // branch below, which lays that lawn on the cells round them, so they lay it here with
        // the same weight; left out, they showed the bare ground under it, a tan pad.
        // In a laid district that isn't a garden suburb every cell is paved, close-set houses or
        // not, as the town branch below paves the ground between the cells: Broadway is so wide
        // that few roofs stand near its middle, and its cells lay there as green squares among
        // the paving (bug shot, 2026-12-27).
        let compact = select(0.0, district.paved, laid && !over);
        let paved = select(compact, 1.0, (mapped & MAPPED_PAVED) != 0u);
        var urban = mix(smoothstep(TOWN_BUILT.x - 0.12, TOWN_BUILT.x, lu.z),
            smoothstep(TOWN_BUILT.x, TOWN_BUILT.y, lu.z), paved);
        if compact > 0.0 {
            urban = mix(urban, town_weight(town_brush.roofs, lu.z), compact);
        }
        var substrate = mix(garden_ground, mix(TRACK, METRO_STREET, look.plants.w), paved);
        if stones {
            substrate = mix(substrate, district_ground, near * paved);
        } else if compact > 0.0 {
            substrate = mix(substrate, district_ground, paving);
        }
        // Only a laid garden district: a surveyed skyline's far blocks (Manhattan from across
        // the river) keep their paved substrate in a garden-suburb region. Its close-set cells
        // too: one big roof passes the share by itself, and stood on a jagged dark patch in the
        // lawn (Waterloo's church colleges, 2026-12-22).
        let lots = select(0.0, district.paved, detached);
        if lots > 0.0 {
            urban = mix(urban, town_weight(town_brush.roofs, lu.z), lots);
            substrate = mix(substrate, garden_ground, lots);
        }
        c = mix(c, substrate, urban * (1.0 - max(settled, verge)) * sea_margin * (1.0 - bared));
        let mask = mapped & 65535u;
        if mask != 0u {
            // Mesh chunks end at a horizontal 3.2 km measured to the chunk centre. Paint the
            // same cap underneath across its 400 m diagonal, including at high altitude.
            let range = distance(xz, to_local(params, params.camera.xz));
            // Pooled, mapped skyline pieces retain a footprint when their entity is capped.
            let diagonal = SURVEY_CHUNK_M * sqrt(2.0);
            let fade = smoothstep(SURVEY_MESH_M - diagonal, SURVEY_MESH_M - 0.5 * diagonal, range);
            // Not where the houses themselves stand near the eye: their 3 m samples came out from
            // under the walls as red steps on the paving (Venice, 2026-12-23).
            let pooled = smoothstep(POOLED_ROOF_FADE_M.x, POOLED_ROOF_FADE_M.y, range);
            let far = select(fade, max(fade, pooled), (mapped & 0x20000000u) != 0u);
            let sub = vec2<u32>(floor(fract(xz / 12.0) * 4.0));
            let roof_sample = f32((mask >> (sub.y * 4u + sub.x)) & 1u);
            let coverage = mix(roof_sample, f32(ones(mask)) / 16.0, smoothstep(2.0, 12.0, footprint));
            let rgb = vec3<u32>((mapped >> 24u) & 15u, (mapped >> 20u) & 15u, (mapped >> 16u) & 15u);
            let roof = pow(vec3<f32>(rgb) / 15.0, vec3<f32>(2.2));
            c = mix(c, roof, far * coverage);
        }
    } else if lu.z > TOWN_BUILT.x - 0.12 {
        let town = town_at(xz, town_brush.roofs, wander, lu.z, footprint, district, camera_distance, streets);
        var far_colour = town.rgb;
        var weight = town.a;
        if garden > 0.0 {
            // Far off, a garden suburb is mostly its lawns between scattered roofs; and its
            // thinly built edges (GHSL built share under TOWN_BUILT) are suburb, not wild land.
            // Near, where its houses stand themselves, all lawn, as its laid districts are.
            let band = 1.0 - smoothstep(TOWN_NEAR_M.x, TOWN_NEAR_M.y, camera_distance);
            let far_lawn = mix(
                SUBURB_LAWN_SHARE,
                SUBURB_DENSE_LAWN_SHARE,
                smoothstep(SUBURB_DENSE_BUILT.x, SUBURB_DENSE_BUILT.y, lu.z),
            );
            far_colour = mix(town.rgb, garden_ground, mix(far_lawn, 1.0, band) * garden);
            weight = max(weight, garden * smoothstep(TOWN_BUILT.x - 0.12, TOWN_BUILT.x, lu.z));
        }
        // In a garden-suburb region, its farmland stays farmland ([`SUBURB_FARMS_YIELD`]):
        // a built footprint's cells (no crops left) keep their lawn and houses.
        let farms = smoothstep(SUBURB_FARMS_YIELD.x, SUBURB_FARMS_YIELD.y, lu.x + lu.y - lu.z);
        weight *= 1.0 - look.sun.w * farms;
        let town_colour = mix(far_colour, district_ground, paving);
        c = mix(c, town_colour, weight * (1.0 - max(settled, verge)) * sea_margin * (1.0 - beach));
    }
    // A court is laid whole, down to the water: no beach lies over it (Riverside Park's).
    let on_court = (district.street_code & COURT) != 0u;
    let laid_over = park_weight * select(sea_margin * (1.0 - beach), 1.0, on_court);
    let court_cover = select(0.0, laid_over, on_court);
    c = mix(c, district_ground, laid_over);

    c = mix(c, TRACK, land.z * octave_weight(footprint, 4.0) * sea_margin * (1.0 - district.open));
    // The rock on steep slopes (its weight is above).
    c = mix(c, surf.rock, rock * (1.0 - court_cover));
    // The course itself, whatever the land's own paint, down to the beach.
    let golf_cover = golf.ground.a * sea_margin;
    c = mix(c, golf.ground.rgb, golf_cover);
    let dirt = golf.dirt * sea_margin;
    c = mix(c, mix(DIRT, c, DIRT_LAND) * (1.0 - 0.3 * golf.rut), dirt);

    // The strata. Pixels with no weight evaluate no noise. The bands are keyed to `height`, which
    // in a tile is the true bilinear surface, so 14-60 m strata don't slide across the LOD morph
    // ring.
    let band_weight = band_ground * (1.0 - dune_sea);
    if band_weight > 0.0 {
        c = mix(c, surf.rock * band_tint(pp, height, vertical_m), band_weight);
    }

    // Snow: the ice byte, sharpened per pixel by the snowline at the pixel's latitude (north is
    // -z), shed by cliffs, with a painted edge.
    let lat = look.light.w - xz.y / METRES_PER_DEGREE;
    let line = snowline_m(lat, look.relief.y, surf.snow_raise);
    let above = smoothstep(line - 150.0, line + 150.0, height + 140.0 * n400 + 40.0 * n60);
    let cliff = smoothstep(0.9, 1.4, slope);
    let snow_amount = max(ice * (1.0 - 0.6 * cliff), above * step(0.0, height) * (1.0 - cliff));
    let snow = smoothstep(0.35, 0.65, snow_amount + 0.12 * n60 + 0.06 * n9);
    c = mix(c, SNOW, snow);

    // Brush: value jitter, and a warm-cool hue jitter, a few percent each.
    let k = look.light.z;
    let value = 1.0 + k * (n400 + 0.7 * n60 + 0.45 * n9);
    let hue = 0.5 + 0.5 * (0.6 * n2k + 0.4 * n60);
    c = c * value * mix(vec3<f32>(1.035, 1.0, 0.955), vec3<f32>(0.965, 1.0, 1.045), hue);

    // Close range: litter and soil under the canopy cover, grain on sand (sand seas, stony plain
    // and beaches), speckle on rock (slopes and strata), less under snow; the canopy floor's shade.
    let close = close_range(
        cell, offset, params.lattice.x, footprint, cover, max(desert_ground, beach * (1.0 - ledge)),
        max(max(rock, band_weight), ledge), snow, relief, canopy_floor_fade(camera_distance), fine_detail,
    );
    // None on a golf course or a court, which are swept.
    c = c * mix(close.factor * (1.0 - close.shade), vec3<f32>(1.0), max(golf_cover, court_cover) * (1.0 - snow));
    c = mix(c, mix(POND_WATER, PAINTED_SKY, PAINTED_SKY_SHARE), golf.water * sea_margin * (1.0 - snow));
    // The ground marks: paler subsoil where the pebbles were cleared, under any snow; a painted
    // canal's still water between its quays' stone edges, over the town's roofs and streets.
    let dug = footprint < DUG_CANAL_SEEN_M && beside_gorge_water(xz, DUG_CANAL_PAST_M);
    let ground_mark = ground_marks(xz, footprint, dug);
    let marks = ground_mark.cover;
    let mark = marks.x * MARK_STRENGTH * (1.0 - snow);
    if mark > 0.0 {
        let grey = vec3<f32>(dot(c, vec3<f32>(0.3, 0.59, 0.11)));
        c = mix(c, mix(c, grey, MARK_GREY) * MARK_LIFT, mark);
    }
    c = mix(c, vec3<f32>(0.82, 0.82, 0.74), marks.w * (1.0 - snow));
    var still_water = golf.water * sea_margin * (1.0 - snow);
    if marks.y + marks.z > 0.0 {
        c = mix(c, CANAL_QUAY, marks.z);
        still_water = max(still_water, marks.y * (1.0 - snow));
        if terrain_patch(MARK_SLOT).cells.z != 0u {
            c = mix(c, LAGOON_WATER, marks.y);
        } else {
            // The water's sheen drifts on the scale of a few metres.
            let sheen = 0.88 + 0.24 * brush(xz, 9.0, 0xca7a1u);
            let sky = PAINTED_SKY_SHARE * mix(CANAL_SKY_SHARE, 1.0, ground_mark.pond);
            let water = mix(CANAL_WATER, POND_WATER, ground_mark.pond) * sheen;
            c = mix(c, mix(water, PAINTED_SKY, sky), marks.y);
        }
    }
    var p: Paint;
    p.water = still_water;
    p.albedo = max(c, vec3<f32>(0.0));
    p.snow = snow;
    p.sand = dune_sea * (1.0 - rock) * (1.0 - snow);
    p.dune_gradient = dune_gradient * p.sand;
    p.bank_climb = bank_face.climb * bank_cover * (1.0 - snow);
    // The natural surfaces, layered as the colours are: the ground (grass where its colour is
    // green, soil elsewhere) or the canopy's floor (moss and litter), then sand (beaches and the
    // sand seas) and the stony plain's gravel, then rock on slopes and in the strata.
    let ground = surf.ground;
    let green = smoothstep(1.02, 1.25, ground.g / max(max(ground.r, ground.b), 1e-3));
    let sand = max(max(beach, dune_sea), bank_cover * (1.0 - bank_face.gravel));
    let rock_face = max(max(rock, band_weight), ledge);
    // Broken stone and tar: a painted macadam street or a car park's asphalt is as rough as gravel.
    let on_street = district.paved_inside_m < 0.5 * f32((district.street_code >> 8u) & 0xffu);
    let paved_with = select((district.street_code >> 4u) & 0xfu, lane_code, on_street);
    let tarred = select(0.0, near, laid && (paved_with == 4u || paved_with == 11u))
        * (1.0 - max(settled, verge)) * sea_margin * (1.0 - beach);
    let gravel_ground = max(max(max(stony_ground, pebbles), bank_cover * bank_face.gravel), tarred);
    let open = (1.0 - canopy) * (1.0 - sand) * (1.0 - gravel_ground) * (1.0 - rock_face);
    let under = canopy * (1.0 - sand) * (1.0 - gravel_ground) * (1.0 - rock_face);
    // Farmed ground: tilled parcels are soil, crops and pasture grass.
    let farmed = min(field_weight / FIELD_STRENGTH, 1.0);
    let soil_share = mix(1.0 - green, field_tilled, farmed);
    p.natural_a = vec3<f32>(
        open * soil_share,
        sand * (1.0 - gravel_ground) * (1.0 - rock_face),
        rock_face,
    );
    p.natural_b = vec3<f32>(gravel_ground * (1.0 - rock_face), open * (1.0 - soil_share), under);
    // A golf course is grass and sand.
    p.natural_a = mix(p.natural_a, vec3<f32>(0.0, golf.sand, 0.0), golf_cover);
    p.natural_b = mix(p.natural_b, vec3<f32>(0.0, 1.0 - golf.sand, 0.0), golf_cover);
    // A tank circuit is bare soil.
    p.natural_a = mix(p.natural_a, vec3<f32>(1.0, 0.0, 0.0), dirt);
    p.natural_b *= 1.0 - dirt;
    // A court has the finest grain there is, sand's.
    p.natural_a = mix(p.natural_a, vec3<f32>(0.0, 1.0, 0.0), court_cover);
    p.natural_b *= 1.0 - court_cover;
    return p;
}

// The dunes' tilt, bounded so that with the terrain's shading tilt `base` it never turns a face
// more than DUNE_AWAY_LIMIT of the way to the sun's terminator. Unnormalised, N.L is
// sun.y + dot(tilt, sun.xz), so the terminator is dot(tilt, sun.xz) = -sun.y. Only the dune
// tilt's component along sun.xz is limited, and only where it turns the face away; faces turned
// toward the sun, and faces the terrain alone already turns further, keep their tilt (the dunes
// then add nothing away from the sun). The sun is the region sun's direction from the look
// (Bevy's per-view light list is sorted by shadow flags and entity, so a second directional light
// on the terrain layer could take index 0). Mirrored by bound_dune_tilt in material.rs.
fn bound_dune_tilt(base: vec2<f32>, dune: vec2<f32>) -> vec2<f32> {
    let to_sun = look.sun.xyz;
    let across = to_sun.xz;
    let len2 = dot(across, across);
    if to_sun.y <= 0.0 || len2 < 1e-6 {
        return dune;
    }
    let lowest = -DUNE_AWAY_LIMIT * to_sun.y;
    let along = dot(dune, across);
    let allowed = max(along, min(0.0, lowest - dot(base, across)));
    return dune + across * ((allowed - along) / len2);
}

// See GeyserClearings::append. Interpolate cover weights, never class numbers.
fn basin_cover(data: u32, cell: vec2<u32>) -> vec3<f32> {
    let i = cell.y * 256u + cell.x;
    let word = u32(ground_feature(data + i / 32u)[(i / 8u) % 4u]);
    let kind = (word >> (2u * (i % 8u))) & 3u;
    return select(vec3<f32>(0.0), vec3<f32>(1.0), vec3<u32>(kind) == vec3<u32>(0u, 1u, 2u));
}

fn geothermal_ground(xz: vec2<f32>, footprint: f32, base: vec3<f32>) -> vec4<f32> {
    let start = u32(last_feature().y);
    if start == 0u || footprint > 60.0 { return vec4<f32>(base, 0.0); }
    let count = u32(ground_feature(start).x);
    var h = start + 1u;
    var i = 0u;
    while i < count {
        i += 1u;
        let field = ground_feature(h);
        let data = u32(field.z);
        let east = ground_feature(h + 1u).xy;
        let south = vec2<f32>(-east.y, east.x);
        let d = xz - field.xy;
        let p = vec2<f32>(dot(d, east), dot(d, south));
        let edge = max(abs(p.x), abs(p.y));
        if edge >= 1240.0 {
            h = data + 2048u;
            continue;
        }
        let tone_scales = vec4<f32>(29.0, 6.3, 1.3, 0.21);
        let tone_seeds = vec4<u32>(435u, 739u, 73u, 136u);
        var tones = vec4<f32>(0.0);
        for (var ti = 0u; ti < 4u; ti += 1u) {
            let pos = select(p, p + vec2<f32>(tones.z, tones.y) * 0.22, ti == 3u);
            tones[ti] = stand_noise(pos, tone_scales[ti], footprint, tone_seeds[ti]);
        }
        let broad = tones.x;
        let streak = tones.y;
        let fleck = tones.z;
        let grain = tones.w;
        let q = p * 0.1 + 128.0 + vec2<f32>(streak, fleck) * 0.47;
        let c = vec2<u32>(floor(q));
        let w = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), fract(q));
        let cover = mix(
            mix(basin_cover(data, c), basin_cover(data, c + vec2<u32>(1u, 0u)), w.x),
            mix(basin_cover(data, c + vec2<u32>(0u, 1u)), basin_cover(data, c + vec2<u32>(1u)), w.x),
            w.y,
        );
        let soil = ground_feature(h + 2u).rgb;
        let meadow = ground_feature(h + 3u).rgb;
        let wooded = meadow * vec3<f32>(0.33, 0.52, 0.39);
        var color = soil * cover.x + meadow * cover.y + wooded * cover.z
            + base * max(0.0, 1.0 - dot(cover, vec3<f32>(1.0)));
        color *= 1.0 + 0.42 * broad + 0.18 * streak;
        var sinter = 0.0;
        var j = 0u;
        while j < u32(field.w) {
            let idx = j;
            j += 1u;
            let vent = ground_feature(h + 4u + 2u * idx);
            let shape = ground_feature(h + 5u + 2u * idx);
            let v = xz - vent.xy;
            let r = vec2<f32>(dot(v, east), dot(v, south));
            let uv = vec2<f32>(r.x - shape.x * r.y, r.y) / vent.zw;
            let radius = length(uv);
            if radius > 1.7 { continue; }
            // Broken lobes of sinter, with rust-coloured drainage and wet inner lips.
            let runoff = stand_noise(uv * vec2<f32>(6.0, 2.0), 1.0, footprint / vent.z, 357u);
            let rim = radius + 0.38 * runoff + 0.23 * streak + 0.11 * fleck;
            let rust = smoothstep(0.06, 0.44, runoff + 0.42 * fleck + 0.16 * grain)
                * smoothstep(0.14, 0.65, radius);
            let silica = mix(vec3<f32>(0.74, 0.69, 0.60), soil, 0.32 + streak * 0.4);
            let mineral = mix(silica, vec3<f32>(0.46, 0.21, 0.065), 0.85 * rust);
            let deposit = 1.0 - smoothstep(0.68, 1.15, rim);
            sinter = max(sinter, deposit);
            color = mix(color, mineral, deposit);
            let pool = length(r * vec2<f32>(0.93, 1.12)) / shape.y + 0.22 * fleck + 0.09 * grain;
            let water = mix(vec3<f32>(0.018, 0.21, 0.24), vec3<f32>(0.13, 0.55, 0.52),
                smoothstep(0.0, 0.9, pool));
            color *= 0.73 + 0.27 * smoothstep(1.0, 1.65, pool);
            color = mix(color, water, 1.0 - smoothstep(0.84, 1.04, pool));
        }
        let weight = (1.0 - smoothstep(940.0, 1240.0, edge)) * (1.0 - smoothstep(25.0, 60.0, footprint));
        return vec4<f32>(mix(base, color * (1.0 + 0.23 * fleck + 0.19 * grain), weight), weight * sinter);
    }
    return vec4<f32>(base, 0.0);
}

// A page's side in texels, a power of two (`ground_tiles.rs`); ground.wesl mirrors these.
const PAGE: i32 = 256;
// The roughness of dry ground, and how far below it the glossiest goes.
const GROUND_ROUGHNESS: f32 = 0.95;
const GROUND_GLOSS_RANGE: f32 = 0.6;

struct PageVertex {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) job: u32,
}

// One triangle over the pass's viewport, a page.
@vertex
fn vertex(@builtin(vertex_index) v: u32, @builtin(instance_index) job: u32) -> PageVertex {
    let corner = vec2<f32>(f32((v << 1u) & 2u), f32(v & 2u));
    return PageVertex(vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0), job);
}

// How much brighter light thrown back makes a shaded cliff at a great waterfall.
const FALLS_THROWN_LIGHT: vec3<f32> = vec3<f32>(3.1, 2.7, 2.3);
// The colour of a cliff under a seep, against its dry rock.
const SEEP_STAIN: vec3<f32> = vec3<f32>(0.45, 0.5, 0.58);

struct Texel {
    // rgb: the albedo; a: over a half the snow, under it the gloss (`GROUND_GLOSS_RANGE`).
    @location(0) albedo: vec4<f32>,
    // xy: the shading normal's x and z, without the curvature; z: grass's share; w: 1 where no
    // natural surface's texture is laid over the paint. Where the gloss is whole too, it is water.
    @location(1) shape: vec4<f32>,
    // The shares of soil, sand, rock and gravel; moss has the rest.
    @location(2) kinds: vec4<f32>,
}

// The quad the relief is weighted by at `d` metres (`cdlod_morph`, `LodSettings::region`).
fn relief_quad(d: f32, quad: f32) -> f32 {
    let base = 68.0 * quad;
    let lod = max(ceil(log2(max(d, 1.0) / base)), 0.0);
    let outer = base * exp2(lod);
    let start = select(0.85, 0.7, lod == 0.0) * outer;
    let end = select(0.99, 0.98, lod == 0.0) * outer;
    return quad * exp2(lod) * (1.0 + clamp((d - start) / (end - start), 0.0, 1.0));
}

// Where a texel's four samples lie in it: a rotated grid, which smooths upright and level edges
// best.
const FINE_SAMPLES = array<vec2<f32>, 4>(
    vec2<f32>(0.375, 0.125), vec2<f32>(0.875, 0.375), vec2<f32>(0.125, 0.625), vec2<f32>(0.625, 0.875),
);

// One texel of a page. One call of `ground_at` for both kinds of page: drivers write a function out
// at each of its calls, and this one is nearly the whole shader.
@fragment
fn fragment(in: PageVertex) -> Texel {
    let job = jobs.list[in.job];
    let texel = job.origin + (vec2<i32>(floor(in.position.xy)) & vec2<i32>(PAGE - 1));
    let single = (job.page >> 16u) == 1u;
    let samples = select(4u, 1u, single);
    var sum = Texel(vec4<f32>(0.0), vec4<f32>(0.0), vec4<f32>(0.0));
    for (var i = 0u; i < samples; i++) {
        let one = ground_at(job.level, texel, select(FINE_SAMPLES[i], vec2<f32>(0.5), single));
        sum.albedo += one.albedo;
        sum.shape += one.shape;
        sum.kinds += one.kinds;
    }
    let share = select(0.25, 1.0, single);
    return Texel(sum.albedo * share, sum.shape * share, sum.kinds * share);
}

// The ground's look before the light, `within` (0 to 1) a `texel` of level `k`, at the texel's own
// size.
fn ground_at(k: i32, texel: vec2<i32>, within: vec2<f32>) -> Texel {
    let params = terrain_params();
    let quad = params.lattice.x;
    var whole: vec2<i32>;
    var offset: vec2<f32>;
    if k > 0 {
        let cells = within * exp2(f32(k));
        whole = texel * (1i << u32(k)) + vec2<i32>(floor(cells));
        offset = fract(cells);
    } else {
        let s = u32(-k);
        whole = texel >> vec2<u32>(s);
        offset = (vec2<f32>(texel & vec2<i32>((1i << s) - 1)) + within) / f32(1i << s);
    }
    let cell = vec2<u32>(max(whole, vec2<i32>(0)));
    let centre = i32(round(-params.lattice.y / quad));
    let xz = (vec2<f32>(whole - centre) + offset) * quad;
    let footprint = quad * exp2(f32(k) - jobs.lens.x);
    let step = 0.7071 * footprint;

    // From whole cells, not `xz` less the origin: that would carry the steps of `xz`'s f32.
    let render_xz = (vec2<f32>(whole - vec2<i32>(origin_cells(params))) + offset) * quad;
    // A tile outlives the place it is drawn from, so what fades with the distance goes by the one
    // that flat ground is read at this footprint from, by the camera's height (`ground.wesl`'s
    // `pixel_ground`).
    let h = jobs.lens.z;
    let reach = footprint / jobs.lens.y;
    let slant = 2.0 * reach / jobs.lens.w;
    let away = reach * sqrt(2.0 / (1.0 + sqrt(1.0 + slant * slant)));
    var eye = params;
    eye.camera.x = render_xz.x + sqrt(max(away * away - h * h, 0.0));
    eye.camera.z = render_xz.y;
    let curve = (render_xz - params.camera.xz) / params.lattice.z;
    let heights = ground_heights(params, xz);
    let height = heights.height;
    let normal = heights.normal;
    let river = river_near(params, render_xz, heights.falls);
    let gradient = normal.xz / max(normal.y, 1e-3) - curve;
    let slope = length(gradient);
    let lod_quad = relief_quad(away, quad);
    let ecology = vertex_ecology(inner_ecology, apron_ecology, params, cell, -offset);
    var relief_gradient = detail_relief_gradient(
        cell, offset, ecology.x, ecology.y, lod_quad, quad, footprint,
    ) / quad;
    // The rock layers in a canyon's zone (`strata_offset`): their gradient joins the relief's, so
    // each cliff and ledge is lit by its own slope, band-limited by the texel's footprint (the
    // light shows the cliffs farther out than the vertices draw them); the paint reads the slope
    // with the cliffs in it and the layer's rock colour at the rock's own depth.
    let zone = strata_zone(xz);
    var layer_rock = vec4<f32>(0.0);
    var paint_slope = slope;
    if zone.weight > 0.0 {
        let w = strata_weight(zone.weight, slope, ecology.y);
        let depth = strata_datum(zone, xz) - height;
        var rock_depth = depth;
        if w > 0.0 {
            let wander = strata_wander(zone, cell, offset, slope, depth);
            let f = strata_terrace(zone, depth + wander, max(footprint, quad), slope);
            let wander_gradient = strata_wander_gradient(zone, cell, offset, slope, depth, quad);
            // The ground's gradient is -gradient; the offset's is w((F' - 1)∇h - F'∇W).
            let strata_gradient = w * ((1.0 - f.y) * gradient - f.y * wander_gradient);
            relief_gradient = relief_gradient + strata_gradient;
            paint_slope = length(gradient - strata_gradient);
            rock_depth = depth + w * (f.x - depth);
        }
        layer_rock = strata_rock(zone, rock_depth) * zone.weight;
    }
    let painted = paint(
        eye, xz, heights, paint_slope, footprint, cell, offset,
        detail_coarse_weight(lod_quad, quad), away, layer_rock, river,
    );
    // A river's bank is lit by its own slope.
    relief_gradient = relief_gradient + painted.bank_climb;
    // The gradient exaggerated; ground.wesl adds the curvature's tilt. The dunes' tilt joins it, so
    // the PBR sun and the ramp light each dune face by its own slope (which face is lit depends on
    // where the sun stands against the wind). It is bounded so a slip face turned from the sun
    // stays in soft shade. The relief tilts it by its own gradient, unexaggerated (the tilt is
    // minus the rise over run).
    // A city's surveyed hills are as steep as they are: exaggerated, every street that climbs away
    // from the sun would lie in deep shade.
    let bold = mix(look.relief.x, 1.0, heights.falls.hills);
    let base_shading = gradient * bold - relief_gradient;
    let shading = base_shading + bound_dune_tilt(base_shading, painted.dune_gradient);
    // Still water lies flat, whatever the ground it is painted on does.
    let level = shading * (1.0 - painted.water);
    let shading_normal = normalize(vec3<f32>(level.x, 1.0, level.y));

    // Mineral crust and water (`bare`) have no loose ground's texture over them.
    let geothermal = geothermal_ground(xz, footprint, painted.albedo);
    let bare = max(0.9 * geothermal.a, painted.water);
    var albedo = geothermal.rgb;
    var roughness = GROUND_ROUGHNESS;
    let deposits = deposits_at(params, xz, painted.snow);
    let tint = deposits.tint;
    if tint.a > 0.0 {
        let code = volcanic_at(params, xz);
        var deposit_colour = tint.rgb;
        if (code & 128u) != 0u {
            // Break up ash and scoria at outcrop and gravel scales.
            let mottling = dot(vec4<f32>(1.0, 0.62, 0.45, 0.0), stand_noises(
                xz, vec4<f32>(118.0, 26.0, 4.5, 0.0), footprint, vec4<u32>(1021u, 1024u, 1025u, 0u),
            ));
            deposit_colour *= clamp(1.0 + 0.38 * mottling, 0.68, 1.35);
        }
        albedo = albedo * (1.0 - tint.a) + deposit_colour;
        roughness = mix(roughness, 0.94, tint.a);
    }
    let glacier = glacier_at(xz, deposits.ice, height, slope, footprint);
    let bare_ice = glacier.a * (1.0 - painted.snow);
    albedo = mix(albedo, glacier.rgb, bare_ice);
    roughness = mix(roughness, GLACIER_ROUGHNESS, bare_ice);
    let wet_bank = wet_bank_at(river)
        * (1.0 - smoothstep(WET_BANK_SLOPE.x, WET_BANK_SLOPE.y, slope)) * (1.0 - painted.snow);
    albedo *= 1.0 - WET_BANK_DARKEN * wet_bank;
    let stream = stream_line_at(river, vec2<f32>(step, 0.0), vec2<f32>(0.0, step), footprint);
    albedo *= 1.0 - STREAM_LINE_DARKEN * stream * (1.0 - painted.snow);
    roughness = mix(roughness, WET_BANK_ROUGHNESS, wet_bank);
    // Both glossiest and bare: ground.wesl's `still_water`.
    roughness = mix(roughness, GROUND_ROUGHNESS - GROUND_GLOSS_RANGE, painted.water);

    // The spray and the far wall throw light back on a great waterfall's cliffs: Angel's wall, which
    // the sun never reaches, stood black behind its fall. Seeps stain the sheer faces in dark
    // streaks, which run down them as the noise varies along a wall alone.
    let shaded = 1.0 - smoothstep(-0.3, 0.1, dot(shading_normal, look.sun.xyz));
    let thrown = shaded * smoothstep(0.6, 1.5, slope) * (1.0 - painted.snow);
    if thrown > 0.0 && heights.falls.found {
        var streak_sum = 0.0;
        for (var si = 0u; si < 2u; si += 1u) {
            let q = xz / select(9.0, 37.0, si == 1u);
            streak_sum += select(0.5, 1.0, si == 1u)
                * gradient_noise2(vec2<i32>(floor(q)), fract(q), 71u + si);
        }
        let streak = smoothstep(-0.3, 0.3, streak_sum);
        let dry = mix(0.6, streak, smoothstep(1.4, 3.5, slope));
        let lit = FALLS_THROWN_LIGHT * mix(SEEP_STAIN, vec3<f32>(1.0), dry);
        albedo *= mix(vec3<f32>(1.0), lit, thrown);
    }

    // Ground that is wet or icy has no snow on it, so the two share a channel, a half each.
    let gloss = (GROUND_ROUGHNESS - roughness) / GROUND_GLOSS_RANGE;
    var out: Texel;
    out.albedo = vec4<f32>(albedo, (128.0 + 127.0 * clamp(painted.snow - gloss, -1.0, 1.0)) / 255.0);
    out.shape = vec4<f32>(shading_normal.xz * 0.5 + 0.5, painted.natural_b.y, bare);
    out.kinds = vec4<f32>(painted.natural_a, painted.natural_b.x);
    return out;
}
