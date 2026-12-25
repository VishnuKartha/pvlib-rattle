# pvlib-rattle

Solar energy functions from [pvlib-python](https://github.com/pvlib/pvlib-python), ported to [Rattle](https://github.com/rattle-foundation/rattle). This is an early start, and not affiliated with either project.

```rust
use pvlib_rattle::irradiance::{get_total_irradiance, SkyModel, ALBEDO};

// tilt, surface azimuth, zenith, solar azimuth, dni, ghi, dhi, albedo, model
let poa = get_total_irradiance(30.0, 180.0, 40.0, 160.0, 800.0, 700.0, 100.0, ALBEDO, SkyModel::Isotropic);
// poa.poa_global is about 877.36 W/m²
```

Names, units and argument order are pvlib's. Functions take one `f64` at a time, not arrays.

## What is ported

| Function | Notes |
|---|---|
| `get_extra_radiation` | Spencer's method, from the day of the year |
| `aoi_projection`, `aoi`, `beam_component` | |
| `get_ground_diffuse` | takes an albedo, not a surface type |
| `isotropic`, `klucher`, `haydavies`, `reindl` | sky diffuse models |
| `poa_components`, `get_total_irradiance` | with the four models above |

Not yet: Perez, airmass, clear sky, decomposition (Erbs, DISC) and solar position.

NaN and infinity come out where pvlib gives them. For example, `klucher` is infinite when `ghi` is 0 and `dhi` is not.

## What is checked

- `check/` compares every function with pvlib 0.16.2 on 214 cases, among them night, a sun behind the panel and missing data.
- CI builds and runs that comparison with Rattle 0.1.0-preview.3 and with `rustc`.
- `cargo-rattle prove` proves that the code has no undefined behavior. No function has a contract yet, so nothing is proved about the numbers.

## Run it

With `rustc` alone, on any system:

```sh
./test.sh
```

With Rattle, on x86-64 Linux:

```sh
cargo-rattle run
```

To make the reference values again:

```sh
uv run --no-project --python 3.12 --with pvlib==0.16.2 python tools/make_reference.py
```

## License

BSD-3-Clause, as pvlib-python, whose code this is ported from. See [LICENSE](LICENSE).
