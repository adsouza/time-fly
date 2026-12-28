//! The dinosaurs, and the reptiles before them, on the move: each animal of the older stops that
//! the survey places sets out from there as a [`Party`] ([`timefly_wildlife::roam`]), alone or as
//! a hunt. [`advance`] plays the parties near the fly forward and [`super::animate`] draws their
//! animals as they then stand.

use super::*;
use crate::audio::SoundAt;
use timefly_core::vegetation::place::near_drawn_water;
use timefly_wildlife::limbs;
use timefly_wildlife::roam::{Figure, Party, Range, Stage, Start};

/// How far off (m) a party goes on moving: a little farther than its animals are drawn.
const NEAR_M: f64 = 300.0;
/// The longest a party goes on for in one frame (s): after a hitch it takes up where it was.
const LONGEST_S: f64 = 0.25;

/// A party of animals in the tile it is a child of.
#[derive(Component)]
pub(crate) struct Roaming {
    party: Party,
    /// How each stands now, and its size and [`Attention`].
    figures: Vec<Figure>,
    beasts: Vec<(f32, Option<Entity>)>,
    /// Whether the rocks round it are known yet: they come in after the trees.
    rocks: bool,
}

impl Roaming {
    pub(super) fn figure(&self, i: usize) -> Option<&Figure> {
        self.figures.get(i)
    }

    /// Has it go round the rocks once they are known.
    fn look_for_rocks(&mut self, tiles: &PlantTiles) {
        let range = self.party.range();
        let (centre, half) = (range.centre(), range.half());
        if !self.rocks && tiles.tile_at(SizeClass::Boulder, centre).is_some() {
            let solids = crate::plants::solids(tiles, centre, half);
            self.party.range_mut().stand(solids);
            self.rocks = true;
        }
    }
}

/// The tile a party sets out in.
pub(super) struct Setting<'a> {
    pub view: &'a PlantView,
    pub tiles: &'a PlantTiles,
    pub models: &'a Models,
    pub tile: Entity,
    pub centre: DVec2,
    pub half: f64,
    pub plants: &'a [timefly_core::vegetation::place::Plant],
}

impl Setting<'_> {
    fn ground(&self, p: DVec2) -> f64 {
        height(self.view, p)
    }

    /// Where a party of this tile may go.
    fn range(&self) -> Range {
        Range::new(
            self.centre,
            self.half,
            crate::plants::solids(self.tiles, self.centre, self.half),
            |p| self.ground(p),
            |p| near_drawn_water(&self.view.grid, p.x, p.y),
        )
    }

    fn limbs(&self, kind: usize) -> Vec<limbs::Limb> {
        limbs::limbs(self.models.parts[kind].iter().map(|p| p.motion))
    }
}

fn height(view: &PlantView, p: DVec2) -> f64 {
    f64::from(drawn_ground_m(&view.grid, &view.settings, p.x, p.y, 0))
}

/// Sends the animal of `placement` on its way, with those it hunts with and their prey. False
/// for one that stays where it is.
pub(super) fn set_out(
    commands: &mut Commands,
    setting: &Setting,
    placement: &survey::Placement,
    marked: bool,
) -> bool {
    let survey::Placement::Whole {
        kind,
        at,
        yaw,
        seed,
        ..
    } = *placement
    else {
        return false;
    };
    let Some(first) = setting.plants.first() else {
        return false;
    };
    if kind >= cenozoic::BASE || setting.limbs(kind).is_empty() {
        return false;
    }
    let stage = Stage {
        age: setting.view.grid.spec.snapshot,
        realm: timefly_wildlife::realm(&land(setting.view), first),
        range: setting.range(),
        plants: setting.plants,
        limbs: &|kind| setting.limbs(kind),
    };
    let start = Start {
        kind,
        at: at.xz(),
        yaw,
        seed,
        marked,
    };
    let Some(party) = Party::new(stage, start) else {
        return false;
    };
    let id = commands.spawn(ChildOf(setting.tile)).id();
    let figures = party.figures(&|p| setting.ground(p));
    let mut beasts = Vec::new();
    for (i, (beast, figure)) in party.beasts().iter().zip(&figures).enumerate() {
        let watcher = spawn_parts(
            commands,
            setting.tile,
            &setting.models.parts[beast.kind],
            beast.kind,
            figure.at,
            0.,
            beast.scale,
            seed.wrapping_add(i as u32 * 7919),
            [0.; 2],
            Some((id, i)),
        );
        beasts.push((beast.scale, watcher));
    }
    // The name the picture tool finds it by.
    let name = if party.is_hunt() {
        "Hunt".to_owned()
    } else {
        format!("{:?} roaming", Ancient::ALL[kind])
    };
    commands.entity(id).insert((
        Name::new(name),
        Transform::default(),
        Visibility::default(),
        Roaming {
            party,
            figures,
            beasts,
            rocks: false,
        },
    ));
    true
}

/// Plays the parties near the fly forward.
pub(super) fn advance(
    time: Res<Time>,
    origin: Option<Res<RenderOrigin>>,
    view: Option<Res<PlantView>>,
    tiles: Option<Res<PlantTiles>>,
    mut parties: Query<(&mut Roaming, &mut Transform)>,
    mut animals: Query<&mut Attention>,
    mut calls: MessageWriter<SoundAt>,
) {
    let (Some(view), Some(tiles)) = (view, tiles) else {
        return;
    };
    let origin = origin.as_deref().copied().unwrap_or_default();
    let dt = time.delta_secs_f64().min(LONGEST_S);
    for (mut roaming, mut place) in &mut parties {
        let centre = roaming.party.range().centre();
        if centre.distance(view.camera_local_m.xz()) <= NEAR_M {
            roaming.look_for_rocks(&tiles);
            let bellows = if dt > 0. {
                roaming.party.advance(dt)
            } else {
                Vec::new()
            };
            roaming.figures = roaming.party.figures(&|p| height(&view, p));
            for (figure, &(scale, watcher)) in roaming.figures.iter().zip(&roaming.beasts) {
                if let Some(mut animal) = watcher.and_then(|id| animals.get_mut(id).ok()) {
                    animal.follow(figure, scale);
                }
            }
            for i in bellows {
                let watcher = roaming.beasts[i].1;
                if let Some(call) = watcher.and_then(|id| animals.get(id).ok()?.call()) {
                    calls.write(call);
                }
            }
        }
        if let Some(first) = roaming.figures.first() {
            place.set_if_neq(
                Transform::from_translation(origin.to_render(first.at)).with_rotation(first.turn),
            );
        }
    }
}
