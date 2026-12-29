//! How an animal looks up at the fly as it comes by: its notice radius and how far its head
//! turns. The shell's `wildlife::attention` runs the encounter clock.

/// How an animal attends to the fly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    Bird,
    Pigeon,
    Crow,
    Duck,
    Raccoon,
    Squirrel,
    Raptor,
    Parrot,
    Owl,
    Arboreal,
    Sloth,
    Snake,
    Grazer,
    Giant,
    Hunter,
    Bear,
    Ape,
    Sleeper,
    Elephant,
    Giraffe,
    Drinking,
}
impl Style {
    // Notice radius, response rate, yaw limit, downward and upward pitch.
    pub fn limits(self) -> [f32; 5] {
        use Style::*;
        match self {
            Snake => [4.5, 5.8, 0.94, 0.24, 0.58],
            Bird => [3.5, 12., 1.36, 0.68, 0.73],
            Pigeon => [6., 11., 1.5, 0.8, 0.6],
            Crow => [11., 9., 1.6, 1., 0.7],
            Duck => [7., 7., 1.7, 0.6, 0.7],
            Raccoon => [9., 5., 1.3, 0.7, 0.9],
            Squirrel => [7., 12., 1.4, 0.8, 0.8],
            Arboreal => [8., 8., 1.4, 0.88, 0.75],
            Sloth => [8., 2.8, 1.88, 0.92, 0.8],
            Owl => [9., 9., 2.36, 1., 0.85],
            Parrot => [9., 10., 1.45, 0.94, 0.82],
            Raptor => [18., 7., 1.48, 1.12, 0.78],
            Grazer => [7., 4.2, 0.87, 0.42, 0.52],
            Giant => [10., 2.6, 0.62, 0.31, 0.46],
            Hunter => [9., 6., 1.04, 0.46, 0.61],
            Bear => [8., 3.7, 0.86, 0.43, 0.56],
            Ape => [6., 5., 0.94, 0.42, 0.58],
            Sleeper => [5., 2.9, 0.75, 0., 0.68],
            Elephant => [10., 2.4, 0.63, 0.06, 0.36],
            Giraffe => [10., 3.3, 1.12, 0.92, 0.38],
            Drinking => [7., 3.7, 0.76, 0., 0.45],
        }
    }
}
