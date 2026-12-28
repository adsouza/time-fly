//! Renders the globe headless to a PNG through the real shaders, for visual review.
//!
//! `cargo run -p timefly --example globe_shot -- <asset_root> <age_years> <lat> <lon> <out.png> [size] [altitude_km back_deg] [--water] [--game-sun]`
//!
//! `--water` first runs the era's continental water pass (as the game does once the slider
//! settles), so the shot shows the rivers and lakes the globe draws near the fly.
//!
//! `--game-sun` lights the globe as the game does, so the night side is dark and shows the auroras.
//!
//! With `altitude_km` and `back_deg`, the camera is oblique: it sits `altitude_km` above the
//! point `back_deg` degrees south of `(lat, lon)` and looks north at it, as the chase camera
//! sees the globe from low flight. Otherwise it looks straight down from 2.6 Earth radii.

mod capture_lock;

use std::path::PathBuf;

use timefly::globe::EARTH_RADIUS_KM;
use timefly::globe::capture::CaptureSession;
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};

fn main() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let water = args.iter().any(|a| a == "--water");
    let game_sun = args.iter().any(|a| a == "--game-sun");
    args.retain(|a| a != "--water" && a != "--game-sun");
    if args.len() < 5 {
        return Err(
            "usage: globe_shot <asset_root> <age_years> <lat> <lon> <out.png> [size] [altitude_km back_deg] [--water] [--game-sun]"
                .into(),
        );
    }
    let number = |i: usize| {
        args[i]
            .parse::<f64>()
            .map_err(|e| format!("{}: {e}", args[i]))
    };
    let size = args
        .get(5)
        .map_or(Ok(640), |s| s.parse::<u32>().map_err(|e| e.to_string()))?;
    let (lat, lon) = (number(2)?, number(3)?);
    let _capture = capture_lock::acquire()?;
    let root = PathBuf::from(&args[0]);
    let age = YearsBp(number(1)?);
    let mut session = CaptureSession::new(&root, (size, size), false)?;
    session.game_sun = game_sun;
    if water {
        session.load_water(age)?;
    }
    let shot = if args.len() >= 8 {
        let (altitude_km, back_deg) = (number(6)?, number(7)?);
        let point = |lat: f64| geo_to_render(latlon_to_geo(lat, lon)).0.as_vec3();
        let target = point(lat) * EARTH_RADIUS_KM as f32;
        let eye = point(lat - back_deg) * (EARTH_RADIUS_KM + altitude_km) as f32;
        session.shoot_view(age, eye, target)?
    } else {
        session.shoot(age, (lat, lon), 2.6 * EARTH_RADIUS_KM)?
    };
    shot.save_png(std::path::Path::new(&args[4]))?;
    println!("wrote {}", args[4]);
    Ok(())
}
