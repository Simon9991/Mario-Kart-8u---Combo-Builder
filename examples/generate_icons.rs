use anyhow::{Context, Result};
use image::{
    ExtendedColorType, ImageFormat, RgbaImage,
    codecs::ico::{IcoEncoder, IcoFrame},
};
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg::{Options, Tree},
};
use std::{fs, fs::File, io::Cursor};

const SOURCE_PATH: &str = "assets/icon.svg";
const ICNS_PATH: &str = "assets/icon.icns";
const ICO_PATH: &str = "assets/icon.ico";
const PNG_PATH: &str = "assets/icon.png";

const CANVAS_SIZE: f32 = 1024.0;
const TILE_ORIGIN: f32 = 100.0;
const TILE_SIZE: f32 = 824.0;

// the 16 and 32 pixel entries at 1x need a legacy encoding, macOS scales them from the 2x ones
const ICNS_ENTRIES: [(&[u8; 4], u32); 8] = [
    (b"ic07", 128),
    (b"ic08", 256),
    (b"ic09", 512),
    (b"ic10", 1024),
    (b"ic11", 32),
    (b"ic12", 64),
    (b"ic13", 256),
    (b"ic14", 512),
];
const ICNS_HEADER_SIZE: usize = 8;
const ICO_SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];
const PNG_SIZE: u32 = 256;

#[derive(Clone, Copy)]
enum Framing {
    // macOS expects a transparent margin around the tile
    WithMargin,
    // Windows and Linux icons fill the whole canvas
    TileOnly,
}

fn main() -> Result<()> {
    let source = fs::read(SOURCE_PATH).with_context(|| format!("failed to read {SOURCE_PATH}"))?;
    let tree = Tree::from_data(&source, &Options::default())
        .with_context(|| format!("failed to parse {SOURCE_PATH}"))?;

    write_icns(&tree)?;
    write_ico(&tree)?;
    render(&tree, PNG_SIZE, Framing::TileOnly)?
        .save_with_format(PNG_PATH, ImageFormat::Png)
        .with_context(|| format!("failed to write {PNG_PATH}"))?;

    println!("wrote {ICNS_PATH}, {ICO_PATH} and {PNG_PATH}");

    Ok(())
}

fn render(tree: &Tree, size: u32, framing: Framing) -> Result<RgbaImage> {
    let mut pixmap = Pixmap::new(size, size).context("icon size must not be zero")?;
    let transform = match framing {
        Framing::WithMargin => {
            let scale = size as f32 / CANVAS_SIZE;

            Transform::from_scale(scale, scale)
        }
        Framing::TileOnly => {
            let scale = size as f32 / TILE_SIZE;

            Transform::from_translate(-TILE_ORIGIN, -TILE_ORIGIN).post_scale(scale, scale)
        }
    };

    resvg::render(tree, transform, &mut pixmap.as_mut());

    let bytes: Vec<u8> = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();

            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();

    RgbaImage::from_raw(size, size, bytes).context("rendered icon has an unexpected size")
}

fn encode_png(image: &RgbaImage) -> Result<Vec<u8>> {
    let mut bytes = Cursor::new(Vec::new());

    image
        .write_to(&mut bytes, ImageFormat::Png)
        .context("failed to encode a PNG")?;

    Ok(bytes.into_inner())
}

// an icns file is a header followed by entries, each one a type code, a length and a PNG
fn write_icns(tree: &Tree) -> Result<()> {
    let mut entries = Vec::new();
    let mut icns = Vec::new();

    for (type_code, size) in ICNS_ENTRIES {
        let png = encode_png(&render(tree, size, Framing::WithMargin)?)?;
        let entry_size = u32::try_from(ICNS_HEADER_SIZE + png.len())?;

        entries.extend_from_slice(type_code);
        entries.extend_from_slice(&entry_size.to_be_bytes());
        entries.extend_from_slice(&png);
    }

    icns.extend_from_slice(b"icns");
    icns.extend_from_slice(&u32::try_from(ICNS_HEADER_SIZE + entries.len())?.to_be_bytes());
    icns.extend_from_slice(&entries);

    fs::write(ICNS_PATH, icns).with_context(|| format!("failed to write {ICNS_PATH}"))
}

fn write_ico(tree: &Tree) -> Result<()> {
    let file = File::create(ICO_PATH).with_context(|| format!("failed to create {ICO_PATH}"))?;
    let mut frames = Vec::new();

    for size in ICO_SIZES {
        let image = render(tree, size, Framing::TileOnly)?;

        frames.push(IcoFrame::as_png(
            image.as_raw(),
            size,
            size,
            ExtendedColorType::Rgba8,
        )?);
    }

    IcoEncoder::new(file)
        .encode_images(&frames)
        .with_context(|| format!("failed to write {ICO_PATH}"))
}
