use crate::color::{InkConfig, InkCurve};
use crate::dither::Diffuser;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFormat {
    Rgb8,
    Gray8,
}

/// A halftoned line. Each element is an ink drop level 0..levels-1.
pub struct PlaneLine<'a> {
    pub c: &'a [u8],
    pub m: &'a [u8],
    pub y: &'a [u8],
    pub k: &'a [u8],
}

pub trait ColorPipeline {
    fn process_line(&mut self, input: &[u8]) -> PlaneLine<'_>;
    fn reset_page(&mut self);
}

pub struct SimplePipeline {
    width: usize,
    format: InputFormat,
    curve: InkCurve,
    /// Order: C, M, Y, K.
    diff: [Diffuser; 4],
    ink: [Vec<u8>; 4],
    zero: Vec<u8>,
}

impl SimplePipeline {
    pub fn new(width: usize, format: InputFormat, levels: u8, ink: InkConfig) -> Self {
        Self {
            width,
            format,
            curve: InkCurve::new(ink),
            diff: std::array::from_fn(|_| Diffuser::new(width, levels)),
            ink: std::array::from_fn(|_| vec![0; width]),
            zero: vec![0; width],
        }
    }
}

impl ColorPipeline for SimplePipeline {
    fn process_line(&mut self, input: &[u8]) -> PlaneLine<'_> {
        match self.format {
            InputFormat::Rgb8 => {
                assert_eq!(input.len(), self.width * 3, "wrong RGB line length");
                for (x, px) in input.as_chunks::<3>().0.iter().enumerate() {
                    let cmyk = self.curve.rgb_to_cmyk(px[0], px[1], px[2]);
                    for (plane, v) in self.ink.iter_mut().zip(cmyk) {
                        plane[x] = v;
                    }
                }
                for (d, ink) in self.diff.iter_mut().zip(&self.ink) {
                    d.process(ink);
                }
                PlaneLine {
                    c: self.diff[0].output(),
                    m: self.diff[1].output(),
                    y: self.diff[2].output(),
                    k: self.diff[3].output(),
                }
            }
            InputFormat::Gray8 => {
                assert_eq!(input.len(), self.width, "wrong Gray line length");
                for (k, &g) in self.ink[3].iter_mut().zip(input) {
                    *k = self.curve.apply(255 - g);
                }
                self.diff[3].process(&self.ink[3]);
                PlaneLine {
                    c: &self.zero,
                    m: &self.zero,
                    y: &self.zero,
                    k: self.diff[3].output(),
                }
            }
        }
    }

    fn reset_page(&mut self) {
        for d in &mut self.diff {
            d.reset();
        }
    }
}
