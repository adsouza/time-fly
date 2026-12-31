//! The doors along the platforms' edges, which slide with those of the train that stands there
//! ([`timefly_railways::subway::trains::Row`]). They are solid but for their open doorways.

use bevy::light::NotShadowCaster;
use bevy::math::DVec3;
use bevy::prelude::*;
use timefly_core::flight::obstacles::Obstacle;
use timefly_core::transport::subway::Station;
use timefly_core::transport::subway::trains::Service;
use timefly_railways::subway::trains::{Block, Pane, Row, Way, beside};
use timefly_railways::subway::{Era, Plan};

use super::part;
use super::trains::{Frame, OPEN_WIDE};

/// How near (m) the fly must be to a car's screen for it to be solid.
const SOLID_M: f64 = 30.0;

/// The doors along one track's platform.
pub(super) struct PlatformDoors {
    row: Row,
    route: Option<&'static str>,
    /// What their places are round, in the region.
    origin: DVec3,
    drawn: Option<Drawn>,
    /// How far they are open, from 0 to 1.
    open: f32,
}

struct Drawn {
    root: Entity,
    /// The leaves by each car that slide ahead, and those that slide back.
    leaves: Vec<[Entity; 2]>,
}

impl PlatformDoors {
    /// `None` where there are none in that year.
    pub fn new(
        station: &Station,
        plan: &Plan,
        way: &Way,
        service: &Service,
        era: Era,
    ) -> Option<Self> {
        let kind = station.gates(era.year)?;
        service.platform?;
        Some(Self {
            row: Row::new(kind, way, service),
            route: service.routes.first().copied(),
            origin: plan.origin,
            drawn: None,
            open: 0.0,
        })
    }

    pub fn clear(&mut self, commands: &mut Commands) {
        self.open = 0.0;
        if let Some(drawn) = self.drawn.take() {
            commands.entity(drawn.root).despawn();
        }
    }

    /// How far (m) from the train's side they reach.
    pub fn deep_m(&self) -> f32 {
        self.row.deep_m()
    }

    /// Slides them to `open`, from 0 to 1, and draws them if they are not there yet.
    pub fn slide(&mut self, frame: &mut Frame, station_root: Entity, open: f32) {
        let new = self.drawn.is_none();
        let drawn = self
            .drawn
            .get_or_insert_with(|| Drawn::spawn(&self.row, self.route, frame, station_root));
        if std::mem::replace(&mut self.open, open) == open && !new {
            return;
        }
        for pair in &drawn.leaves {
            for (leaf, way) in pair.iter().zip([1.0, -1.0]) {
                let at = Transform::from_xyz(way * open * self.row.slide_m(), 0.0, 0.0);
                frame.commands.entity(*leaf).insert(at);
            }
        }
    }

    /// What a fly at `fly` meets of them.
    pub fn walls(&self, fly: DVec3) -> Vec<Obstacle> {
        if self.drawn.is_none() {
            return Vec::new();
        }
        let solid = |place: (Vec3, f32), block: Block| Obstacle::OrientedBox {
            centre_m: self.origin + beside(place, block.centre).as_dvec3(),
            half_m: block.half,
            yaw: place.1,
        };
        let near = |place: &&(Vec3, f32)| {
            let at = self.origin + place.0.as_dvec3();
            at.distance(fly) < SOLID_M
        };
        let screen = self.row.blocks(self.open > OPEN_WIDE);
        let cars = self.row.cars.iter().filter(near);
        let ends = self.row.ends.iter().filter(near);
        cars.flat_map(|&place| screen.iter().map(move |b| solid(place, *b)))
            .chain(ends.map(|&place| solid(place, self.row.end_block())))
            .collect()
    }
}

impl Drawn {
    fn spawn(
        row: &Row,
        route: Option<&'static str>,
        frame: &mut Frame,
        station_root: Entity,
    ) -> Self {
        let screens = row.screens(route);
        let meshes = &mut *frame.meshes;
        let mut add = |pane: Pane| [pane.frame, pane.glass].map(|mesh| meshes.add(mesh));
        let (fixed, fore, aft) = (add(screens.fixed), add(screens.fore), add(screens.aft));
        let end = screens.end.map(add);
        let (commands, plain, glass) = (&mut *frame.commands, frame.plain, frame.glass);
        let root = commands
            .spawn((
                Transform::default(),
                Visibility::Inherited,
                ChildOf(station_root),
            ))
            .id();
        let mut hang = |[metal, panes]: &[Handle<Mesh>; 2], at: Transform, on: Entity| {
            commands
                .spawn((part(metal.clone(), plain), NotShadowCaster, at, ChildOf(on)))
                .with_child((part(panes.clone(), glass), NotShadowCaster))
                .id()
        };
        let stand = |(at, yaw): (Vec3, f32)| {
            Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw))
        };
        let leaves = row.cars.iter().map(|&place| {
            let screen = hang(&fixed, stand(place), root);
            [&fore, &aft].map(|leaf| hang(leaf, Transform::default(), screen))
        });
        let leaves = leaves.collect();
        for (&place, end) in row.ends.iter().zip(end.iter().cycle()) {
            hang(end, stand(place), root);
        }
        Self { root, leaves }
    }
}
