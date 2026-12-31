//! The [`Site`](super::Site) that each world crate calls its own.

/// Defines the calling module's `Site`: the kit's in a wrapper, so that the crate can give it
/// methods of its own (`impl Site<'_>`). The kit's methods are reached through it. Each is
/// forwarded by name as well as by `Deref`, since only a direct call may read the site in its own
/// arguments (`s.block(c, rect, s.foot(1.), 2.)`). A shape that the kit gains is added here, once.
#[macro_export]
macro_rules! own_site {
    () => {
        /// The kit's [`Site`]($crate::world::Site), to which this crate adds methods.
        pub struct Site<'a>(pub $crate::world::Site<'a>);

        impl<'a> std::ops::Deref for Site<'a> {
            type Target = $crate::world::Site<'a>;
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::ops::DerefMut for Site<'_> {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }

        impl<'a> Site<'a> {
            pub fn new(lod: $crate::world::Lod, phase: Option<&'a str>, founded: bool) -> Self {
                Self($crate::world::Site::new(lod, phase, founded))
            }

            pub fn with_finish(
                &mut self,
                finish: $crate::world::Finish,
                f: impl FnOnce(&mut Self),
            ) {
                let previous = self.0.m.set_finish(finish);
                f(self);
                self.0.m.set_finish(previous);
            }
            pub fn placed(
                &mut self,
                at: $crate::prelude::Vec2,
                yaw: f32,
                f: impl FnOnce(&mut Self),
            ) {
                let before = std::mem::take(&mut self.0.m);
                f(self);
                let laid = std::mem::replace(&mut self.0.m, before);
                self.0.m.extend_placed(laid, at, yaw);
            }
            pub fn full(&self) -> bool {
                self.0.full()
            }
            pub fn near(&self) -> bool {
                self.0.near()
            }
            pub fn steps(&self, a0: usize, a1: usize, a2: usize) -> usize {
                self.0.steps(a0, a1, a2)
            }
            pub fn block(&mut self, a0: $crate::world::Colour, a1: [f32; 4], a2: f32, a3: f32) {
                self.0.block(a0, a1, a2, a3)
            }
            pub fn foot(&self, a0: f32) -> f32 {
                self.0.foot(a0)
            }
            pub fn taper(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 4],
                a2: f32,
                a3: f32,
                a4: [f32; 2],
            ) {
                self.0.taper(a0, a1, a2, a3, a4)
            }
            pub fn turn(&mut self, a0: $crate::world::Colour, a1: [f32; 2], a2: &[(f32, f32)]) {
                self.0.turn(a0, a1, a2)
            }
            pub fn polygon(
                &mut self,
                a0: $crate::world::Colour,
                a1: &[$crate::prelude::Vec2],
                a2: f32,
                a3: f32,
            ) {
                self.0.polygon(a0, a1, a2, a3)
            }
            pub fn rod(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec3,
                a2: $crate::prelude::Vec3,
                a3: f32,
            ) {
                self.0.rod(a0, a1, a2, a3)
            }
            pub fn beam(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec3,
                a2: $crate::prelude::Vec3,
                a3: f32,
            ) {
                self.0.beam(a0, a1, a2, a3)
            }
            pub fn loft(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec3,
                a2: $crate::prelude::Vec3,
                a3: $crate::prelude::Vec2,
            ) {
                self.0.loft(a0, a1, a2, a3)
            }
            pub fn ring(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: [f32; 2],
                a3: f32,
                a4: f32,
            ) {
                self.0.ring(a0, a1, a2, a3, a4)
            }
            pub fn shell(
                &mut self,
                a0: $crate::world::Colour,
                a1: usize,
                a2: usize,
                a3: impl Fn(f32, f32) -> $crate::prelude::Vec3,
            ) {
                self.0.shell(a0, a1, a2, a3)
            }
            pub fn roundel(&mut self, a0: $crate::world::Colour, a1: [f32; 2], a2: &[(f32, f32)]) {
                self.0.roundel(a0, a1, a2)
            }
            pub fn steep(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: [f32; 3],
                a3: usize,
            ) {
                self.0.steep(a0, a1, a2, a3)
            }
            pub fn voussoirs(
                &mut self,
                a0: $crate::world::Colour,
                a1: f32,
                a2: usize,
                a3: impl Fn(f32) -> ($crate::prelude::Vec3, f32),
            ) {
                self.0.voussoirs(a0, a1, a2, a3)
            }
            pub fn dome_on(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 2],
                a2: f32,
                a3: f32,
                a4: f32,
            ) {
                self.0.dome_on(a0, a1, a2, a3, a4)
            }
            pub fn stairs(&mut self, a0: [f32; 4], a1: f32, a2: f32) {
                self.0.stairs(a0, a1, a2)
            }
            pub fn colonnade(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 3],
                a2: f32,
                a3: f32,
                a4: usize,
                a5: f32,
            ) {
                self.0.colonnade(a0, a1, a2, a3, a4, a5)
            }
            pub fn pavilion(&mut self, a0: [f32; 4], a1: f32, a2: f32, a3: $crate::world::Colour) {
                self.0.pavilion(a0, a1, a2, a3)
            }
            pub fn figure(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: f32,
                a3: f32,
            ) {
                self.0.figure(a0, a1, a2, a3)
            }
            pub fn gable(&mut self, a0: $crate::world::Colour, a1: [f32; 4], a2: f32, a3: f32) {
                self.0.gable(a0, a1, a2, a3)
            }
            pub fn heap(
                &mut self,
                a0: $crate::prelude::Vec2,
                a1: f32,
                a2: impl Fn($crate::prelude::Vec2) -> f32,
            ) {
                self.0.heap(a0, a1, a2)
            }
            pub fn relief(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec3,
                a2: $crate::prelude::Vec2,
                a3: &[$crate::prelude::Vec2],
                a4: f32,
            ) {
                self.0.relief(a0, a1, a2, a3, a4)
            }
            pub fn post(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: &[(f32, f32)],
                a3: usize,
            ) {
                self.0.post(a0, a1, a2, a3)
            }
            pub fn room(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 4],
                a2: f32,
                a3: [f32; 2],
                a4: [[f32; 2]; 4],
            ) {
                self.0.room(a0, a1, a2, a3, a4)
            }
            pub fn tree(&mut self, a0: $crate::prelude::Vec2, a1: f32, a2: f32) {
                self.0.tree(a0, a1, a2)
            }
            pub fn door_frame(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: bool,
                a3: f32,
                a4: [f32; 2],
            ) {
                self.0.door_frame(a0, a1, a2, a3, a4)
            }
            pub fn teeth(&mut self, a0: $crate::world::Colour, a1: [f32; 4], a2: f32, a3: f32) {
                self.0.teeth(a0, a1, a2, a3)
            }
            pub fn climb(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec3,
                a2: $crate::prelude::Vec3,
                a3: f32,
                a4: f32,
            ) {
                self.0.climb(a0, a1, a2, a3, a4)
            }
            pub fn cupola(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: f32,
                a3: f32,
                a4: f32,
            ) {
                self.0.cupola(a0, a1, a2, a3, a4)
            }
            pub fn bay(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: f32,
                a3: [f32; 3],
                a4: [f32; 2],
                a5: bool,
            ) {
                self.0.bay(a0, a1, a2, a3, a4, a5)
            }
            pub fn pierced(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec3,
                a2: $crate::prelude::Vec2,
                a3: &[$crate::prelude::Vec2],
                a4: f32,
            ) {
                self.0.pierced(a0, a1, a2, a3, a4)
            }
            pub fn rock_skin(
                &mut self,
                a0: impl Fn($crate::prelude::Vec3) -> f32,
                a1: [$crate::prelude::Vec3; 2],
                a2: f32,
                a3: [$crate::world::Colour; 3],
                a4: Option<(f32, $crate::world::Colour)>,
            ) {
                self.0.rock_skin(a0, a1, a2, a3, a4)
            }
            pub fn solid_rock(
                &mut self,
                a0: $crate::prelude::Vec2,
                a1: f32,
                a2: f32,
                a3: impl Fn($crate::prelude::Vec3) -> f32,
            ) {
                self.0.solid_rock(a0, a1, a2, a3)
            }
            pub fn waterfall(&mut self, a0: $crate::world::falls::Fall) {
                self.0.waterfall(a0)
            }
            pub fn order_column(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::world::greek::order::Order,
                a2: $crate::prelude::Vec2,
                a3: f32,
                a4: [f32; 2],
                a5: f32,
            ) {
                self.0.order_column(a0, a1, a2, a3, a4, a5)
            }
            pub fn broken(&mut self, a0: $crate::world::Colour, a1: [f32; 4], a2: f32, a3: f32) {
                self.0.broken(a0, a1, a2, a3)
            }
            pub fn iwan(&mut self, a0: $crate::world::Colour, a1: $crate::world::masonry::Iwan) {
                self.0.iwan(a0, a1)
            }
            pub fn panel(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: $crate::prelude::Vec2,
                a3: [f32; 2],
                a4: f32,
            ) {
                self.0.panel(a0, a1, a2, a3, a4)
            }
            pub fn blind(
                &mut self,
                a0: $crate::world::Colour,
                a1: [$crate::prelude::Vec2; 2],
                a2: $crate::prelude::Vec2,
                a3: usize,
                a4: [f32; 3],
            ) {
                self.0.blind(a0, a1, a2, a3, a4)
            }
            pub fn onion(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: f32,
                a3: [f32; 2],
                a4: f32,
            ) {
                self.0.onion(a0, a1, a2, a3, a4)
            }
            pub fn spire(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::world::Colour,
                a2: $crate::prelude::Vec2,
                a3: [f32; 3],
            ) {
                self.0.spire(a0, a1, a2, a3)
            }
            pub fn cupolas(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 4],
                a2: f32,
                a3: f32,
                a4: impl Fn($crate::prelude::Vec2) -> bool,
            ) {
                self.0.cupolas(a0, a1, a2, a3, a4)
            }
            pub fn cypress(&mut self, a0: $crate::prelude::Vec2, a1: f32, a2: f32) {
                self.0.cypress(a0, a1, a2)
            }
            pub fn strewn(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 4],
                a2: f32,
                a3: usize,
                a4: f32,
            ) {
                self.0.strewn(a0, a1, a2, a3, a4)
            }
            pub fn lights(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec3,
                a2: $crate::prelude::Vec2,
                a3: [f32; 2],
                a4: [f32; 2],
            ) {
                self.0.lights(a0, a1, a2, a3, a4)
            }
            pub fn boulder(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: f32,
                a3: f32,
            ) {
                self.0.boulder(a0, a1, a2, a3)
            }
            pub fn gabled(&mut self, a0: $crate::world::Colour, a1: [f32; 4], a2: [f32; 2]) {
                self.0.gabled(a0, a1, a2)
            }
            pub fn ridged(&mut self, a0: $crate::world::Colour, a1: [f32; 4], a2: f32, a3: f32) {
                self.0.ridged(a0, a1, a2, a3)
            }
            pub fn rooms_broken(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 4],
                a2: f32,
                a3: f32,
            ) {
                self.0.rooms_broken(a0, a1, a2, a3)
            }
            pub fn standing(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: $crate::prelude::Vec2,
                a3: f32,
                a4: f32,
            ) {
                self.0.standing(a0, a1, a2, a3, a4)
            }
            pub fn gateway(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: [f32; 2],
                a3: [f32; 2],
                a4: &[[f32; 3]],
            ) {
                self.0.gateway(a0, a1, a2, a3, a4)
            }
            pub fn smooth_column(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: f32,
                a3: [f32; 2],
            ) {
                self.0.smooth_column(a0, a1, a2, a3)
            }
            pub fn stump(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: f32,
                a3: [f32; 2],
                a4: f32,
            ) {
                self.0.stump(a0, a1, a2, a3, a4)
            }
            pub fn row(
                &mut self,
                a0: $crate::world::Colour,
                a1: [$crate::prelude::Vec2; 2],
                a2: usize,
                a3: f32,
                a4: [f32; 2],
                a5: f32,
            ) {
                self.0.row(a0, a1, a2, a3, a4, a5)
            }
            pub fn bow(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: [f32; 2],
                a3: [f32; 2],
                a4: usize,
                a5: [f32; 2],
            ) {
                self.0.bow(a0, a1, a2, a3, a4, a5)
            }
            pub fn crag(
                &mut self,
                a0: &[$crate::world::Colour],
                a1: &[(Vec<$crate::prelude::Vec2>, f32)],
                a2: f32,
                a3: f32,
            ) {
                self.0.crag(a0, a1, a2, a3)
            }
            pub fn rooms_left(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 4],
                a2: [usize; 2],
                a3: f32,
                a4: [f32; 2],
            ) {
                self.0.rooms_left(a0, a1, a2, a3, a4)
            }
            pub fn yard_house(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 4],
                a2: f32,
                a3: [f32; 2],
            ) {
                self.0.yard_house(a0, a1, a2, a3)
            }
            pub fn mound(&mut self, a0: $crate::world::Colour, a1: &[(f32, f32)], a2: f32) {
                self.0.mound(a0, a1, a2)
            }
            pub fn houses(
                &mut self,
                a0: [f32; 4],
                a1: f32,
                a2: f32,
                a3: f32,
                a4: impl Fn($crate::prelude::Vec2) -> bool,
            ) {
                self.0.houses(a0, a1, a2, a3, a4)
            }
            pub fn slab_round(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 4],
                a2: &[[f32; 4]],
                a3: f32,
                a4: f32,
            ) {
                self.0.slab_round(a0, a1, a2, a3, a4)
            }
            pub fn land(
                &mut self,
                a0: $crate::prelude::Vec2,
                a1: [usize; 2],
                a2: impl Fn($crate::prelude::Vec2) -> f32,
                a3: impl Fn($crate::prelude::Vec2, f32) -> Option<$crate::world::Colour>,
            ) {
                self.0.land(a0, a1, a2, a3)
            }
            pub fn seated(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: $crate::prelude::Vec2,
                a3: f32,
                a4: f32,
            ) {
                self.0.seated(a0, a1, a2, a3, a4)
            }
            pub fn crest(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec3,
                a2: $crate::prelude::Vec2,
                a3: &[$crate::prelude::Vec2],
                a4: f32,
            ) {
                self.0.crest(a0, a1, a2, a3, a4)
            }
            pub fn roadway(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 2],
                a2: usize,
                a3: impl Fn(f32) -> $crate::prelude::Vec3,
            ) {
                self.0.roadway(a0, a1, a2, a3)
            }
            pub fn arch_bay(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 4],
                a2: f32,
                a3: f32,
                a4: f32,
            ) {
                self.0.arch_bay(a0, a1, a2, a3, a4)
            }
            pub fn range(
                &mut self,
                a0: [$crate::world::Colour; 2],
                a1: [f32; 4],
                a2: f32,
                a3: f32,
            ) {
                self.0.range(a0, a1, a2, a3)
            }
            pub fn fallen(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: $crate::prelude::Vec2,
                a3: f32,
                a4: f32,
                a5: usize,
            ) {
                self.0.fallen(a0, a1, a2, a3, a4, a5)
            }
            pub fn finial(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: f32,
                a3: f32,
            ) {
                self.0.finial(a0, a1, a2, a3)
            }
            pub fn patch(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec3,
                a2: $crate::prelude::Vec2,
                a3: [f32; 2],
                a4: [f32; 2],
            ) {
                self.0.patch(a0, a1, a2, a3, a4)
            }
            pub fn forest(
                &mut self,
                a0: [f32; 4],
                a1: usize,
                a2: [f32; 2],
                a3: impl Fn($crate::prelude::Vec2) -> Option<f32>,
            ) {
                self.0.forest(a0, a1, a2, a3)
            }
            pub fn arc(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: [f32; 2],
                a3: [f32; 2],
                a4: usize,
                a5: [f32; 2],
            ) {
                self.0.arc(a0, a1, a2, a3, a4, a5)
            }
            pub fn round_wall(
                &mut self,
                a0: $crate::world::Colour,
                a1: $crate::prelude::Vec2,
                a2: [f32; 2],
                a3: [f32; 2],
                a4: f32,
                a5: f32,
            ) {
                self.0.round_wall(a0, a1, a2, a3, a4, a5)
            }
            pub fn cone(&mut self, a0: $crate::prelude::Vec2, a1: f32, a2: [f32; 2]) {
                self.0.cone(a0, a1, a2)
            }
            pub fn half_round(
                &mut self,
                a0: $crate::world::Colour,
                a1: [f32; 4],
                a2: [f32; 2],
                a3: f32,
                a4: bool,
            ) {
                self.0.half_round(a0, a1, a2, a3, a4)
            }
        }
    };
}
