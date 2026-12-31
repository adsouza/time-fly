//! Three red pillars in a row. People say they were brothers. They're not speaking.
use super::*;

const RED_ROCK: Colour = [174, 112, 88];

pub(super) fn three(s: &mut Site) {
    let phase = s.phase.unwrap_or("wings");
    s.crag(
        &[LEAF, tone(LEAF, 8), tone(LEAF, -6)],
        &[
            (ring([330., 250.], 1., 2), -6.),
            (ring([240., 176.], 1., 7), 60.),
            (ring([176., 118.], 1., 12), 96.),
        ],
        26.,
        0.03,
    );
    let all = [
        (Vec2::new(-104., 14.), [44., 62.], 296., 0.82),
        (Vec2::new(-14., -4.), [30., 56.], 312., 0.74),
        (Vec2::new(82., 6.), [46., 66.], 340., 0.86),
    ];
    for (i, (p, half, h, waist)) in all.into_iter().enumerate() {
        tower(
            s,
            tone(RED_ROCK, 8 * i as i32 - 8),
            p,
            half,
            h,
            waist,
            71 * i,
        );
    }
    for i in 0..s.steps(70, 36, 14) {
        let v = Vec2::from_angle(TAU * odd(i + 300));
        let k = 0.55 + 0.4 * odd(i + 400);
        let p = v * Vec2::new(300., 226.) * k;
        let y = 96. * (1. - (k - 0.5) / 0.5).clamp(0., 1.);
        s.tree(p, y - 6., 15. + 9. * odd(i + 500));
    }
    match phase {
        "temple" => temple(s),
        "wings" => {
            temple(s);
            // Up the crack between two of them. It's just wide enough for you and your elbows.
            let way = [
                (-56., 96., 128.),
                (-58., 98., 60.),
                (-55., 150., 20.),
                (-58., 210., -20.),
                (-54., 262., -44.),
            ]
            .map(|(x, y, z)| Vec3::new(x, y, z));
            for w in way.windows(2) {
                s.beam([184, 170, 148], w[0], w[1], 1.6);
            }
            flier(s, Vec3::new(33., 232., 30.));
        }
        _ => {}
    }
}

fn temple(s: &mut Site) {
    s.placed(Vec2::new(-30., 112.), 0., |s| {
        s.block(GRANITE, [0., 0., 44., 24.], 84., 98.);
        s.hall(TEMPLE, [0., -2., 24., 12.], 98., 5, [5., 5.]);
        folk(s, &[(-3., 8.), (3., 9.), (6., 8.)], 98.);
    });
}

/// Somebody in a suit with wings, who's jumped out of a helicopter in order to fit through a gap. I do it
/// all the time and nobody's ever clapped.
fn flier(s: &mut Site, at: Vec3) {
    if !s.near() {
        return;
    }
    let c = [226, 62, 52];
    let line = [
        Vec3::new(0., 0., -1.),
        Vec3::new(1.2, 0., -0.5),
        Vec3::new(0.5, 0., 1.2),
        Vec3::new(-0.5, 0., 1.2),
        Vec3::new(-1.2, 0., -0.5),
    ]
    .map(|p| at + p);
    face(s.m.part(c), &line, Vec3::Y);
    face(s.m.part(c), &line, Vec3::NEG_Y);
    s.rod(DARK, at - Vec3::Z * 1.2, at + Vec3::Z * 1.2, 0.2);
}
