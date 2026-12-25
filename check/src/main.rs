//! Compares each function with pvlib-python's results in `reference.rs`.

mod reference;

use pvlib_rattle::irradiance::{
    aoi, aoi_projection, beam_component, get_extra_radiation, get_total_irradiance, SkyModel, SOLAR_CONSTANT,
};
use reference::{EXPECTED, INPUTS};

const NAMES: [&str; 4] = ["get_extra_radiation", "aoi_projection", "aoi", "beam_component"];
const MODELS: [&str; 4] = ["isotropic", "klucher", "haydavies", "reindl"];

/// NaN only matches NaN, and an infinity itself. `acos` magnifies rounding near 1, so an angle may
/// differ by more than the rest.
fn agrees(got: f64, want: f64, is_angle: bool) -> bool {
    if want.is_nan() || got.is_nan() {
        return want.is_nan() && got.is_nan();
    }
    if want.is_infinite() || got.is_infinite() {
        return want == got;
    }
    let allowed = if is_angle { 1e-5 } else { 1e-9 };
    (got - want).abs() <= allowed
}

fn main() {
    let mut compared = 0u32;
    let mut wrong = 0u32;
    for case in 0..INPUTS.len() {
        let [tilt, azimuth, zenith, sun, dni, ghi, dhi, albedo, day] = INPUTS[case];
        let dni_extra = get_extra_radiation(day, SOLAR_CONSTANT);
        let mut got = [0.0; 24];
        got[0] = dni_extra;
        got[1] = aoi_projection(tilt, azimuth, zenith, sun);
        got[2] = aoi(tilt, azimuth, zenith, sun);
        got[3] = beam_component(tilt, azimuth, zenith, sun, dni);
        let models = [
            SkyModel::Isotropic,
            SkyModel::Klucher,
            SkyModel::HayDavies { dni_extra },
            SkyModel::Reindl { dni_extra },
        ];
        for m in 0..models.len() {
            let poa = get_total_irradiance(tilt, azimuth, zenith, sun, dni, ghi, dhi, albedo, models[m]);
            let at = 4 + m * 5;
            got[at] = poa.poa_global;
            got[at + 1] = poa.poa_direct;
            got[at + 2] = poa.poa_diffuse;
            got[at + 3] = poa.poa_sky_diffuse;
            got[at + 4] = poa.poa_ground_diffuse;
        }
        for i in 0..got.len() {
            compared += 1;
            if !agrees(got[i], EXPECTED[case][i], i == 2) {
                wrong += 1;
                let name = if i < 4 { NAMES[i] } else { MODELS[(i - 4) / 5] };
                println!("case {case}, {name} (column {i}): got {}, pvlib gives {}", got[i], EXPECTED[case][i]);
            }
        }
    }
    println!("{compared} values compared with pvlib, {wrong} wrong");
    if wrong > 0 {
        std::process::exit(1);
    }
}
