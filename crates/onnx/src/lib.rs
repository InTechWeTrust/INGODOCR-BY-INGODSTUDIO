// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! ONNX Runtime (Microsoft, MIT) through the ort crate, linked into the app: no Python. Every model INGODOCR runs
//! opens here. Ported from INGODVDO's `crates/onnx` (INGODVDO 1.7.0, commit 43e1f89); the GPU device is new.

use anyhow::{Result, bail};
pub use ort;
use ort::{
    environment::Environment,
    session::{Session, builder::GraphOptimizationLevel},
    value::Tensor,
};
use std::{path::Path, sync::Mutex, sync::OnceLock};

/// Where a model runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Device {
    #[default]
    Cpu,
    /// DirectML on the default GPU (only in builds with the `directml` feature).
    Gpu,
}

impl Device {
    pub fn name(self) -> &'static str {
        match self {
            Device::Cpu => "cpu",
            Device::Gpu => "gpu-directml",
        }
    }
}

/// True when this build can run models on the GPU.
pub fn gpu_built() -> bool {
    cfg!(feature = "directml")
}

fn environment() -> Result<&'static Environment> {
    static ENVIRONMENT: OnceLock<Environment> = OnceLock::new();
    if let Some(environment) = ENVIRONMENT.get() {
        return Ok(environment);
    }
    let built = ort::init().with_name("ingodocr").with_telemetry(false).build()?;
    Ok(ENVIRONMENT.get_or_init(|| built))
}

/// Options for one session.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub threads: usize,
    pub device: Device,
    /// No memory arena and no memory patterns: every page size is a new input shape, and cached patterns grow
    /// without bound otherwise (OpenThai's `runtime.ort_low_memory`). Output is identical.
    pub low_memory: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self { threads: 1, device: Device::Cpu, low_memory: true }
    }
}

/// A session on `file`.
pub fn session(file: &Path, options: Options) -> Result<Session> {
    if options.device == Device::Gpu && !gpu_built() {
        bail!("this build of INGODOCR has no GPU support");
    }
    let build = || -> ort::Result<Session> {
        #[allow(unused_mut)]
        let mut builder = Session::builder(environment().map_err(|error| ort::Error::new(error.to_string()))?)?
            .with_optimization_level(GraphOptimizationLevel::Level3)?
            .with_intra_threads(options.threads.max(1))?
            .with_inter_threads(1)?
            .with_config_entry("session.intra_op.allow_spinning", "0")?
            .with_memory_pattern(!options.low_memory)?;
        #[cfg(feature = "directml")]
        let mut builder = if options.device == Device::Gpu {
            builder.with_execution_providers([ort::ep::DirectML::default().build()])?
        } else {
            builder
        };
        builder.commit_from_file(file)
    };
    Ok(build()?)
}

/// Threads for one model: the machine's cores, at most `most`.
pub fn threads(most: usize) -> usize {
    std::thread::available_parallelism().map_or(4, |count| count.get()).clamp(1, most.max(1))
}

/// A session shared between threads, with a run helper for one float input and one float output.
pub struct Model {
    session: Mutex<Session>,
    pub device: Device,
}

impl Model {
    pub fn open(file: &Path, options: Options) -> Result<Self> {
        Ok(Self { session: Mutex::new(session(file, options)?), device: options.device })
    }

    /// Runs the model on one f32 tensor; returns the first output's shape and values.
    pub fn run(&self, shape: &[usize], data: Vec<f32>) -> Result<(Vec<usize>, Vec<f32>)> {
        let input = Tensor::from_array((shape.to_vec(), data))?;
        let mut session = self.session.lock().map_err(|_| anyhow::anyhow!("model lock poisoned"))?;
        let outputs = session.run(ort::inputs![input])?;
        let (out_shape, values) = outputs[0].try_extract_tensor::<f32>()?;
        Ok((out_shape.iter().map(|&d| d.max(0) as usize).collect(), values.to_vec()))
    }
}
