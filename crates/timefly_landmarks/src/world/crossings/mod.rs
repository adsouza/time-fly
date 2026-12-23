//! Local +x follows the crossing, +z runs across the deck. Heights are
//! relative to the water or valley floor. All dimensions are in metres.
use super::*;
mod delhi;
mod heritage;
mod istanbul;
mod masonry;
mod metal;
mod modern;
mod old_london;
mod suspension;
mod timber;

const OAK: Colour = [125, 81, 51];
const IRON: Colour = [73, 89, 95];
const GOLD: Colour = [230, 173, 53];
const SIDES: [f32; 2] = [-1., 1.];

pub(super) fn build(s: &mut Site, id: &str, ends: Option<[f32; 2]>) -> Option<()> {
    let name = id.strip_prefix("crossing-")?;
    match name {
        "stari-most" => masonry::mostar(s),
        "golden" => timber::golden(s),
        "kintai" => timber::kintai(s),
        "landwasser" => masonry::landwasser(s),
        "dom-luis" => metal::porto(s),
        "khaju" => masonry::khaju(s),
        "puente-nuevo" => masonry::ronda(s),
        "chengyang" => timber::chengyang(s),
        "victoria-falls" => metal::falls(s),
        "gateshead" => metal::gateshead(s),
        "jk" => metal::brasilia(s, ends),
        "vizcaya" => metal::vizcaya(s),
        "octavio-frias" => metal::sao_paulo(s),
        "rialto" => masonry::rialto(s),
        "charles" => masonry::prague(s),
        "qeswachaka" => timber::grass(s),
        "akashi" => suspension::akashi(s),
        "bixby" => modern::bixby(s),
        "chain" => suspension::budapest(s),
        "henderson" => modern::henderson(s),
        "sheikh-zayed" => modern::zayed(s),
        "oresund" => modern::oresund(s),
        "howrah" => modern::howrah(s),
        "erasmus" => modern::erasmus(s, ends),
        "nongriat" => heritage::nongriat(s),
        "dragon" => heritage::dragon(s),
        "clifton" => suspension::clifton(s),
        "huajiang" => suspension::huajiang(s),
        "sea-cliff" => modern::sea_cliff(s, ends),
        "maputo" => suspension::maputo(s, ends),
        "old-london" => old_london::build(s),
        "avignon" => heritage::avignon(s),
        _ => return build_more(s, name),
    }
    Some(())
}

fn build_more(s: &mut Site, name: &str) -> Option<()> {
    istanbul::build(s, name).or_else(|| delhi::build(s, name))
}

impl Site<'_> {
    // Two transverse sections, each defined by its top centre and soffit
    // elevation. Only the strip above the opening contributes a collider.
    fn girder(&mut self, c: Colour, w: f32, a: Vec3, b: Vec3, bottom: [f32; 2]) {
        let section = |p: Vec3, y: f32| {
            let z = Vec3::Z * (w * 0.5);
            let q = Vec3::new(p.x, y, p.z);
            [p - z, p + z, q + z, q - z]
        };
        let [lo, hi] = bottom;
        let left = section(a, lo);
        let right = section(b, hi);
        let part = self.m.part(c);
        face(part, &left, Vec3::NEG_X);
        face(part, &right, Vec3::X);
        for (i, out) in [Vec3::Y, Vec3::Z, Vec3::NEG_Y, Vec3::NEG_Z]
            .into_iter()
            .enumerate()
        {
            let j = (i + 1) % 4;
            face(part, &[left[i], left[j], right[j], right[i]], out);
        }
        let min = a.min(b).with_y(lo.min(hi));
        let max = a.max(b);
        // At long spans rounding the centre can otherwise exclude a shared
        // edge from both boxes. Enclose both endpoints after rounding.
        let centre = (min + max) * 0.5;
        let half = (centre - min).max(max - centre);
        self.m.collide(centre, 2. * half + Vec3::Z * w);
    }

    pub(super) fn roadway(
        &mut self,
        c: Colour,
        [w, d]: [f32; 2],
        n: usize,
        at: impl Fn(f32) -> Vec3,
    ) {
        for i in 0..n {
            let [a, b] = [i, i + 1].map(|j| at(j as f32 / n as f32));
            self.girder(c, w, a, b, [a.y - d, b.y - d]);
            if self.near() {
                for side in SIDES {
                    let off = Vec3::new(0., 0.9, side * (w * 0.5 - 0.12));
                    self.rod(c, a + off, b + off, 0.12);
                    self.rod(c, a + off - Vec3::Y, a + off, 0.09);
                }
            }
        }
    }

    // Extrados and intrados are sampled together. A separate ring follows
    // the underside at both faces, including on curved plans.
    fn voussoirs(&mut self, c: Colour, w: f32, n: usize, at: impl Fn(f32) -> (Vec3, f32)) {
        for i in 0..n {
            let [(a, h), (b, k)] = [i, i + 1].map(|j| at(j as f32 / n as f32));
            self.girder(c, w, a, b, [h, k]);
            if self.near() {
                for side in SIDES {
                    let off = Vec3::Z * (side * w * 0.5);
                    self.rod(PALE, a.with_y(h) + off, b.with_y(k) + off, 0.21);
                }
            }
        }
    }

    pub(super) fn arch_bay(
        &mut self,
        c: Colour,
        [x, z, l, w]: [f32; 4],
        spring: f32,
        rise: f32,
        top: f32,
    ) {
        self.voussoirs(c, w, self.steps(16, 10, 6), |t| {
            let angle = t * PI;
            (
                Vec3::new(x - l * 0.5 * angle.cos(), top, z),
                spring + rise * angle.sin(),
            )
        });
    }

    // Triangulated web between two chords. Keep the fine diagonal
    // bracing visual only, as with the cables on suspension bridges.
    fn lattice(&mut self, c: Colour, r: f32, n: usize, at: impl Fn(f32) -> [Vec3; 2]) {
        for i in 0..n {
            let [[a, b], [p, q]] = [i, i + 1].map(|j| at(j as f32 / n as f32));
            self.beam(c, a, p, r);
            self.beam(c, b, q, r);
            if self.near() {
                self.rod(c, a, b, r * 0.6);
                if i % 2 == 0 {
                    self.rod(c, a, q, r * 0.65)
                } else {
                    self.rod(c, b, p, r * 0.65)
                }
            }
        }
    }
}
