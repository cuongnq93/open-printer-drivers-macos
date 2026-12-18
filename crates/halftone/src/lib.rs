//! Chuyển dòng RGB/Gray 8-bit thành các plane mực CMYK đã halftone.
#![forbid(unsafe_code)]

pub mod color;
pub mod dither;
mod pipeline;

pub use pipeline::{ColorPipeline, InputFormat, PlaneLine, SimplePipeline};
