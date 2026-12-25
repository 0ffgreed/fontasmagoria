use anyhow::{Result, bail};

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let (Some(input), Some(output), None) = (args.next(), args.next(), args.next()) else {
        bail!("usage: fontasmagoria <document.toml> <output.png>");
    };
    fontasmagoria::draw_to_png(input, output)
}
