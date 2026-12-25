//! Solar energy functions, ported from pvlib-python.
//!
//! These files are Rattle's Rust dialect (`.rs`), so `rustc` builds them too.
//! Names, units and argument order are pvlib's: angles are in degrees and
//! irradiance is in W/m². A NaN that goes in comes out, as in pvlib.

pub mod irradiance;
