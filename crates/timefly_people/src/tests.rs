use super::shape::{Print, Torso};
use super::*;
use std::f32::consts::PI;
use timefly_core::deep_time::CalendarYear;
use timefly_geom::Builder;

const HATS: [Hat; 18] = [
    Hat::Bare,
    Hat::Hood,
    Hat::Parka,
    Hat::Pelt,
    Hat::Tricorn,
    Hat::Topper,
    Hat::Cap,
    Hat::Turban,
    Hat::Skullcap,
    Hat::Cone,
    Hat::Fez,
    Hat::Wide(12),
    Hat::Boater,
    Hat::Fedora,
    Hat::Cloche,
    Hat::Knit,
    Hat::Peak,
    Hat::CycleHelmet,
];

fn corners(mesh: &Mesh) -> Vec<Vec3> {
    let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
    at.as_float3()
        .unwrap()
        .iter()
        .map(|p| Vec3::from(*p))
        .collect()
}

fn triangles(mesh: &Mesh) -> usize {
    mesh.indices().unwrap().len() / 3
}

fn crowd() -> impl Iterator<Item = (Look, Headgear)> {
    (0..450u64).map(|seed| {
        let hat = HATS[seed as usize % HATS.len()];
        let look = Look::new(seed, Folk::everyone(CalendarYear::PRESENT));
        (look, Headgear::new(hat, [120, 90, 60]))
    })
}

/// Every mix is a sound head of a sensible size, light enough to have many in sight.
#[test]
fn every_head_is_whole_and_light() {
    for (look, worn) in crowd() {
        let mesh = head(&look, worn).mesh();
        let what = format!("{look:?} {worn:?}");
        assert!(triangles(&mesh) < 4_100, "{} {what}", triangles(&mesh));
        for p in corners(&mesh) {
            assert!(p.is_finite(), "{what}");
            assert!(p.x < 0.3 && p.x > -0.32 && p.z.abs() < 0.3, "{p} {what}");
            assert!(p.y > -0.42 && p.y < 0.46, "{p} {what}");
        }
        let far = far_head(&look, worn).mesh();
        assert!(5 * triangles(&far) < 3 * triangles(&mesh), "{what}");
        assert!(triangles(&far) < 1_600, "{} {what}", triangles(&far));
    }
}

/// Nothing but glasses, a hat and a brow comes before the eyes, whatever the hair.
#[test]
fn hair_keeps_out_of_the_eyes_and_mouth() {
    for (n, (look, _)) in crowd().enumerate() {
        // Every third hat on each: all of them on many heads.
        for hat in HATS.into_iter().skip(n % 3).step_by(3) {
            let mut l = Layers::default();
            hair::draw(&mut l, &look, hat);
            beard::draw(&mut l, &look);
            for p in corners(&l.mesh()) {
                let before = p.x > 0.1 && p.z.abs() < 0.06;
                let eyes = (face::EYES_M - 0.03..face::EYES_M + 0.02).contains(&p.y);
                let mouth = (face::MOUTH_M - 0.008..face::MOUTH_M + 0.004).contains(&p.y);
                let middle = p.z.abs() < 0.03;
                assert!(!(before && (eyes || mouth && middle)), "{p} {look:?}");
            }
        }
    }
}

/// A hat hides the hair under it.
#[test]
fn hair_stays_under_a_hat() {
    for (n, (look, _)) in crowd().enumerate() {
        // Every third hat on each: all of them on many heads.
        for hat in HATS.into_iter().skip(n % 3).step_by(3) {
            let Some(edge) = hat.edge() else {
                continue;
            };
            let mut l = Layers::default();
            hair::draw(&mut l, &look, hat);
            let top = skull::high(edge) + 0.03;
            let above = corners(&l.mesh()).into_iter().find(|p| p.y > top);
            assert_eq!(above, None, "{hat:?} {look:?}");
        }
    }
}

#[test]
fn long_hair_is_longer() {
    let base = Look {
        curl: Curl::Straight,
        beard: Beard::None,
        ..Look::new(1, Folk::everyone(CalendarYear(1200)))
    };
    let low = |length| {
        let mut l = Layers::default();
        hair::draw(&mut l, &Look { length, ..base }, Hat::Bare);
        let ys = corners(&l.mesh()).into_iter().map(|p| p.y);
        ys.fold(f32::MAX, f32::min)
    };
    let all = [
        Length::Ring,
        Length::Bob,
        Length::Shoulder,
        Length::Long,
        Length::Flowing,
    ]
    .map(low);
    assert!(all.windows(2).all(|w| w[1] < w[0]), "{all:?}");
    assert!(all[4] < -0.3);
}

/// How much room (m³) a mesh takes: less than none if its faces look inward.
fn room(l: &Layers) -> f32 {
    let mesh = l.mesh();
    let at = corners(&mesh);
    let index: Vec<usize> = mesh.indices().unwrap().iter().collect();
    let (faces, _) = index.as_chunks::<3>();
    let part = |f: &[usize; 3]| at[f[0]].cross(at[f[1]]).dot(at[f[2]]) / 6.0;
    faces.iter().map(part).sum()
}

/// The faces of everything drawn look outward.
#[test]
fn faces_look_out() {
    for (look, _) in crowd() {
        let drawn = |draw: &dyn Fn(&mut Layers)| {
            let mut l = Layers::default();
            draw(&mut l);
            room(&l)
        };
        let face = drawn(&|l| face::draw(l, &look));
        assert!((0.008..0.02).contains(&face), "{face}");
        if look.length != Length::Bald {
            let hair = drawn(&|l| hair::draw(l, &look, Hat::Bare));
            assert!(hair > 1e-5, "{hair} {look:?}");
        }
        if look.beard != Beard::None && look.beard != Beard::Stubble {
            let beard = drawn(&|l| beard::draw(l, &look));
            assert!(beard > 1e-6, "{beard} {look:?}");
        }
    }
    let look = Look::new(1, Folk::everyone(CalendarYear::PRESENT));
    for hat in HATS.into_iter().skip(3) {
        let mut l = Layers::default();
        hats::draw(&mut l, Headgear::new(hat, [9; 3]), &look);
        assert!(room(&l) > 1e-4, "{hat:?}");
    }
}

#[test]
fn a_limb_ends_in_a_hand_where_it_should() {
    let limb = shape::Limb {
        from: Vec3::new(0.0, 1.3, 0.18),
        to: Vec3::new(0.4, 1.0, 0.1),
        bend: Vec3::new(-0.05, -0.1, 0.03),
        thick: [0.055, 0.045, 0.035],
    };
    assert!(limb.at(0.0).distance(limb.from) < 1e-6);
    assert!(limb.at(1.0).distance(limb.to) < 1e-6);
    let mut l = Layers::default();
    let sleeve = shape::Sleeve {
        cloth: (Surface::Weave, [40, 60, 90]),
        share: 0.9,
        fur: None,
        bulk: 0.0,
        pelt: None,
    };
    shape::arm(&mut l, &limb, sleeve, [90, 60, 40]);
    let near = |to: Vec3| {
        let far = corners(&l.mesh()).into_iter().map(|p| p.distance(to));
        far.fold(f32::MAX, f32::min)
    };
    assert!(near(limb.to) < 0.06 && near(limb.from) < 0.07);
}

/// A skull is round about the head and its faces' places are on it.
#[test]
fn a_face_is_on_the_skull() {
    for long in [90, 100, 112] {
        let skull = skull::Skull::new(long);
        for (y, z) in [(0.1, 0.03), (0.2, -0.04), (0.26, 0.05)] {
            let p = skull.face(y, z, 0.0);
            assert!((p.z - z).abs() < 1e-3 && p.x > 0.09, "{p}");
        }
        assert!(skull.at(PI, 0.0, 0.0).x < -0.1);
    }
}

/// Men are broadest at the shoulders, women at the hips over a narrow waist, and only theirs
/// stands out before the chest.
#[test]
fn men_and_women_are_shaped_their_own_way() {
    let breadth = |build, share: [f32; 2]| {
        let mut b = Builder::default();
        shape::Torso::new(Vec3::ZERO, Vec3::Y, 1.0, build).draw(&mut b, share, 0.0);
        let most = |f: fn(&Vec3) -> f32| b.positions().iter().map(f).fold(0.0, f32::max);
        [most(|p| p.z), most(|p| p.x)]
    };
    let parts = [[0.0, 0.04], [0.32, 0.36], [0.62, 0.68]];
    let [hips, waist, chest] = parts.map(|s| breadth(Build::Man, s));
    assert!(chest[0] > 1.2 * hips[0] && chest[0] > 1.2 * waist[0]);
    let [hips, waist, bust] = parts.map(|s| breadth(Build::Woman, s));
    assert!(hips[0] > 1.35 * waist[0] && hips[0] > 1.1 * bust[0]);
    assert!(bust[1] > 1.3 * waist[1] && bust[0] < 0.85 * chest[0]);
}

/// What is printed on a shirt lies on the chest or the back, faces out and can be read from there.
#[test]
fn logos_are_on_the_chest() {
    for (build, back) in [Build::Man, Build::Woman, Build::Child]
        .into_iter()
        .flat_map(|build| [(build, false), (build, true)])
    {
        // Which way it faces.
        let out = if back { -1.0 } else { 1.0 };
        let size = if build == Build::Child { 0.6 } else { 1.0 };
        let torso = Torso::new(Vec3::ZERO, Vec3::new(-0.02, 0.51 * size, 0.0), size, build);
        let shirt = [0.14, 1.0];
        let mut plain = Layers::default();
        torso.draw(plain.of([200; 3]), shirt, 0.0);
        let mut print = Layers::default();
        let paint = (Surface::Logo(Logo::TimeFly), [200; 3]);
        torso.print(&mut print, paint, shirt, Print { back, over: 0.0 });
        let read = |l: &Layers, a| {
            let mesh = l.mesh();
            mesh.attribute(a).unwrap().as_float3().unwrap().to_vec()
        };
        let chest = plain.mesh();
        let at = read(&plain, Mesh::ATTRIBUTE_POSITION);
        let order: Vec<usize> = chest.indices().unwrap().iter().collect();
        // How far out the shirt is at a height and a side.
        let ahead = |y: f32, z: f32| {
            let hit = |t: &[usize]| {
                let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(at[t[k]]));
                let n = (b - a).cross(c - a);
                let within = |p: Vec3, q: Vec3| {
                    let (e, r) = ((q - p).zy(), Vec2::new(z, y) - p.zy());
                    e.perp_dot(r) * n.x.signum() <= 1e-7
                };
                let inside = within(a, b) && within(b, c) && within(c, a);
                let x = a.x - (n.y * (y - a.y) + n.z * (z - a.z)) / n.x;
                (n.x.abs() > 1e-9 && inside).then_some(out * x)
            };
            order.chunks(3).filter_map(hit).fold(f32::MIN, f32::max)
        };
        let normals = read(&print, Mesh::ATTRIBUTE_NORMAL);
        for (p, n) in read(&print, Mesh::ATTRIBUTE_POSITION).iter().zip(normals) {
            assert!(out * n[0] > 0.7, "{build:?} {n:?}");
            let off = out * p[0] - ahead(p[1], p[2]);
            assert!((0.001..0.006).contains(&off), "{build:?} {p:?} {off}");
        }
        let mesh = print.mesh();
        let Some(bevy_mesh::VertexAttributeValues::Float32x2(uv)) =
            mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("no texture");
        };
        // On the chest the picture's left is on the wearer's right, and its top is up.
        for (p, [u, v]) in read(&print, Mesh::ATTRIBUTE_POSITION).iter().zip(uv) {
            assert!(out * (u - 0.5) * p[2] <= 1e-6, "{p:?} {u}");
            assert!((0.0..=1.0).contains(v));
        }
        assert!(uv.iter().any(|[_, v]| *v == 0.0) && uv.iter().any(|[_, v]| *v == 1.0));
    }
}

#[test]
fn archaic_hominin_heads_torsos_and_walkers_hold_invariants() {
    for kind in Hominin::ARCHAIC {
        let folk = Folk::everyone(CalendarYear(-100_000)).kind(kind);
        for seed in 0..24u64 {
            let look = Look::new(seed, folk);
            assert_eq!(look.kind, kind);
            assert_eq!(look.glasses, Glasses::None);
            let worn = if seed % 3 == 0 {
                Headgear::new(Hat::Pelt, [112, 86, 62])
            } else {
                Headgear::BARE
            };
            let full = head(&look, worn).mesh();
            let far = far_head(&look, worn).mesh();
            assert!(triangles(&full) < 4_100, "{kind:?} {}", triangles(&full));
            assert!(triangles(&far) < 1_600, "{kind:?} {}", triangles(&far));
            assert!(5 * triangles(&far) < 3 * triangles(&full), "{kind:?}");
            for p in corners(&full) {
                assert!(p.is_finite(), "{kind:?}");
                assert!(p.x < 0.3 && p.x > -0.32 && p.z.abs() < 0.3, "{kind:?} {p}");
                assert!(p.y > -0.42 && p.y < 0.46, "{kind:?} {p}");
            }
            let mut face_l = Layers::default();
            face::draw(&mut face_l, &look);
            assert!(
                room(&face_l) > 0.005,
                "{kind:?} face room {}",
                room(&face_l)
            );
            let mut hair_l = Layers::default();
            hair::draw(&mut hair_l, &look, worn.hat);
            beard::draw(&mut hair_l, &look);
            for p in corners(&hair_l.mesh()) {
                let before = p.x > 0.12 && p.z.abs() < 0.055;
                let eyes = (face::EYES_M - 0.028..face::EYES_M + 0.018).contains(&p.y);
                let mouth = (face::MOUTH_M - 0.008..face::MOUTH_M + 0.004).contains(&p.y);
                assert!(
                    !(before && (eyes || (mouth && p.z.abs() < 0.03))),
                    "{kind:?} {p}"
                );
            }
        }
        let mut clothes = figure::Clothes::new([122, 84, 54], [98, 76, 58], [92, 66, 44]);
        if kind == Hominin::Australopithecus {
            let fur = [62, 42, 28];
            clothes.top = figure::FUR;
            clothes.shirt = fur;
            clothes.trousers = fur;
            clothes.belt = fur;
            clothes.sleeves = 0.96;
            clothes.legs = 0.95;
        }
        let w = band::walker(
            7,
            kind,
            folk,
            clothes,
            Headgear::BARE,
            band::Tool::Spear,
            false,
        );
        let posed = band::stride_pose(&w, 0.35, 1.1, 1.0, 0.0, Vec3::new(3.0, 1.4, 0.2));
        assert!(posed.trunk.translation.is_finite());
        assert!(posed.neck.is_finite());
        for p in corners(&w.parts.trunk) {
            assert!(p.is_finite(), "{kind:?}");
        }
    }
    let neanderthal = Torso::of(Vec3::ZERO, Vec3::Y, 1.0, Build::Man, Hominin::Neanderthal);
    let sapiens = Torso::of(Vec3::ZERO, Vec3::Y, 1.0, Build::Man, Hominin::Sapiens);
    assert!(neanderthal.half[2][0] > sapiens.half[2][0] * 1.15);
    assert!(neanderthal.half[2][1] > sapiens.half[2][1] * 1.12);
    assert!(figure::arm_m(Hominin::Australopithecus) > figure::arm_m(Hominin::Sapiens));
    assert!(figure::leg_m(Hominin::Australopithecus) < figure::leg_m(Hominin::Sapiens));
}
