"""Writes check/src/reference.rs: inputs, and what pvlib-python gives for them.

    uv run --no-project --python 3.12 --with pvlib==0.16.2 python tools/make_reference.py
"""
import math
import random
from pathlib import Path

import numpy as np
import pvlib
from pvlib import irradiance as irr

NAN = float("nan")
MODELS = ("isotropic", "klucher", "haydavies", "reindl")
# tilt, surface azimuth, zenith, solar azimuth, dni, ghi, dhi, albedo, day of year
EDGES = [
    (30, 180, 40, 160, 800, 700, 100, 0.25, 172),
    (0, 180, 0, 180, 1000, 1000, 0, 0.25, 1),  # flat, sun overhead
    (90, 0, 60, 180, 800, 500, 100, 0.2, 80),  # sun behind a wall
    (30, 180, 95, 270, 0, 0, 0, 0.25, 355),  # night: 0 / 0
    (30, 180, 90, 90, 50, 0, 10, 0.25, 266),  # horizon, no ghi
    (30, 180, 89.9, 100, 200, 20, 15, 0.25, 300),  # below pvlib's least cosine
    (180, 180, 180, 0, 500, 300, 100, 1, 365),  # facing down
    (45, 180, 45, 180, 900, 800, 90, 0, 366),  # aoi 0
    (NAN, 180, 40, 160, 800, 700, 100, 0.25, 100),
    (30, 180, NAN, 160, 800, 700, 100, 0.25, 100),
    (30, 180, 40, 160, NAN, 700, 100, 0.25, 100),
    (30, 180, 40, 160, 800, NAN, 100, 0.25, 100),
    (30, 180, 40, 160, 800, 700, NAN, 0.25, 100),
    (30, 180, 40, 160, 800, 700, 100, NAN, NAN),
]


def expected(case):
    tilt, azimuth, zenith, sun, dni, ghi, dhi, albedo, day = (np.float64(x) for x in case)
    extra = irr.get_extra_radiation(day)
    row = [
        extra,
        irr.aoi_projection(tilt, azimuth, zenith, sun),
        irr.aoi(tilt, azimuth, zenith, sun),
        irr.beam_component(tilt, azimuth, zenith, sun, dni),
    ]
    for model in MODELS:
        got = irr.get_total_irradiance(
            tilt, azimuth, zenith, sun, dni, ghi, dhi, dni_extra=extra, albedo=albedo, model=model
        )
        row += [got[k] for k in ("poa_global", "poa_direct", "poa_diffuse", "poa_sky_diffuse", "poa_ground_diffuse")]
    return row


def number(x):
    if math.isnan(x):
        return "f64::NAN"
    if math.isinf(x):
        return "f64::INFINITY" if x > 0 else "f64::NEG_INFINITY"
    return repr(float(x))


def literal(row):
    return "[" + ", ".join(number(x) for x in row) + "]"


def main():
    rng = random.Random(1)
    cases = list(EDGES)
    for _ in range(200):
        cases.append((
            round(rng.uniform(0, 90), 3), round(rng.uniform(0, 360), 3), round(rng.uniform(0, 100), 3),
            round(rng.uniform(0, 360), 3), round(rng.uniform(0, 1000), 2), round(rng.uniform(0, 1100), 2),
            round(rng.uniform(0, 500), 2), round(rng.uniform(0, 1), 3), rng.randint(1, 366),
        ))
    rows = [expected(c) for c in cases]
    text = [
        f"//! Made by tools/make_reference.py with pvlib {pvlib.__version__}. Do not edit.",
        "",
        "/// tilt, surface azimuth, zenith, solar azimuth, dni, ghi, dhi, albedo, day of year",
        f"pub const INPUTS: [[f64; 9]; {len(cases)}] = [",
        *(f"    {literal(c)}," for c in cases),
        "];",
        "",
        "/// extra radiation, aoi projection, aoi, beam, then global, direct, diffuse, sky and",
        "/// ground for each of isotropic, klucher, haydavies and reindl",
        f"pub const EXPECTED: [[f64; {len(rows[0])}]; {len(rows)}] = [",
        *(f"    {literal(r)}," for r in rows),
        "];",
    ]
    path = Path(__file__).resolve().parent.parent / "check" / "src" / "reference.rs"
    path.write_text("\n".join(text) + "\n")
    print(f"wrote {len(cases)} cases")


main()
