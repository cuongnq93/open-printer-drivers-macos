//! Converts 8-bit RGB/Gray lines into halftoned CMYK ink planes.
#![forbid(unsafe_code)]

pub mod color;
pub mod dither;
mod pipeline;

pub use pipeline::{ColorPipeline, InputFormat, PlaneLine, SimplePipeline};
