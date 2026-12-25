# pvlib-rattle

Solar energy functions from [pvlib-python](https://github.com/pvlib/pvlib-python), ported to [Rattle](https://github.com/rattle-foundation/rattle). This is an early start, and not affiliated with either project.

```rust
use pvlib_rattle::irradiance::{get_total_irradiance, SkyModel, ALBEDO};

// tilt, surface azimuth, zenith, solar azimuth, dni, ghi, dhi, albedo, model
let poa = get_total_irradiance(30.0, 180.0, 40.0, 160.0, 800.0, 700.0, 100.0, ALBEDO, SkyModel::Isotropic);
// poa.poa_global is about 877.36 W/m²
```

```rust
use pvlib_rattle::solarposition::ephemeris;

// UTC year, day of the year, hours, latitude, longitude, pressure (Pa), temperature (°C)
let sun = ephemeris(2026.0, 172.0, 19.0, 40.0, -105.0, 101325.0, 12.0);
// sun.apparent_zenith is about 16.56 degrees
```

Names and units are pvlib's, and argument order too, except that times are plain numbers. Functions take one `f64` at a time, not arrays.

## What is ported

| Function | Notes |
|---|---|
| `irradiance::get_extra_radiation` | Spencer's method, from the day of the year |
| `irradiance::aoi_projection`, `aoi`, `beam_component` | |
| `irradiance::get_ground_diffuse` | takes an albedo, not a surface type |
| `irradiance::isotropic`, `klucher`, `haydavies`, `reindl`, `perez` | sky diffuse models. `perez` has the 1990 coefficients, pvlib's default |
| `irradiance::poa_components`, `get_sky_diffuse`, `get_total_irradiance` | with any of the five models |
| `atmosphere::get_relative_airmass` | Kasten and Young, 1989, pvlib's default |
| `solarposition::ephemeris` | pvlib's method of that name, not its default, NREL's more exact SPA |

Not yet: SPA, clear sky and decomposition (Erbs, DISC).

NaN and infinity come out where pvlib gives them. For example, `klucher` is infinite when `ghi` is 0 and `dhi` is not.

`ephemeris` solves Kepler's equation in at most eight steps, so that it always ends. pvlib repeats until the answer moves by 0.0001° or less, which took four steps at most for the years 1000 to 3000.

## What is proved

`cargo-rattle prove` proves these for every input, NaN and infinity included:

- **The exact result.** Every function's contract says which float comes out, down to the last bit, as a formula in [`specs/`](specs). Only the bits inside a NaN are left open. Code that rounds in another order, or has a wrong digit in a coefficient, doesn't meet its contract.
- **Direct irradiance is never negative**: `beam_component` and `poa_direct`. Neither is the result of `perez`. They can be NaN if an input is NaN or infinite.
- **`aoi_projection` is between -1 and 1**, or NaN.
- **Every function returns.** None panics or runs forever, and there is no undefined behavior.

What it doesn't prove:

- That `specs/` says what pvlib does. The formulas were copied by hand, so read them. The comparison below tests them.
- That the models describe the real sky.

It also rests on Rattle's checker and on its standard library's proofs, for example for `cos`.

## What is tested

`check/` compares every function with pvlib 0.16.2, some through the ones that call them: 7,980 values in all, to within 1e-9 (1e-8 for the sun's position, 1e-5° for `aoi`). The cases include night, sunrise, the poles, a sun behind the panel and missing data. CI does this with Rattle 0.1.0-preview.3 and with `rustc`.

## Run it

With `rustc` and Python, on any system. This leaves out the contracts and compares the numbers only:

```sh
./test.sh
```

With Rattle, on x86-64 Linux:

```sh
cargo-rattle run
cargo-rattle prove
```

To make the reference values again:

```sh
uv run --no-project --python 3.12 --with pvlib==0.16.2 python tools/make_reference.py
```

## License

BSD-3-Clause, as pvlib-python, whose code this is ported from. See [LICENSE](LICENSE).
