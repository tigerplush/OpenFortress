//! Noise configuration and normalisation.
//!
//! The flow through this file is:
//!
//! ```text
//! NoiseConfiguration      plain data, editable in egui, saveable
//!         │ build(world_seed, world_size)
//!         ▼
//! BuiltNoise              the actual noise functions, built ONCE
//!         │ measured on a fixed statistics grid
//!         ▼
//! QuantileTable           ~256 numbers describing the value distribution
//!         │
//!         ▼
//! NormalizedNoise         world position (meters) -> value in 0..1, evenly distributed
//! ```
//!
//! Only the configuration and the quantile table ever need to be stored.
//! Every value at every resolution (preview, world map, chunks) is computed on demand.

use bevy::{math::DVec2, reflect::Reflect};
use noise::{Fbm, MultiFractal, NoiseFn, OpenSimplex};

/// A boxed noise function. Boxing lets every layer have a different concrete type.
type BoxedNoise = Box<dyn NoiseFn<f64, 2> + Send + Sync>;

/// Size of the grid used to measure the value distribution.
///
/// This is deliberately a constant and NOT the preview size: if it depended on the
/// preview size, the sea level would shift slightly every time the preview is resized,
/// and the generated world would no longer match the preview.
const STATISTICS_GRID: (usize, usize) = (256, 128);

/// How many breakpoints the quantile table keeps.
const QUANTILE_COUNT: usize = 256;

// ---------------------------------------------------------------------------
// 1. Configuration: plain data
// ---------------------------------------------------------------------------

#[derive(Reflect)]
pub struct OpenSimplexConfiguration {
    /// Offset added to the world seed, so that layers don't produce identical patterns.
    pub seed: u32,
}

#[derive(Reflect)]
pub enum FbmType {
    OpenSimplex,
}

#[derive(Reflect)]
pub struct FbmConfiguration {
    /// Offset added to the world seed, so that layers don't produce identical patterns.
    pub seed: u32,
    pub fmb_type: FbmType,
    pub octaves: usize,
    pub frequency: f64,
    pub lacunarity: f64,
    pub persistence: f64,
}

impl FbmConfiguration {
    fn build(&self, world_seed: u32) -> BoxedNoise {
        let seed = world_seed.wrapping_add(self.seed);
        match self.fmb_type {
            FbmType::OpenSimplex => Box::new(
                Fbm::<OpenSimplex>::new(seed)
                    .set_frequency(self.frequency)
                    .set_lacunarity(self.lacunarity)
                    .set_octaves(self.octaves)
                    .set_persistence(self.persistence),
            ),
        }
    }
}

#[derive(Reflect)]
pub enum NoiseLayer {
    OpenSimplex(OpenSimplexConfiguration),
    Fbm(FbmConfiguration),
}

impl NoiseLayer {
    /// Builds the actual noise function. This is the expensive part
    /// (permutation tables, one source per octave), so it must happen once,
    /// never per sampled point.
    fn build(&self, world_seed: u32) -> BoxedNoise {
        match self {
            NoiseLayer::OpenSimplex(config) => {
                Box::new(OpenSimplex::new(world_seed.wrapping_add(config.seed)))
            }
            NoiseLayer::Fbm(config) => config.build(world_seed),
        }
    }

    pub fn open_simplex(seed_offset: u32) -> Self {
        NoiseLayer::OpenSimplex(OpenSimplexConfiguration { seed: seed_offset })
    }

    pub fn fbm(seed_offset: u32, octaves: usize) -> Self {
        NoiseLayer::Fbm(FbmConfiguration {
            seed: seed_offset,
            fmb_type: FbmType::OpenSimplex,
            octaves,
            frequency: 1.0,
            lacunarity: 2.0,
            persistence: 0.5,
        })
    }
}

/// A noise configuration is one distinct map that random values can be sampled from.
/// It may consist of different layers that are added with a weight.
#[derive(Reflect)]
pub struct NoiseConfiguration {
    /// Roughly how large one "blob" of this noise is, in meters.
    /// World positions are divided by this before they are fed into the noise,
    /// so the result is independent of any image or grid resolution.
    pub feature_size: f64,
    pub layers: Vec<(f64, NoiseLayer)>,
}

impl NoiseConfiguration {
    pub fn empty(feature_size: f64) -> Self {
        NoiseConfiguration {
            feature_size,
            layers: Vec::new(),
        }
    }

    pub fn with_layer(mut self, weight: f64, layer: NoiseLayer) -> Self {
        self.layers.push((weight, layer));
        self
    }

    /// Turns the configuration into something that can be sampled:
    /// builds every noise function once, then measures its value distribution.
    pub fn build(&self, world_seed: u32, world_size: DVec2) -> NormalizedNoise {
        let noise = BuiltNoise {
            feature_size: self.feature_size,
            layers: self
                .layers
                .iter()
                .map(|(weight, layer)| (*weight, layer.build(world_seed)))
                .collect(),
        };
        let quantiles = QuantileTable::measure(&noise, world_size);
        NormalizedNoise { noise, quantiles }
    }
}

impl Default for NoiseConfiguration {
    fn default() -> Self {
        // A single smooth layer with blobs about a tenth of Earth's circumference.
        NoiseConfiguration::empty(4_000_000.0).with_layer(1.0, NoiseLayer::fbm(0, 6))
    }
}

// ---------------------------------------------------------------------------
// 2. BuiltNoise: the noise functions, built once
// ---------------------------------------------------------------------------

pub struct BuiltNoise {
    feature_size: f64,
    layers: Vec<(f64, BoxedNoise)>,
}

impl BuiltNoise {
    /// The raw, weighted sum of all layers at a world position (in meters).
    ///
    /// The range of this value depends on the noise types, octaves and weights,
    /// and most values sit near 0. That is why nothing outside this file should
    /// use it directly; use [`NormalizedNoise::sample`] instead.
    pub fn raw(&self, world_position: DVec2) -> f64 {
        let p = world_position / self.feature_size;
        self.layers
            .iter()
            .map(|(weight, noise)| weight * noise.get([p.x, p.y]))
            .sum()
    }
}

// ---------------------------------------------------------------------------
// 3. QuantileTable: a few numbers that describe the distribution
// ---------------------------------------------------------------------------

/// Stores evenly spaced values from the sorted samples.
///
/// Example with 5 breakpoints: if the sorted samples were
/// `[-0.6, -0.2, 0.0, 0.1, 0.5]`, then
/// * 0%   of all values are below -0.6
/// * 25%  of all values are below -0.2
/// * 50%  of all values are below  0.0
/// * 75%  of all values are below  0.1
/// * 100% of all values are below  0.5
///
/// To normalise a value we look up where it falls between two breakpoints.
/// A raw value of 0.05 sits halfway between 0.0 (50%) and 0.1 (75%), so it
/// becomes 0.625: "62.5% of the world is lower than this point".
pub struct QuantileTable {
    breakpoints: Vec<f64>,
}

impl QuantileTable {
    /// Samples the noise on a fixed grid covering the whole world
    /// and keeps [`QUANTILE_COUNT`] evenly spaced values of the sorted result.
    fn measure(noise: &BuiltNoise, world_size: DVec2) -> Self {
        let (grid_w, grid_h) = STATISTICS_GRID;
        let cell = world_size / DVec2::new(grid_w as f64, grid_h as f64);
        // The world is centred on (0, 0): the equator runs along y = 0.
        let origin = -world_size / 2.0;

        let mut samples = Vec::with_capacity(grid_w * grid_h);
        for y in 0..grid_h {
            for x in 0..grid_w {
                // Sample the centre of each grid cell.
                let position = origin + (DVec2::new(x as f64, y as f64) + 0.5) * cell;
                samples.push(noise.raw(position));
            }
        }
        // These 32k samples are thrown away after this function: only the breakpoints stay.
        samples.sort_by(f64::total_cmp);

        let last = samples.len() - 1;
        let breakpoints = (0..QUANTILE_COUNT)
            .map(|i| samples[i * last / (QUANTILE_COUNT - 1)])
            .collect();
        QuantileTable { breakpoints }
    }

    /// Maps a raw value to 0..1, where the result is the fraction of the world
    /// that is lower than this value.
    fn normalize(&self, raw: f64) -> f64 {
        let b = &self.breakpoints;
        // Index of the first breakpoint that is >= raw.
        let i = b.partition_point(|&v| v < raw);

        // Outside the measured range (full resolution will find a few
        // values the statistics grid never saw): clamp.
        if i == 0 {
            return 0.0;
        }
        if i == b.len() {
            return 1.0;
        }

        // raw lies between b[i - 1] and b[i]: interpolate between the two.
        let (low, high) = (b[i - 1], b[i]);
        let t = if high > low {
            (raw - low) / (high - low)
        } else {
            0.0
        };
        ((i - 1) as f64 + t) / (b.len() - 1) as f64
    }
}

// ---------------------------------------------------------------------------
// 4. NormalizedNoise: what the rest of the world generation uses
// ---------------------------------------------------------------------------

pub struct NormalizedNoise {
    noise: BuiltNoise,
    quantiles: QuantileTable,
}

impl NormalizedNoise {
    /// A value in 0..1 at a world position (in meters), evenly distributed:
    /// about 30% of the world is below 0.3, whatever noise is underneath.
    ///
    /// That makes thresholds trivial. For elevation with 29.2% land cover:
    /// `is_land = sample(p) > 1.0 - 0.292`.
    pub fn sample(&self, world_position: DVec2) -> f64 {
        self.quantiles.normalize(self.noise.raw(world_position))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORLD: DVec2 = DVec2::new(40_075_017.0, 20_003_931.0);

    /// Measures which fraction of the world is above `threshold`,
    /// sampled at a resolution different from the statistics grid.
    fn fraction_above(noise: &NormalizedNoise, threshold: f64) -> f64 {
        let (w, h) = (400, 200);
        let mut above = 0;
        for y in 0..h {
            for x in 0..w {
                let p = -WORLD / 2.0
                    + (DVec2::new(x as f64, y as f64) + 0.5) * WORLD
                        / DVec2::new(w as f64, h as f64);
                if noise.sample(p) > threshold {
                    above += 1;
                }
            }
        }
        above as f64 / (w * h) as f64
    }

    #[test]
    fn land_cover_is_correct_for_any_noise_type() {
        let land_cover = 0.292;
        let configurations = [
            NoiseConfiguration::empty(4_000_000.0).with_layer(1.0, NoiseLayer::open_simplex(0)),
            NoiseConfiguration::empty(4_000_000.0).with_layer(1.0, NoiseLayer::fbm(0, 8)),
            NoiseConfiguration::empty(2_000_000.0)
                .with_layer(1.0, NoiseLayer::fbm(0, 4))
                .with_layer(0.3, NoiseLayer::open_simplex(1)),
        ];

        for configuration in configurations {
            let noise = configuration.build(42, WORLD);
            let land = fraction_above(&noise, 1.0 - land_cover);
            // Close to 29.2%, even though each configuration has a completely
            // different raw value range.
            assert!((land - land_cover).abs() < 0.02, "land was {land}");
        }
    }

    #[test]
    fn normalize_interpolates_between_breakpoints() {
        let table = QuantileTable {
            breakpoints: vec![-0.6, -0.2, 0.0, 0.1, 0.5],
        };
        assert_eq!(table.normalize(-1.0), 0.0);
        assert_eq!(table.normalize(0.0), 0.5);
        assert_eq!(table.normalize(0.05), 0.625);
        assert_eq!(table.normalize(1.0), 1.0);
    }
}
