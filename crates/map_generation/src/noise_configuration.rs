use std::ops::Range;

use bevy::reflect::Reflect;
use noise::{Fbm, MultiFractal, NoiseFn, OpenSimplex};

#[derive(Reflect)]
pub struct OpenSimplexConfiguration {
    pub seed: u32,
}

#[derive(Reflect)]
pub enum FbmType {
    OpenSimplex,
}

#[derive(Reflect)]
pub struct FbmConfiguration {
    pub seed: u32,
    pub fmb_type: FbmType,
    pub octaves: usize,
    pub frequency: f64,
    pub lacunarity: f64,
    pub persistence: f64,
}

impl FbmConfiguration {
    fn sample(&self) -> Box<dyn NoiseFn<f64, 2> + Send + Sync> {
        match self.fmb_type {
            FbmType::OpenSimplex => Box::new(
                Fbm::<OpenSimplex>::new(self.seed)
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
    fn sample(&self) -> Box<dyn NoiseFn<f64, 2> + Send + Sync> {
        match self {
            NoiseLayer::OpenSimplex(config) => Box::new(OpenSimplex::new(config.seed)),
            NoiseLayer::Fbm(config) => config.sample(),
        }
    }

    fn default_open_simplex() -> Self {
        NoiseLayer::OpenSimplex(OpenSimplexConfiguration { seed: 0 })
    }
}

/// A noise configuration is one distinct map that random values can be sampled from.
/// It may consist of different Layers that are added.
#[derive(Reflect)]
pub struct NoiseConfiguration {
    pub layers: Vec<(f64, NoiseLayer)>,
}

impl NoiseConfiguration {
    fn empty() -> Self {
        NoiseConfiguration {
            layers: Vec::new(),
        }
    }

    fn with_layer(mut self, weight: f64, layer: NoiseLayer) -> Self {
        self.layers.push((weight, layer));
        self
    }
}

impl Default for NoiseConfiguration {
    fn default() -> Self {
        NoiseConfiguration::empty()
    }
}
