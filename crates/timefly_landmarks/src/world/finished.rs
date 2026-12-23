//! The plain shapes of a [`Site`](super::Site) in the finish that a model's own `finish_of` gives
//! their colour. A macro, so that each model names its rule once and the shapes it uses.

macro_rules! finished {
    ($finish_of:ident: $($shape:ident)+) => {
        $(finished!(@$shape $finish_of);)+
    };
    (@block_t $finish_of:ident) => {
        fn block_t(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32) {
            s.with_finish($finish_of(c), |s| s.block(c, rect, lo, hi));
        }
    };
    (@taper_t $finish_of:ident) => {
        fn taper_t(s: &mut Site, c: Colour, rect: [f32; 4], lo: f32, hi: f32, cap: [f32; 2]) {
            s.with_finish($finish_of(c), |s| s.taper(c, rect, lo, hi, cap));
        }
    };
    (@round_t $finish_of:ident) => {
        fn round_t(s: &mut Site, c: Colour, centre: [f32; 2], profile: &[(f32, f32)], sides: usize) {
            s.with_finish($finish_of(c), |s| {
                castles::round(&mut s.m, c, centre.into(), profile, sides);
            });
        }
    };
    (@turn_t $finish_of:ident) => {
        fn turn_t(s: &mut Site, c: Colour, centre: [f32; 2], profile: &[(f32, f32)]) {
            s.with_finish($finish_of(c), |s| s.turn(c, centre, profile));
        }
    };
    (@ring_t $finish_of:ident) => {
        fn ring_t(s: &mut Site, c: Colour, centre: [f32; 2], radii: [f32; 2], lo: f32, hi: f32) {
            s.with_finish($finish_of(c), |s| s.ring(c, centre.into(), radii, lo, hi));
        }
    };
    (@beam_t $finish_of:ident) => {
        fn beam_t(s: &mut Site, c: Colour, a: Vec3, b: Vec3, r: f32) {
            s.with_finish($finish_of(c), |s| s.beam(c, a, b, r));
        }
    };
    (@polygon_t $finish_of:ident) => {
        fn polygon_t(s: &mut Site, c: Colour, outline: &[Vec2], lo: f32, hi: f32) {
            s.with_finish($finish_of(c), |s| s.polygon(c, outline, lo, hi));
        }
    };
    (@roundel_t $finish_of:ident) => {
        fn roundel_t(s: &mut Site, c: Colour, p: [f32; 2], profile: &[(f32, f32)]) {
            s.with_finish($finish_of(c), |s| s.roundel(c, p, profile));
        }
    };
    (@rod_t $finish_of:ident) => {
        fn rod_t(s: &mut Site, c: Colour, a: Vec3, b: Vec3, r: f32) {
            s.with_finish($finish_of(c), |s| s.rod(c, a, b, r));
        }
    };
}
