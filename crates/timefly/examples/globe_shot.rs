//! Renders the globe headless to a PNG through the real shaders, for visual review.
//!
//! `cargo run -p timefly --example globe_shot -- <asset_root> <age_years> <lat> <lon> <out.png> [size] [altitude_km back_deg]`
//!
//! With `altitude_km` and `back_deg`, the camera is oblique: it sits `altitude_km` above the
//! point `back_deg` degrees south of `(lat, lon)` and looks north at it, as the chase camera
//! sees the globe from low flight. Otherwise it looks straight down from 2.6 Earth radii.

mod capture_lock;

use std::path::PathBuf;

use timefly::globe::EARTH_RADIUS_KM;
use timefly::globe::capture::{CaptureRequest, CaptureSession, capture_globe};
use timefly_core::deep_time::YearsBp;
use timefly_core::geo::{geo_to_render, latlon_to_geo};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 5 {
        return Err(
            "usage: globe_shot <asset_root> <age_years> <lat> <lon> <out.png> [size] [altitude_km back_deg]"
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
    let shot = if args.len() >= 8 {
        let (altitude_km, back_deg) = (number(6)?, number(7)?);
        let point = |lat: f64| geo_to_render(latlon_to_geo(lat, lon)).0.as_vec3();
        let target = point(lat) * EARTH_RADIUS_KM as f32;
        let eye = point(lat - back_deg) * (EARTH_RADIUS_KM + altitude_km) as f32;
        CaptureSession::new(&PathBuf::from(&args[0]), (size, size), false)?.shoot_view(
            YearsBp(number(1)?),
            eye,
            target,
        )?
    } else {
        capture_globe(&CaptureRequest {
            asset_root: PathBuf::from(&args[0]),
            age: YearsBp(number(1)?),
            size: (size, size),
            look_at_lat_lon: (lat, lon),
            distance_km: 2.6 * EARTH_RADIUS_KM,
        })?
    };
    shot.save_png(std::path::Path::new(&args[4]))?;
    println!("wrote {}", args[4]);
    Ok(())
}
