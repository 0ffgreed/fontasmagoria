use std::{fs, io::Cursor};

use super::{Document, draw_to_png, render};

fn sample() -> Document {
    toml::from_str(
        r#"
        height = 1
        scale = 1
        palette = [0xffffff, 0x010203, 0xff0000]
        text = [[0, 2, 9], [1], [0, 1, 1]]

        [[functions]]
        width = 2
        params = ["color", "span"]
        body = "ink color\nrect 0 0 span 1"

        [[functions]]
        width = 2
        body = "rect 1 0 1 1"
    "#,
    )
    .unwrap()
}

fn assert_invalid(doc: &Document, reason: &str) {
    let Err(err) = render(doc) else {
        panic!("expected {reason}")
    };
    assert!(format!("{err:#}").contains(reason), "{err:#}");
}

#[test]
fn calls_bind_arguments_clip_to_width_and_reset_ink() {
    let image = render(&sample()).unwrap();
    let (red, ink, paper) = ([255, 0, 0], [1, 2, 3], [255; 3]);
    assert_eq!(image.pixels, [red, red, paper, ink, ink, paper]);
}

#[test]
fn length_counts_calls_not_operands() {
    let mut doc = sample();
    doc.text.clear();
    assert_eq!(render(&doc).unwrap().pixels, [[255; 3]]);
    doc.text = vec![vec![0, 1, 2]; 256];
    assert_eq!(render(&doc).unwrap().width, 512);
    doc.text.push(vec![1]);
    assert_invalid(&doc, "exceeds 256");
}

#[test]
fn rejects_malformed_calls_and_invalid_ink() {
    let mut doc = sample();
    for (call, reason) in [
        (vec![], "missing function ID"),
        (vec![9], "unknown function 9"),
        (vec![0, 1], "expects 2 arguments"),
        (vec![1, 2], "expects 0 arguments"),
        (vec![0, 3, 2], "no palette color 3"),
    ] {
        doc.text[1] = call;
        assert_invalid(&doc, reason);
    }
}

#[test]
fn compiles_even_unused_functions_before_drawing() {
    let mut doc = sample();
    doc.functions
        .push(toml::from_str("width = 1\nbody = 'circle 0 0 unknown'").unwrap());
    assert_invalid(
        &doc,
        "function 2: body line 1: expected a number or parameter",
    );
}

#[test]
fn rejects_oversized_images_before_allocation() {
    let mut doc = sample();
    doc.height = 255;
    doc.scale = 255;
    assert_invalid(&doc, "image exceeds");
}

#[test]
fn examples_save_decodable_pngs() -> anyhow::Result<()> {
    let dir = std::env::temp_dir().join(format!("fontasmagoria-{}", std::process::id()));
    fs::create_dir(&dir)?;
    let output = dir.join("out.png");
    for (name, dimensions) in [
        ("hello", (720, 216)),
        ("orbits", (1056, 180)),
        ("tiles", (1010, 140)),
    ] {
        draw_to_png(format!("examples/{name}.toml"), &output)?;
        let bytes = fs::read(&output)?;
        fs::remove_file(&output)?;
        let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info()?;
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut pixels)?;
        assert_eq!((frame.width, frame.height), dimensions);
        assert_eq!(frame.color_type, png::ColorType::Rgb);
        let (rgb, _) = pixels.as_chunks::<3>();
        assert!(rgb.iter().any(|&pixel| pixel != rgb[0]));
    }
    fs::remove_dir(dir)?;
    Ok(())
}
