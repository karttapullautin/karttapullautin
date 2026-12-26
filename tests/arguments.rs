// runs the binary, which the WebAssembly targets cannot do
#![cfg(not(target_family = "wasm"))]

use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Command, Output};

use pullauta::geometry::{BinaryDxf, Bounds, Classification, Geometry, Point2, Points};

const DEFAULT_CONFIG: &str = include_str!("../pullauta.default.ini");

/// A working directory of its own for one run, removed at the end.
struct WorkDir(PathBuf);

impl WorkDir {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("pullauta_arguments_{name}_{}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// Writes a point inside and one outside the area that [`WorkDir::crop`] keeps.
    fn write_points(&self, name: &str) {
        let mut points = Points::new();
        points.push(Point2::new(5.0, 5.0), Classification::Dotknoll);
        points.push(Point2::new(15.0, 5.0), Classification::Dotknoll);
        BinaryDxf::new(Bounds::new(0.0, 20.0, 0.0, 20.0), vec![points.into()])
            .to_writer(&mut File::create(self.0.join(name)).unwrap())
            .unwrap();
    }

    /// Writes a flat tile of 30 x 30 m of ground points. The renderer needs at least 14 x 14 m.
    fn write_tile(&self, name: &str) {
        let mut writer = las::Writer::from_path(self.0.join(name), las::Header::default()).unwrap();
        for x in 0..=30 {
            for y in 0..=30 {
                let point = las::Point {
                    x: f64::from(x),
                    y: f64::from(y),
                    z: 1.0,
                    classification: las::point::Classification::Ground,
                    number_of_returns: 1,
                    return_number: 1,
                    ..Default::default()
                };
                writer.write_point(point).unwrap();
            }
        }
        writer.close().unwrap();
    }

    /// Writes the same tile as [`WorkDir::write_tile`] as text.
    fn write_xyz_tile(&self, name: &str) {
        let mut lines = String::new();
        for x in 0..=30 {
            for y in 0..=30 {
                lines += &format!("{x}.0 {y}.0 1.0 2 1 1\n");
            }
        }
        fs::write(self.0.join(name), lines).unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_pullauta"))
            .args(args)
            .current_dir(&self.0)
            .env_remove("RUST_LOG")
            .output()
            .unwrap()
    }

    fn crop(&self, command: &str, input: &str, output: &str) -> Output {
        self.run(&[command, input, output, "0", "0", "10", "10"])
    }

    /// The names of the files and folders, sorted.
    fn list(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Checks that a crop command answers a raw DXF file with a message and writes no output.
fn assert_dxf_refused(command: &str, input: &str, output: &str) {
    let dir = WorkDir::new(&format!("{command}_{input}_{output}"));
    dir.write_points(input);

    let result = dir.crop(command, input, output);

    let stderr = stderr(&result);
    assert!(result.status.success(), "{stderr}");
    assert!(stderr.contains("`.dxf.bin`"), "{stderr:?}");
    assert_eq!(dir.list(), [input, "pullauta.ini", "temp"]);
}

#[test]
fn pointdxfcrop_refuses_a_dxf_input() {
    assert_dxf_refused("pointdxfcrop", "in.dxf", "out.dxf.bin");
}

#[test]
fn pointdxfcrop_refuses_a_dxf_output() {
    assert_dxf_refused("pointdxfcrop", "in.dxf.bin", "out.dxf");
}

#[test]
fn polylinedxfcrop_refuses_a_dxf_input() {
    assert_dxf_refused("polylinedxfcrop", "in.dxf", "out.dxf.bin");
}

#[test]
fn pointdxfcrop_crops_a_dxf_bin_file() {
    let dir = WorkDir::new("crop");
    dir.write_points("in.dxf.bin");

    let result = dir.crop("pointdxfcrop", "in.dxf.bin", "out.dxf.bin");

    assert!(result.status.success(), "{}", stderr(&result));
    assert_eq!(
        dir.list(),
        [
            "in.dxf.bin",
            "out.dxf",
            "out.dxf.bin",
            "pullauta.ini",
            "temp"
        ]
    );
    let cropped =
        BinaryDxf::from_reader(&mut File::open(dir.0.join("out.dxf.bin")).unwrap()).unwrap();
    let Geometry::Points(points) = cropped.take_geometry().swap_remove(0) else {
        panic!("out.dxf.bin should contain points");
    };
    let points: Vec<(Point2, Classification)> = points.into_iter().collect();
    assert_eq!(points, [(Point2::new(5.0, 5.0), Classification::Dotknoll)]);
}

/// Writes the config with the in-memory file system on or off.
fn write_config(dir: &WorkDir, in_memory_fs: &str) {
    let setting = format!("experimental_use_in_memory_fs={in_memory_fs}");
    let config = DEFAULT_CONFIG.replace("experimental_use_in_memory_fs=0", &setting);
    assert!(config.contains(&setting));
    fs::write(dir.0.join("pullauta.ini"), config).unwrap();
}

/// Processes a tile and tells whether `pullautus.png` and `pullautus_depr.png` were written.
fn maps_written(in_memory_fs: &str, args: &[&str]) -> [bool; 2] {
    let dir = WorkDir::new(&format!("maps_{in_memory_fs}_{}", args.len()));
    dir.write_tile("tile.las");
    write_config(&dir, in_memory_fs);

    let output = dir.run(args);

    assert!(output.status.success(), "{args:?}: {}", stderr(&output));
    ["pullautus.png", "pullautus_depr.png"].map(|name| dir.0.join(name).exists())
}

#[test]
fn norender_skips_the_maps() {
    assert_eq!(maps_written("0", &["tile.las"]), [true, true]);
    assert_eq!(maps_written("0", &["tile.las", "norender"]), [false, false]);
    assert_eq!(
        maps_written("0", &["tile.las", "x", "norender"]),
        [true, true]
    );
}

#[test]
fn norender_skips_the_maps_with_the_in_memory_fs() {
    assert_eq!(maps_written("1", &["tile.las"]), [true, true]);
    assert_eq!(maps_written("1", &["tile.las", "norender"]), [false, false]);
}

#[test]
fn xyz_files_give_the_same_maps_with_the_in_memory_fs() {
    let maps = ["pullautus.png", "pullautus_depr.png"];

    let dir = WorkDir::new("xyz");
    dir.write_xyz_tile("tile.xyz");
    write_config(&dir, "0");
    let output = dir.run(&["tile.xyz"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let expected = maps.map(|name| fs::read(dir.0.join(name)).unwrap());
    let points = fs::read(dir.0.join("temp/xyztemp.xyz.bin")).unwrap();

    for name in ["tile.xyz", "tile.xyz.bin"] {
        let dir = WorkDir::new(&format!("in_memory_{name}"));
        if name == "tile.xyz" {
            dir.write_xyz_tile(name);
        } else {
            fs::write(dir.0.join(name), &points).unwrap();
        }
        write_config(&dir, "1");

        let output = dir.run(&[name]);

        assert!(output.status.success(), "{name}: {}", stderr(&output));
        let written = maps.map(|name| fs::read(dir.0.join(name)).unwrap());
        assert!(written == expected, "{name} gives other maps");
    }
}
