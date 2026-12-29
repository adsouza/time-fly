//! Vegetation (M4 design §5.2–§5.4): what grows where and when, as pure rules.
//!
//! - [`kinds`]: the plant kinds, their size classes and the era facts ([`kinds::kind_allowed`]).
//! - [`mix`]: per (era, biome, continent, age) and size class, the kinds, shares, heights and
//!   density ([`mix::plant_mix`]), and the ground rules at a point ([`mix::ground_factor`]).
//! - [`lattice`]: the jittered cube-face lattice plants stand on, anchored to the era frame so
//!   overlapping regions grow the same plants (ruling R2).
//! - [`params`]: the constants.
//! - [`continent`]: the continent a point's crust belongs to (Task 3, for the ecology field).
//! - [`buttress`]: the plank roots round the rainforest's giants, for their meshes and colliders.
//! - [`flowers`]: daisies, tulips, roses and bougainvillea by place and date, wild and on houses.
//! - [`mangroves`]: where mangrove forests stand today (the ecology field's mangrove level).
//! - [`forests`]: where forests stood at 1991 and Present and the kind of their trees (the forest
//!   field).
//! - [`iceland`]: Iceland's birch woods by date, which stand in for the forest maps there.
//! - [`tree_heights`]: how tall the trees stand (in the forest field's flags byte).
//!
//! - [`place`]: the plants of a tile, as a pure function of the region grid (Task 9).
//!
//! Task 8 builds their meshes; the shell streams tiles around the fly (`timefly::plants`).

pub mod bed_life;
pub mod blooms;
pub mod buttress;
pub mod cherries;
pub mod continent;
pub mod cultivated;
pub mod flowers;
pub mod forests;
pub mod fruit_trees;
pub mod iceland;
pub mod kinds;
pub mod mangroves;
pub use crate::spatial as lattice;
pub mod mix;
pub mod params;
pub mod place;
pub mod tree_heights;
