//! The cats and bears on their feet. A model of theirs among the living animals or the Ice Ages'
//! rests (it lies down, or rears at a tree); these are the same animals up and walking, after
//! every other model. [`crate::roam`] moves them.

use super::*;
use cenozoic::Species;
use modern::Animal;

/// The first of them, after the horses' other coats.
pub const BASE: usize = horses::OTHER_COATS + horses::COATS.len() - 1;

const fn living(a: Animal) -> usize {
    modern::BASE + a as usize
}

const fn fossil(s: Species) -> usize {
    cenozoic::BASE + s as usize
}

/// The model each of them rests as, in the order of their own.
pub const RESTING: [usize; 12] = [
    living(Animal::Lion),
    herds::LIONESS,
    living(Animal::Tiger),
    living(Animal::Leopard),
    living(Animal::SnowLeopard),
    living(Animal::Grizzly),
    living(Animal::Polar),
    fossil(Species::Smilodon),
    fossil(Species::CaveLion),
    fossil(Species::MarsupialLion),
    fossil(Species::CaveBear),
    living(Animal::SunBear),
];

/// The model of the animal of `kind` on its feet, for one that rests.
pub fn walking(kind: usize) -> Option<usize> {
    Some(BASE + RESTING.iter().position(|k| *k == kind)?)
}

/// The model that the animal of `kind` rests as, if it is one of these; else `kind`.
pub fn resting(kind: usize) -> usize {
    let own = kind.checked_sub(BASE).and_then(|i| RESTING.get(i));
    own.copied().unwrap_or(kind)
}

/// The model of the animal of `kind` placed with `seed`: for one that rests, more often than not
/// the one on its feet.
pub fn up(kind: usize, seed: u32) -> usize {
    walking(kind)
        .filter(|_| herds::mix(seed ^ 0x3c6e_f372) % 8 < 5)
        .unwrap_or(kind)
}

/// The model for entry `index` in [`RESTING`].
pub fn model(index: usize) -> Model {
    use Animal::*;
    let body = match index {
        0 => modern::on_foot(Lion, true),
        1 => modern::on_foot(Lion, false),
        2 => modern::on_foot(Tiger, false),
        3 => modern::on_foot(Leopard, false),
        4 => modern::on_foot(SnowLeopard, false),
        5 => modern::on_foot(Grizzly, false),
        6 => modern::on_foot(Polar, false),
        7 => smilodon(),
        8 => dyed(modern::on_foot(Lion, false), [191, 151, 91]),
        9 => marsupial_lion(),
        10 => dyed(modern::on_foot(Grizzly, false), [79, 57, 42]),
        11 => modern::on_foot(SunBear, false),
        _ => panic!("on_foot model index out of range: {index}"),
    };
    bitten::with_morsel(body)
}

/// Their models, in the order of [`RESTING`].
pub fn models() -> [Model; 12] {
    std::array::from_fn(model)
}

/// `model` with its coat dyed `colour`.
fn dyed(mut model: Model, [r, g, b]: [u8; 3]) -> Model {
    let coat = main_colour(&model);
    for (Painted(_, colour, _), _) in &mut model {
        if Some(*colour) == coat {
            *colour = Color::srgb_u8(r, g, b);
        }
    }
    model
}

/// Without its long tail, and a bob of `colour` in its place.
fn bobbed(model: Model, colour: [u8; 3]) -> Model {
    let mut root = Vec3::ZERO;
    let mut model: Model = model
        .into_iter()
        .filter(|(_, motion)| match motion {
            Motion::Sway(at) => {
                root = *at;
                false
            }
            _ => true,
        })
        .collect();
    let mut bob = Builder::default();
    taper(
        &mut bob,
        root,
        root + Vec3::new(-0.19, -0.12, 0.),
        0.055,
        0.03,
    );
    oval(
        &mut bob,
        root + Vec3::new(-0.19, -0.12, 0.),
        Vec3::splat(0.034),
    );
    model.push((painted(bob, colour), Motion::Sway(root)));
    model
}

/// The sabre-toothed cat: a lion's height, but as heavy as a bear before, with a bobbed tail and
/// canines that hang past its chin.
fn smilodon() -> Model {
    const COAT: [u8; 3] = [185, 121, 58];
    let mut model = bobbed(dyed(modern::on_foot(Animal::Lion, false), COAT), COAT);
    let mut chest = Builder::default();
    oval(
        &mut chest,
        Vec3::new(0.36, 0.86, 0.),
        Vec3::new(0.52, 0.4, 0.33),
    );
    let skin = model
        .iter()
        .find(|(_, m)| matches!(m, Motion::Heave(_)))
        .map(|(Painted(_, _, coat), m)| (*coat, *m));
    if let Some((coat, heave)) = skin {
        let Painted(mesh, colour, _) = painted(chest, COAT);
        model.push((Painted(mesh, colour, coat), heave));
    }
    let look = model.iter().map(|(_, m)| *m);
    let look = look.clone().find(|m| matches!(m, Motion::Head(..)));
    let mut teeth = Builder::default();
    for side in [-1., 1.] {
        let root = Vec3::new(1.13, 0.89, 0.09 * side);
        taper(
            &mut teeth,
            root,
            root + Vec3::new(-0.05, -0.24, 0.01 * side),
            0.032,
            0.005,
        );
    }
    model.push((
        painted(teeth, [226, 210, 168]),
        look.unwrap_or(Motion::Still),
    ));
    model
}

/// Thylacoleo: a leopard's size, thickset, dark bars across its back.
fn marsupial_lion() -> Model {
    let tuft = |(Painted(_, colour, _), motion): &(Painted, Motion)| {
        matches!(motion, Motion::Sway(_)) && *colour == Color::srgb_u8(106, 58, 29)
    };
    let lioness = modern::on_foot(Animal::Lion, false).into_iter();
    let mut model = dyed(lioness.filter(|p| !tuft(p)).collect(), [148, 126, 87]);
    let mut dark = Builder::default();
    bars(
        &mut dark,
        &[
            [-0.7, 0.795, 0.22, 0.21],
            [-0.46, 0.795, 0.293, 0.28],
            [-0.22, 0.795, 0.326, 0.313],
            [0.02, 0.795, 0.335, 0.323],
            [0.26, 0.795, 0.321, 0.31],
        ],
    );
    model.push((painted(dark, [45, 34, 30]), Motion::Heave(0.795)));
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limbs::limbs;

    #[test]
    fn each_resting_animal_has_a_model_on_its_feet() {
        let models = models();
        assert_eq!(models.len(), RESTING.len());
        for (kind, model) in RESTING.into_iter().zip(&models) {
            let up = walking(kind).unwrap();
            assert_eq!(resting(up), kind);
            assert_eq!(resting(kind), kind);
            assert_eq!(footprint(up), footprint(kind));
            assert_eq!(limbs(model.iter().map(|(_, m)| *m)).len(), 4, "{kind}");
            let low = |mesh: &Mesh| {
                let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
                at.as_float3()
                    .unwrap()
                    .iter()
                    .map(|v| v[1])
                    .fold(f32::MAX, f32::min)
            };
            let sole = (model.iter())
                .map(|(Painted(mesh, ..), _)| low(mesh))
                .fold(f32::MAX, f32::min);
            assert!(sole.abs() < 0.06, "{kind}: {sole}");
        }
        assert_eq!(walking(modern::BASE + Animal::Moose as usize), None);
    }

    #[test]
    fn more_of_them_walk_than_lie_down() {
        let tiger = living(Animal::Tiger);
        let up = (0..800).filter(|s| up(tiger, *s) != tiger).count();
        assert!((440..560).contains(&up), "{up}");
        let moose = living(Animal::Moose);
        assert!((0..50).all(|s| super::up(moose, s) == moose));
    }
}
