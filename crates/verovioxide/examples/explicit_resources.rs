//! Render using a caller-supplied Verovio resource directory.
//! cargo run -p verovioxide --no-default-features --example explicit_resources -- DATA INPUT OUTPUT.svg
use std::path::Path;
use verovioxide::Toolkit;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() != 4 {
        return Err("usage: explicit_resources DATA INPUT OUTPUT.svg".into());
    }
    let mut toolkit = Toolkit::with_resource_path(Path::new(&args[1]))?;
    toolkit.load_file(Path::new(&args[2]))?;
    toolkit.render_to(Path::new(&args[3]))?;
    Ok(())
}
