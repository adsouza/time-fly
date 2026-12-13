use super::*;
impl Site<'_> {
    pub(super) fn hollywood(&mut self) {
        // Stroke pairs on a three by five grid.
        for (i, glyph) in [
            "062835",
            "02288660",
            "0668",
            "0668",
            "042447",
            "06644882",
            "02288660",
            "02288660",
            "0601155767",
        ]
        .iter()
        .enumerate()
        {
            let x = (i as f32 - 4.) * 14.;
            let p = |c: u8| {
                let n = (c - b'0') as f32;
                Vec3::new(x + (n % 3. - 1.) * 4.9, 14. - (n / 3.).floor() * 6., 0.)
            };
            for pair in glyph.as_bytes().as_chunks::<2>().0 {
                self.beam(WHITE, p(pair[0]), p(pair[1]), 1.44);
            }
            self.block(TILE, [x, -1.5, 0.6, 0.5], 0., 12.);
        }
    }
    pub(super) fn forum(&mut self) {
        for i in 0..60 {
            let q = radial(i, 60) * 62.;
            self.block(WHITE, [q.x, q.y, 1.6, 1.6], 0., 23.);
        }
    }
}
