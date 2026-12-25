use anyhow::{Context, Result, ensure};

use crate::language::{Function, Op, Operand};

type Color = [u8; 3];

pub struct Image {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Color>,
    scale: usize,
    padding: usize,
}

impl Image {
    pub fn new(width: usize, height: u8, scale: u8, padding: u8, paper: Color) -> Result<Self> {
        ensure!(height > 0 && scale > 0, "height and scale must be positive");
        let scale = usize::from(scale);
        let padding = usize::from(padding) * scale;
        // PNG requires a nonzero width, even for an empty run without padding.
        let width = (width * scale + 2 * padding).max(1);
        let height = usize::from(height) * scale + 2 * padding;
        ensure!(width <= 16_777_216 / height, "image exceeds 16 megapixels");
        Ok(Self {
            width,
            height,
            pixels: vec![paper; width * height],
            scale,
            padding,
        })
    }

    pub fn draw(
        &mut self,
        x: usize,
        function: &Function,
        args: &[u16],
        palette: &[Color],
    ) -> Result<()> {
        let left = self.padding + x * self.scale;
        let width = function.width * self.scale;
        let scale = self.scale as f32;
        let px = |value: Operand| f32::from(value.get(args)) * scale;
        let mut ink = palette[1];
        for &op in &function.code {
            match op {
                Op::Ink(c) => {
                    let index = usize::from(c.get(args));
                    ink = *palette
                        .get(index)
                        .with_context(|| format!("no palette color {index}"))?;
                }
                Op::Rect(values) => {
                    let [a, b, w, h] = values.map(px);
                    self.paint(left, width, ink, |x, y| {
                        (a - x).max(x - (a + w)).max(b - y).max(y - (b + h))
                    });
                }
                Op::Circle(values) => {
                    let [a, b, radius] = values.map(px);
                    self.paint(left, width, ink, |x, y| (x - a).hypot(y - b) - radius);
                }
                Op::Line(values) => {
                    let [a, b, u, v, weight] = values.map(px);
                    if weight == 0.0 {
                        continue;
                    }
                    let (dx, dy) = (u - a, v - b);
                    // Project onto the segment. Coincident endpoints make a round dot.
                    let length_sq = (dx * dx + dy * dy).max(1.0);
                    self.paint(left, width, ink, |x, y| {
                        let t = (((x - a) * dx + (y - b) * dy) / length_sq).clamp(0.0, 1.0);
                        (x - a - t * dx).hypot(y - b - t * dy) - weight / 2.0
                    });
                }
            }
        }
        Ok(())
    }

    fn paint(&mut self, left: usize, width: usize, ink: Color, distance: impl Fn(f32, f32) -> f32) {
        for y in self.padding..self.height - self.padding {
            let start = y * self.width + left;
            let row = &mut self.pixels[start..start + width];
            for (x, pixel) in row.iter_mut().enumerate() {
                // Sample at pixel centers and blend across a one-pixel boundary.
                let coverage = 0.5 - distance(x as f32 + 0.5, (y - self.padding) as f32 + 0.5);
                if coverage >= 1.0 {
                    *pixel = ink;
                } else if coverage > 0.0 {
                    for (dst, src) in pixel.iter_mut().zip(ink) {
                        let old = f32::from(*dst);
                        *dst = (old + coverage * (f32::from(src) - old)).round() as u8;
                    }
                }
            }
        }
    }
}
