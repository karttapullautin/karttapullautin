// runs the binary, which the WebAssembly targets cannot do
#![cfg(not(target_family = "wasm"))]

use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Command, Output};

use pullauta::geometry::{BinaryDxf, Bounds, Classification, Point2, Polylines};

const DEFAULT_CONFIG: &str = include_str!("../pullauta.default.ini");

/// The command writes `out.dxf` beside `out.dxf.bin` only when the config has `output_dxf=1`.
const CROP: [&str; 7] = [
    "polylinedxfcrop",
    "in.dxf.bin",
    "out.dxf.bin",
    "0",
    "0",
    "10",
    "10",
];

/// A working directory of its own for one test, removed at the end.
struct WorkDir(PathBuf);

impl WorkDir {
    fn new(test: &str) -> Self {
        let path = std::env::temp_dir().join(format!("pullauta_cli_{test}_{}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, content: &str) {
        fs::write(self.0.join(name), content).unwrap();
    }

    /// Writes the input file of [`CROP`].
    fn write_crop_input(&self) {
        let mut lines = Polylines::new();
        lines.push(
            vec![Point2::new(1.0, 1.0), Point2::new(2.0, 2.0)],
            Classification::ContourSimple,
        );
        BinaryDxf::new(Bounds::new(0.0, 10.0, 0.0, 10.0), vec![lines.into()])
            .to_writer(&mut File::create(self.0.join("in.dxf.bin")).unwrap())
            .unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_pullauta"))
            .args(args)
            .current_dir(&self.0)
            .env_remove("RUST_LOG")
            .output()
            .unwrap()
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

/// The default config with other values for some keys.
fn config(settings: &[(&str, &str)]) -> String {
    let mut config = String::new();
    for line in DEFAULT_CONFIG.lines() {
        let key = line.split('=').next().unwrap().trim();
        if !settings.iter().any(|(name, _)| *name == key) {
            config += &format!("{line}\n");
        }
    }
    for (name, value) in settings {
        config += &format!("{name}={value}\n");
    }
    config
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn the_config_option_selects_the_file_at_any_position() {
    let [command, crop_args @ ..] = CROP;
    let mut cases: Vec<(Vec<&str>, &str)> = Vec::new();
    for option in [&["--config", "custom.ini"][..], &["--config=custom.ini"]] {
        cases.push(([option, &CROP[..]].concat(), "temp"));
        cases.push(([&CROP[..], option].concat(), "temp"));
        cases.push(([&[command][..], option, &crop_args[..]].concat(), "temp"));
        cases.push(([option, &["2"][..], &CROP[..]].concat(), "temp2"));
        cases.push(([&["2"][..], option, &CROP[..]].concat(), "temp2"));
    }

    for (i, (args, temp)) in cases.iter().enumerate() {
        for output_dxf in ["0", "1"] {
            let dir = WorkDir::new(&format!("select_{i}_{output_dxf}"));
            dir.write_crop_input();
            dir.write("custom.ini", &config(&[("output_dxf", output_dxf)]));

            let output = dir.run(args);

            assert!(output.status.success(), "{args:?}: {}", stderr(&output));
            let mut expected = vec!["custom.ini", "in.dxf.bin"];
            if output_dxf == "1" {
                expected.push("out.dxf");
            }
            expected.extend(["out.dxf.bin", *temp]);
            assert_eq!(dir.list(), expected, "{args:?}, output_dxf={output_dxf}");
        }
    }
}

#[test]
fn the_config_option_starts_batch_processing() {
    let dir = WorkDir::new("batch");
    fs::create_dir(dir.0.join("tiles")).unwrap();
    dir.write(
        "custom.ini",
        &config(&[("batch", "1"), ("lazfolder", "tiles")]),
    );

    let output = dir.run(&["--config", "custom.ini"]);

    assert!(output.status.success(), "{}", stderr(&output));
    let files = dir.list();
    assert!(files.contains(&"temp_staging".to_string()), "{files:?}");
    assert!(!files.contains(&"pullauta.ini".to_string()), "{files:?}");
}

#[test]
fn the_config_option_leaves_pullauta_ini_alone() {
    let dir = WorkDir::new("both");
    dir.write_crop_input();
    dir.write("pullauta.ini", "broken");
    dir.write("custom.ini", DEFAULT_CONFIG);

    let output = dir.run(&[&["--config", "custom.ini"][..], &CROP[..]].concat());

    assert!(output.status.success(), "{}", stderr(&output));
    let ini = fs::read_to_string(dir.0.join("pullauta.ini")).unwrap();
    assert_eq!(ini, "broken");
}

#[test]
fn without_the_config_option_pullauta_ini_is_created_and_used() {
    let dir = WorkDir::new("default");
    dir.write_crop_input();
    let ini = dir.0.join("pullauta.ini");

    let output = dir.run(&CROP);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(fs::read_to_string(&ini).unwrap(), DEFAULT_CONFIG);
    assert!(dir.0.join("out.dxf").exists());

    fs::remove_file(dir.0.join("out.dxf")).unwrap();
    let changed = config(&[("output_dxf", "0")]);
    dir.write("pullauta.ini", &changed);

    let output = dir.run(&CROP);

    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(fs::read_to_string(&ini).unwrap(), changed);
    assert!(!dir.0.join("out.dxf").exists());
}

#[test]
fn a_wrong_config_option_is_an_error_and_creates_nothing() {
    let dir = WorkDir::new("wrong");
    dir.write("custom.ini", DEFAULT_CONFIG);

    let cases: [(&[&str], &str); 8] = [
        (&["--config", "missing.ini"], "missing.ini"),
        (&["--config=missing.ini", "makevege"], "missing.ini"),
        (&["makevege", "--config", "missing.ini"], "missing.ini"),
        (&["--config"], "--config"),
        (&["makevege", "--config"], "--config"),
        (&["--config=", "makevege"], "--config"),
        (
            &["--config", "custom.ini", "makevege", "--config=custom.ini"],
            "--config",
        ),
        (
            &["--config=custom.ini", "--config", "custom.ini"],
            "--config",
        ),
    ];
    for (args, name) in cases {
        let output = dir.run(args);

        let stderr = stderr(&output);
        assert_eq!(output.status.code(), Some(2), "{args:?}: {stderr}");
        assert!(stderr.contains(name), "{args:?}: {stderr}");
        assert_eq!(dir.list(), ["custom.ini"], "{args:?}");
    }
}
