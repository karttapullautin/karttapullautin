use std::io::{Cursor, Read, Write};
use std::path::Path;
use std::sync::Mutex;

use image::{DynamicImage, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
use pullauta::config::Config;
use pullauta::constants::PX_PER_M;
use pullauta::geometry::{BinaryDxf, Bounds, Geometry, Points, Polylines};
use pullauta::io::fs::FileSystem;
use pullauta::io::fs::memory::MemoryFileSystem;
use pullauta::io::heightmap::HeightMap;
use pullauta::merge::{pngmerge, pngmergevege};
use pullauta::palette::{TRANSPARENT_BLACK_RGBA, TRANSPARENT_WHITE_RGBA, WHITE_RGB};
use pullauta::process::crop_map;
use pullauta::render::render_both;
use pullauta::vec2d::Vec2D;

const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);

fn load_config() -> Config {
    // the first load writes pullauta.ini, so a concurrent one could read half of it
    static LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOCK.lock().unwrap();
    Config::load_or_create_default().unwrap()
}

fn write_png(fs: &MemoryFileSystem, path: &str, image: &RgbaImage) {
    image
        .write_to(&mut fs.create(path).unwrap(), ImageFormat::Png)
        .unwrap();
}

fn write_pgw(fs: &MemoryFileSystem, path: &str, pixel_size: f64, x: f64, y: f64) {
    write!(
        fs.create(path).unwrap(),
        "{pixel_size}\r\n0\r\n0\r\n-{pixel_size}\r\n{x}\r\n{y}\r\n"
    )
    .unwrap();
}

/// Checks the resolution of a map, and that the file is otherwise what the image crate writes.
fn assert_map(fs: &MemoryFileSystem, path: &str, expected: impl Into<DynamicImage>, px_per_m: u32) {
    let mut written = Vec::new();
    fs.open(path).unwrap().read_to_end(&mut written).unwrap();

    let pixel_dims = png::Decoder::new(Cursor::new(&written))
        .read_info()
        .unwrap()
        .info()
        .pixel_dims;
    assert_eq!(
        pixel_dims.map(|dims| (dims.xppu, dims.yppu, dims.unit)),
        Some((px_per_m, px_per_m, png::Unit::Meter)),
        "resolution of {path}"
    );

    let expected: DynamicImage = expected.into();
    let image = fs.read_image_png(path).unwrap();
    assert_eq!(
        (image.width(), image.height(), image.color()),
        (expected.width(), expected.height(), expected.color()),
        "format of {path}"
    );
    assert_eq!(image.as_bytes(), expected.as_bytes(), "pixels of {path}");

    // the 21 byte pHYs chunk follows the signature (8 bytes) and the IHDR chunk (25 bytes)
    written.drain(33..33 + 21);
    let mut plain = Cursor::new(Vec::new());
    expected.write_to(&mut plain, ImageFormat::Png).unwrap();
    assert!(
        written == plain.into_inner(),
        "{path} differs from a plain PNG in more than the resolution"
    );
}

#[test]
fn a_cropped_map_carries_its_resolution() {
    let pixel = |x: u32, y: u32| [(x * 50) as u8, (y * 50) as u8, 7];
    let map = RgbaImage::from_fn(4, 4, |x, y| {
        let [r, g, b] = pixel(x, y);
        Rgba([r, g, b, 255])
    });
    let fs = MemoryFileSystem::new();
    write_png(&fs, "map.png", &map);

    crop_map(&fs, "map.png", (5, 3), (-1, -2));

    let cropped = RgbImage::from_fn(5, 3, |x, y| {
        if x < 3 && y < 2 {
            Rgb(pixel(x + 1, y + 2))
        } else {
            WHITE_RGB
        }
    });
    assert_map(&fs, "map.png", cropped, 23622);
}

#[test]
fn rendered_maps_carry_the_same_resolution_at_any_scalefactor() {
    let fs = MemoryFileSystem::new();
    fs.create_dir_all("temp").unwrap();
    write_pgw(&fs, "temp/vegetation.pgw", 1.0, 0.0, 3.0);
    write_png(
        &fs,
        "temp/vegetation.png",
        &RgbaImage::from_pixel(4, 3, RED),
    );
    write_png(
        &fs,
        "temp/undergrowth.png",
        &RgbaImage::from_pixel(4, 3, TRANSPARENT_BLACK_RGBA),
    );
    HeightMap {
        xoffset: 0.0,
        yoffset: 0.0,
        scale: 2.0,
        grid: Vec2D::new(2, 2, 0.0),
    }
    .to_file(&fs, "temp/xyz2.hmap")
    .unwrap();
    for (name, geometry) in [
        ("out2", Geometry::Polylines3(Polylines::new())),
        ("dotknolls", Geometry::Points(Points::new())),
        ("c2g", Geometry::Polylines2(Polylines::new())),
        ("c3g", Geometry::Polylines2(Polylines::new())),
    ] {
        BinaryDxf::new(Bounds::new(0.0, 4.0, 0.0, 3.0), vec![geometry])
            .to_writer(&mut fs.create(format!("temp/{name}.dxf.bin")).unwrap())
            .unwrap();
    }

    let mut config = load_config();
    config.formline = 0.0;
    config.render_nodepressions = true;
    for (scalefactor, width, height) in [(1.0, 9, 7), (2.0, 4, 3)] {
        config.scalefactor = scalefactor;
        render_both(&fs, &config, &String::new(), Path::new("temp"), 0.0, 0).unwrap();
        for path in ["pullautus.png", "pullautus_depr.png"] {
            let map = RgbaImage::from_pixel(width, height, RED);
            assert_map(&fs, path, map, 23622);
        }
    }
}

/// A 4 x 4 pixel red tile with a 4 x 2 pixel blue one to the right of it, level at the top.
fn two_tiles(suffix: &str, pixel_size: f64) -> MemoryFileSystem {
    let fs = MemoryFileSystem::new();
    fs.create_dir_all("out").unwrap();
    for (name, x, height, colour) in [("a", 0.0, 4, RED), ("b", 4.0 * pixel_size, 2, BLUE)] {
        let tile = RgbaImage::from_pixel(4, height, colour);
        write_png(&fs, &format!("out/{name}{suffix}.png"), &tile);
        write_pgw(&fs, &format!("out/{name}{suffix}.pgw"), pixel_size, x, 0.0);
    }
    fs
}

fn merged_tiles(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        if x < width / 2 {
            RED
        } else if y < height / 2 {
            BLUE
        } else {
            TRANSPARENT_WHITE_RGBA
        }
    })
}

#[test]
fn a_merged_map_prints_at_the_scale_of_its_tiles() {
    let mut config = load_config();
    config.batchoutfolder = "out".to_string();
    config.scalefactor = 2.0;
    let fs = two_tiles("", config.scalefactor / PX_PER_M);

    for (scale, width, height, px_per_m) in [(1.0, 8, 4, 23622), (2.0, 4, 2, 11811)] {
        pngmerge(&fs, &config, scale, false).unwrap();
        assert_map(&fs, "merged.png", merged_tiles(width, height), px_per_m);
    }
}

#[test]
fn a_merged_vegetation_map_prints_at_the_scale_of_its_tiles() {
    let mut config = load_config();
    config.batchoutfolder = "out".to_string();
    config.scalefactor = 1.0;
    let fs = two_tiles("_vege", 1.0);

    pngmergevege(&fs, &config, 1.0, false).unwrap();
    assert_map(&fs, "merged_vege.png", merged_tiles(8, 4), 10000);
}
