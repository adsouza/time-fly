//! The bodies of the cars, by numbers (m): x is ahead of the middle, y over the road.
use super::*;

/// A slice across the body: how far ahead it is, its bottom and top, and half its width.
#[derive(Copy, Clone, Debug)]
pub(super) struct Slice {
    pub x: f32,
    pub low: f32,
    pub top: f32,
    pub half: f32,
}

pub(super) const fn s(x: f32, low: f32, top: f32, half: f32) -> Slice {
    Slice { x, low, top, half }
}

/// A body with its cabin.
#[derive(Copy, Clone, Debug)]
pub(super) struct Shape {
    /// From the front back.
    pub slices: &'static [Slice],
    /// The cabin's glass, at its foot and where the roof starts.
    pub glass: [Level; 2],
    /// The top of the roof.
    pub top: f32,
    /// The painted pillars of its sides, each from one share of the way back to another.
    pub pillars: &'static [[f32; 2]],
    /// Where the edges of its doors are.
    pub seams: &'static [f32],
    /// The radius of its wheels.
    pub wheel: f32,
    /// How high its front bumper is, and its back one.
    pub bumpers: [f32; 2],
    /// Its headlamps and tail lamps: how high they are, how tall and how broad.
    pub lamps: [[f32; 3]; 2],
    /// The same for its grille.
    pub grille: [f32; 3],
}

const CHECKER_A4: Shape = Shape {
    slices: &[
        s(2.6, 0.45, 0.88, 0.62),
        s(2.5, 0.32, 1.02, 0.82),
        s(2.1, 0.27, 1.09, 0.93),
        s(1.1, 0.26, 1.12, 0.95),
        s(-1.2, 0.26, 1.11, 0.95),
        s(-2.1, 0.28, 1.02, 0.9),
        s(-2.45, 0.32, 0.88, 0.78),
        s(-2.6, 0.42, 0.72, 0.6),
    ],
    glass: [
        level(1.08, 1.02, 1.6, 0.86, 0.12),
        level(1.6, 0.5, 1.0, 0.7, 0.14),
    ],
    top: 1.74,
    pillars: &[[0.36, 0.42], [0.7, 0.76], [0.92, 1.0]],
    seams: &[0.95, 0.12, -0.9],
    wheel: 0.36,
    bumpers: [0.48, 0.46],
    lamps: [[0.8, 0.2, 0.2], [0.68, 0.16, 0.1]],
    grille: [0.68, 0.26, 0.76],
};

const MARATHON: Shape = Shape {
    slices: &[
        s(2.535, 0.42, 0.9, 0.86),
        s(2.46, 0.32, 0.98, 0.93),
        s(1.9, 0.27, 1.02, 0.955),
        s(0.95, 0.26, 1.05, 0.965),
        s(-1.3, 0.26, 1.06, 0.965),
        s(-2.3, 0.28, 1.02, 0.94),
        s(-2.535, 0.4, 0.94, 0.86),
    ],
    glass: [
        level(1.02, 1.02, 1.62, 0.87, 0.1),
        level(1.48, 0.52, 1.16, 0.74, 0.1),
    ],
    top: 1.6,
    pillars: &[[0.38, 0.43], [0.74, 0.79], [0.95, 1.0]],
    seams: &[0.95, -0.02, -1.0],
    wheel: 0.35,
    bumpers: [0.46, 0.46],
    lamps: [[0.76, 0.19, 0.38], [0.74, 0.16, 0.16]],
    grille: [0.74, 0.22, 0.9],
};

const CAPRICE: Shape = Shape {
    slices: &[
        s(2.72, 0.34, 0.66, 0.78),
        s(2.62, 0.25, 0.76, 0.9),
        s(2.2, 0.21, 0.85, 0.97),
        s(0.95, 0.2, 0.95, 0.985),
        s(-1.3, 0.2, 0.98, 0.985),
        s(-2.35, 0.23, 0.96, 0.95),
        s(-2.64, 0.28, 0.9, 0.88),
        s(-2.72, 0.36, 0.8, 0.78),
    ],
    glass: [
        level(0.93, 1.08, 1.78, 0.9, 0.12),
        level(1.32, 0.26, 1.0, 0.7, 0.12),
    ],
    top: 1.42,
    pillars: &[[0.42, 0.46], [0.8, 0.86], [0.96, 1.0]],
    seams: &[0.98, -0.12, -1.0],
    wheel: 0.34,
    bumpers: [0.42, 0.42],
    lamps: [[0.6, 0.12, 0.42], [0.7, 0.16, 0.34]],
    grille: [0.6, 0.11, 0.62],
};

const SUV: Shape = Shape {
    slices: &[
        s(2.3, 0.38, 0.88, 0.78),
        s(2.2, 0.28, 0.98, 0.88),
        s(1.7, 0.24, 1.05, 0.925),
        s(0.95, 0.23, 1.1, 0.93),
        s(-1.4, 0.23, 1.13, 0.93),
        s(-2.12, 0.26, 1.13, 0.9),
        s(-2.3, 0.4, 1.02, 0.82),
    ],
    glass: [
        level(1.08, 1.12, 2.1, 0.86, 0.1),
        level(1.55, 0.34, 1.8, 0.71, 0.1),
    ],
    top: 1.68,
    pillars: &[[0.4, 0.43], [0.72, 0.75], [0.92, 1.0]],
    seams: &[1.0, 0.0, -0.95],
    wheel: 0.36,
    bumpers: [0.44, 0.46],
    lamps: [[0.82, 0.09, 0.42], [0.92, 0.12, 0.4]],
    grille: [0.68, 0.2, 0.9],
};

const MINIVAN: Shape = Shape {
    slices: &[
        s(2.585, 0.34, 0.8, 0.8),
        s(2.47, 0.25, 0.92, 0.92),
        s(1.95, 0.22, 1.02, 0.98),
        s(1.2, 0.21, 1.08, 0.995),
        s(-1.6, 0.21, 1.1, 0.995),
        s(-2.4, 0.25, 1.1, 0.96),
        s(-2.585, 0.38, 1.0, 0.87),
    ],
    glass: [
        level(1.06, 1.5, 2.36, 0.92, 0.1),
        level(1.6, 0.52, 2.12, 0.76, 0.1),
    ],
    top: 1.74,
    pillars: &[[0.32, 0.35], [0.61, 0.64], [0.93, 1.0]],
    seams: &[1.12, 0.05, -1.05],
    wheel: 0.35,
    bumpers: [0.42, 0.46],
    lamps: [[0.76, 0.09, 0.4], [0.92, 0.12, 0.44]],
    grille: [0.58, 0.2, 1.0],
};

const ROBOTAXI: Shape = Shape {
    slices: &[
        s(2.34, 0.36, 0.8, 0.78),
        s(2.24, 0.26, 0.9, 0.9),
        s(1.75, 0.22, 0.98, 0.945),
        s(1.1, 0.21, 1.02, 0.947),
        s(-1.4, 0.21, 1.07, 0.947),
        s(-2.12, 0.27, 1.06, 0.9),
        s(-2.34, 0.42, 0.98, 0.82),
    ],
    glass: [
        level(1.0, 1.36, 2.04, 0.88, 0.1),
        level(1.44, 0.34, 1.4, 0.7, 0.1),
    ],
    top: 1.56,
    pillars: &[[0.45, 0.48], [0.76, 0.79], [0.95, 1.0]],
    seams: &[1.0, -0.06, -1.05],
    wheel: 0.38,
    bumpers: [0.42, 0.46],
    lamps: [[0.76, 0.08, 0.34], [0.92, 0.09, 0.42]],
    grille: [0.64, 0.17, 0.8],
};

const ROBOTAXI_VAN: Shape = Shape {
    slices: &[
        s(2.345, 0.36, 0.98, 0.8),
        s(2.24, 0.26, 1.08, 0.91),
        s(1.85, 0.22, 1.12, 0.945),
        s(-1.9, 0.22, 1.12, 0.945),
        s(-2.26, 0.26, 1.1, 0.91),
        s(-2.345, 0.38, 1.02, 0.84),
    ],
    glass: [
        level(1.09, 2.05, 2.24, 0.88, 0.12),
        level(1.68, 1.2, 2.06, 0.79, 0.12),
    ],
    top: 1.84,
    pillars: &[[0.22, 0.25], [0.62, 0.65], [0.94, 1.0]],
    seams: &[1.0, -0.05, -1.05],
    wheel: 0.36,
    bumpers: [0.42, 0.44],
    lamps: [[0.88, 0.07, 0.36], [0.94, 0.07, 0.44]],
    grille: [0.66, 0.14, 0.9],
};

/// The body of every car but the Model K.
pub(super) fn shape(car: Car) -> Shape {
    match car {
        Car::ModelK | Car::CheckerA4 => CHECKER_A4,
        Car::Marathon => MARATHON,
        Car::Caprice => CAPRICE,
        Car::Suv => SUV,
        Car::Minivan => MINIVAN,
        Car::Robotaxi => ROBOTAXI,
        Car::RobotaxiVan => ROBOTAXI_VAN,
    }
}
