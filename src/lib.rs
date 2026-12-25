mod language;
mod raster;
#[cfg(test)]
mod tests;

use std::fs::{self, File};
use std::path::Path;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use language::Definition;
use raster::Image;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    height: u8,
    scale: u8,
    #[serde(default)]
    padding: u8,
    palette: Vec<u32>,
    functions: Vec<Definition>,
    text: Vec<Vec<u16>>,
}

/// Compile a self-contained document and draw its character calls to an RGB PNG.
pub fn draw_to_png(input: impl AsRef<Path>, output: impl AsRef<Path>) -> Result<()> {
    let (input, output) = (input.as_ref(), output.as_ref());
    ensure!(input != output, "input and output must be different files");
    let source =
        fs::read_to_string(input).with_context(|| format!("reading {}", input.display()))?;
    let doc = toml::from_str(&source).with_context(|| format!("parsing {}", input.display()))?;
    let image = render(&doc).with_context(|| format!("rendering {}", input.display()))?;

    let file = File::create(output).with_context(|| format!("creating {}", output.display()))?;
    let mut encoder = png::Encoder::new(file, image.width as u32, image.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(image.pixels.as_flattened())?;
    writer.finish()?;
    Ok(())
}

fn render(doc: &Document) -> Result<Image> {
    ensure!(doc.text.len() <= 256, "text exceeds 256 characters");
    ensure!(doc.palette.len() >= 2, "palette needs paper and ink colors");
    let mut palette = Vec::new();
    for &color in &doc.palette {
        let [hi, r, g, b] = color.to_be_bytes();
        ensure!(hi == 0, "palette colors must fit in 0xRRGGBB");
        palette.push([r, g, b]);
    }

    let functions = doc
        .functions
        .iter()
        .enumerate()
        .map(|(i, def)| def.compile().with_context(|| format!("function {i}")))
        .collect::<Result<Vec<_>>>()?;

    let mut run = Vec::with_capacity(doc.text.len());
    let mut width = 0;
    for (i, call) in doc.text.iter().enumerate() {
        let (&id, args) = call
            .split_first()
            .with_context(|| format!("text[{i}]: missing function ID"))?;
        let function = functions
            .get(usize::from(id))
            .with_context(|| format!("text[{i}]: unknown function {id}"))?;
        ensure!(
            args.len() == function.arity,
            "text[{i}]: function {id} expects {} arguments, got {}",
            function.arity,
            args.len()
        );
        width += function.width;
        run.push((function, args));
    }

    let mut image = Image::new(width, doc.height, doc.scale, doc.padding, palette[0])?;
    let mut x = 0;
    for (i, (function, args)) in run.into_iter().enumerate() {
        image
            .draw(x, function, args, &palette)
            .with_context(|| format!("text[{i}]"))?;
        x += function.width;
    }
    Ok(image)
}
