//! Irradiance on a tilted surface, ported from `pvlib.irradiance`.

use std::f64::consts::PI;

/// pvlib's default solar constant.
pub const SOLAR_CONSTANT: f64 = 1366.1;

/// pvlib's default albedo.
pub const ALBEDO: f64 = 0.25;

/// The smallest cosine of the zenith that the beam ratio divides by, as in pvlib.
const MIN_COS_ZENITH: f64 = 0.01745;

/// `numpy.maximum`: unlike `f64::max`, it gives NaN if `x` is NaN, so that
/// missing data is never turned into a number.
fn maximum(x: f64, floor: f64) -> f64 {
    if x < floor { floor } else { x }
}

fn cosd(degrees: f64) -> f64 {
    degrees.to_radians().cos()
}

fn sind(degrees: f64) -> f64 {
    degrees.to_radians().sin()
}

fn cube(x: f64) -> f64 {
    x * x * x
}

/// Irradiance at the top of the atmosphere, on a plane facing the sun, by
/// Spencer's method. `day_of_year` starts at 1.
pub fn get_extra_radiation(day_of_year: f64, solar_constant: f64) -> f64 {
    let b = (2.0 * PI / 365.0) * (day_of_year - 1.0);
    let ratio = 1.00011
        + 0.034221 * b.cos()
        + 0.00128 * b.sin()
        + 0.000719 * (2.0 * b).cos()
        + 7.7e-05 * (2.0 * b).sin();
    solar_constant * ratio
}

/// Cosine of the angle of incidence. It is negative when the sun is behind
/// the surface.
pub fn aoi_projection(surface_tilt: f64, surface_azimuth: f64, solar_zenith: f64, solar_azimuth: f64) -> f64 {
    let projection = cosd(surface_tilt) * cosd(solar_zenith)
        + sind(surface_tilt) * sind(solar_zenith) * cosd(solar_azimuth - surface_azimuth);
    projection.clamp(-1.0, 1.0)
}

/// Angle between the sun and the surface's normal, in degrees.
pub fn aoi(surface_tilt: f64, surface_azimuth: f64, solar_zenith: f64, solar_azimuth: f64) -> f64 {
    aoi_projection(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth).acos().to_degrees()
}

/// Direct irradiance on the surface, 0 when the sun is behind it.
pub fn beam_component(
    surface_tilt: f64,
    surface_azimuth: f64,
    solar_zenith: f64,
    solar_azimuth: f64,
    dni: f64,
) -> f64 {
    maximum(dni * aoi_projection(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth), 0.0)
}

/// Irradiance reflected from the ground.
pub fn get_ground_diffuse(surface_tilt: f64, ghi: f64, albedo: f64) -> f64 {
    ghi * albedo * (1.0 - cosd(surface_tilt)) * 0.5
}

/// Diffuse irradiance from a sky that is equally bright everywhere.
pub fn isotropic(surface_tilt: f64, dhi: f64) -> f64 {
    dhi * (1.0 + cosd(surface_tilt)) * 0.5
}

/// Diffuse irradiance from the sky by Klucher's model.
pub fn klucher(
    surface_tilt: f64,
    surface_azimuth: f64,
    dhi: f64,
    ghi: f64,
    solar_zenith: f64,
    solar_azimuth: f64,
) -> f64 {
    let cos_tt = maximum(aoi_projection(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth), 0.0);
    let ratio = dhi / ghi;
    let f = 1.0 - ratio * ratio;
    // 0 / 0 at night: pvlib uses 0 here.
    let f = if f.is_nan() { 0.0 } else { f };
    let term1 = 0.5 * (1.0 + cosd(surface_tilt));
    let term2 = 1.0 + f * cube(sind(0.5 * surface_tilt));
    let term3 = 1.0 + f * (cos_tt * cos_tt) * cube(sind(solar_zenith));
    dhi * term1 * term2 * term3
}

/// How much more beam irradiance the surface gets than level ground does.
fn beam_ratio(surface_tilt: f64, surface_azimuth: f64, solar_zenith: f64, solar_azimuth: f64) -> f64 {
    let cos_tt = maximum(aoi_projection(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth), 0.0);
    cos_tt / maximum(cosd(solar_zenith), MIN_COS_ZENITH)
}

/// Diffuse irradiance from the sky by the model of Hay and Davies.
pub fn haydavies(
    surface_tilt: f64,
    surface_azimuth: f64,
    dhi: f64,
    dni: f64,
    dni_extra: f64,
    solar_zenith: f64,
    solar_azimuth: f64,
) -> f64 {
    let rb = beam_ratio(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth);
    let anisotropy = dni / dni_extra;
    let sky_view = 0.5 * (1.0 + cosd(surface_tilt));
    let from_sky = maximum(dhi * (1.0 - anisotropy) * sky_view, 0.0);
    let around_sun = maximum(dhi * (anisotropy * rb), 0.0);
    from_sky + around_sun
}

/// Diffuse irradiance from the sky by Reindl's model.
pub fn reindl(
    surface_tilt: f64,
    surface_azimuth: f64,
    dhi: f64,
    dni: f64,
    ghi: f64,
    dni_extra: f64,
    solar_zenith: f64,
    solar_azimuth: f64,
) -> f64 {
    let rb = beam_ratio(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth);
    let anisotropy = dni / dni_extra;
    let horizontal_beam = maximum(dni * cosd(solar_zenith), 0.0);
    let sky_view = (1.0 + cosd(surface_tilt)) / 2.0;
    let beam_share = if ghi == 0.0 { 0.0 } else { horizontal_beam / ghi };
    let horizon = beam_share.sqrt() * cube(sind(surface_tilt / 2.0));
    let term1 = (1.0 - anisotropy) * sky_view;
    let term2 = anisotropy * rb;
    let term3 = term1 * horizon;
    dhi * (term1 + term2 + term3)
}

/// The parts of the irradiance on a surface ("plane of array").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoaComponents {
    pub poa_global: f64,
    pub poa_direct: f64,
    pub poa_diffuse: f64,
    pub poa_sky_diffuse: f64,
    pub poa_ground_diffuse: f64,
}

/// Adds the parts up. `aoi` is the angle of incidence in degrees.
pub fn poa_components(aoi: f64, dni: f64, poa_sky_diffuse: f64, poa_ground_diffuse: f64) -> PoaComponents {
    let poa_direct = maximum(dni * cosd(aoi), 0.0);
    let poa_diffuse = poa_sky_diffuse + poa_ground_diffuse;
    PoaComponents {
        poa_global: poa_direct + poa_diffuse,
        poa_direct,
        poa_diffuse,
        poa_sky_diffuse,
        poa_ground_diffuse,
    }
}

/// Which model gives the diffuse irradiance from the sky. The last two need
/// the irradiance at the top of the atmosphere, from [`get_extra_radiation`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SkyModel {
    Isotropic,
    Klucher,
    HayDavies { dni_extra: f64 },
    Reindl { dni_extra: f64 },
}

/// Irradiance on a tilted surface and its parts.
pub fn get_total_irradiance(
    surface_tilt: f64,
    surface_azimuth: f64,
    solar_zenith: f64,
    solar_azimuth: f64,
    dni: f64,
    ghi: f64,
    dhi: f64,
    albedo: f64,
    model: SkyModel,
) -> PoaComponents {
    let sky = match model {
        SkyModel::Isotropic => isotropic(surface_tilt, dhi),
        SkyModel::Klucher => klucher(surface_tilt, surface_azimuth, dhi, ghi, solar_zenith, solar_azimuth),
        SkyModel::HayDavies { dni_extra } => {
            haydavies(surface_tilt, surface_azimuth, dhi, dni, dni_extra, solar_zenith, solar_azimuth)
        }
        SkyModel::Reindl { dni_extra } => {
            reindl(surface_tilt, surface_azimuth, dhi, dni, ghi, dni_extra, solar_zenith, solar_azimuth)
        }
    };
    let ground = get_ground_diffuse(surface_tilt, ghi, albedo);
    let angle = aoi(surface_tilt, surface_azimuth, solar_zenith, solar_azimuth);
    poa_components(angle, dni, sky, ground)
}
