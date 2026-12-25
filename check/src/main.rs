//! Compares each function with pvlib-python's results in `reference.rs`.

mod reference;

use pvlib_rattle::atmosphere::get_relative_airmass;
use pvlib_rattle::irradiance::{
    aoi, aoi_projection, beam_component, get_extra_radiation, get_total_irradiance, SkyModel, SOLAR_CONSTANT,
};
use pvlib_rattle::solarposition::ephemeris;
use reference::{EXPECTED, INPUTS, SUN_EXPECTED, SUN_INPUTS};

const NAMES: [&str; 5] = ["get_extra_radiation", "get_relative_airmass", "aoi_projection", "aoi", "beam_component"];
const MODELS: [&str; 5] = ["isotropic", "klucher", "haydavies", "reindl", "perez"];
const SUN: [&str; 6] = ["apparent_elevation", "elevation", "azimuth", "apparent_zenith", "zenith", "solar_time"];

/// NaN only matches NaN, and an infinity itself.
fn agrees(got: f64, want: f64, allowed: f64) -> bool {
    if want.is_nan() || got.is_nan() {
        return want.is_nan() && got.is_nan();
    }
    if want.is_infinite() || got.is_infinite() {
        return want == got;
    }
    (got - want).abs() <= allowed
}

fn main() {
    let mut compared = 0u32;
    let mut wrong = 0u32;
    for case in 0..INPUTS.len() {
        let [tilt, azimuth, zenith, sun, dni, ghi, dhi, albedo, day] = INPUTS[case];
        let dni_extra = get_extra_radiation(day, SOLAR_CONSTANT);
        let airmass = get_relative_airmass(zenith);
        let mut got = [0.0; 30];
        got[0] = dni_extra;
        got[1] = airmass;
        got[2] = aoi_projection(tilt, azimuth, zenith, sun);
        got[3] = aoi(tilt, azimuth, zenith, sun);
        got[4] = beam_component(tilt, azimuth, zenith, sun, dni);
        let models = [
            SkyModel::Isotropic,
            SkyModel::Klucher,
            SkyModel::HayDavies { dni_extra },
            SkyModel::Reindl { dni_extra },
            SkyModel::Perez { dni_extra, airmass },
        ];
        for m in 0..models.len() {
            let poa = get_total_irradiance(tilt, azimuth, zenith, sun, dni, ghi, dhi, albedo, models[m]);
            let at = 5 + m * 5;
            got[at] = poa.poa_global;
            got[at + 1] = poa.poa_direct;
            got[at + 2] = poa.poa_diffuse;
            got[at + 3] = poa.poa_sky_diffuse;
            got[at + 4] = poa.poa_ground_diffuse;
        }
        for i in 0..got.len() {
            compared += 1;
            // `acos` magnifies rounding near 1.
            let allowed = if i == 3 { 1e-5 } else { 1e-9 };
            if !agrees(got[i], EXPECTED[case][i], allowed) {
                wrong += 1;
                let name = if i < 5 { NAMES[i] } else { MODELS[(i - 5) / 5] };
                println!("case {case}, {name} (column {i}): got {}, pvlib gives {}", got[i], EXPECTED[case][i]);
            }
        }
    }
    for case in 0..SUN_INPUTS.len() {
        let [year, day, hours, latitude, longitude, pressure, temperature] = SUN_INPUTS[case];
        let sun = ephemeris(year, day, hours, latitude, longitude, pressure, temperature);
        let got = [
            sun.apparent_elevation,
            sun.elevation,
            sun.azimuth,
            sun.apparent_zenith,
            sun.zenith,
            sun.solar_time,
        ];
        for i in 0..got.len() {
            compared += 1;
            if !agrees(got[i], SUN_EXPECTED[case][i], 1e-8) {
                wrong += 1;
                println!("sun {case}, {}: got {}, pvlib gives {}", SUN[i], got[i], SUN_EXPECTED[case][i]);
            }
        }
    }
    println!("{compared} values compared with pvlib, {wrong} wrong");
    if wrong > 0 {
        std::process::exit(1);
    }
}
