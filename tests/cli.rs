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

const COMMANDS: &[&str] = &[
    "bin2dxf",
    "blocks",
    "dotknolls",
    "dxfmerge",
    "internal2xyz",
    "knolldetector",
    "makecliffs",
    "makevege",
    "merge",
    #[cfg(feature = "shapefile")]
    "mtkshaperender",
    "pngmerge",
    "pngmergedepr",
    "pngmergevege",
    "pngmergevegeundergrowth",
    "pointdxfcrop",
    "polylinedxfcrop",
    "render",
    "smoothjoin",
    #[cfg(feature = "shapefile")]
    "unzipmtk",
    "vectortiles",
    "xyz2contours",
    "xyzknolls",
];

const NOT_IMPLEMENTED: [&str; 9] = [
    "cliffgeneralize",
    "ground",
    "ground2",
    "groundfix",
    "makecliffsold",
    "makeheight",
    "profile",
    "vege",
    "xyzfixer",
];

/// Runs `pullauta` for its help and returns that, checking that nothing was created.
fn help(dir: &WorkDir, args: &[&str]) -> String {
    let before = dir.list();
    let output = dir.run(args);
    assert!(output.status.success(), "{args:?}: {}", stderr(&output));
    assert_eq!(dir.list(), before, "{args:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// The usage line of a help text, from the command on.
fn usage(help: &str) -> &str {
    help.lines()
        .find_map(|line| line.strip_prefix("USAGE: pullauta "))
        .unwrap_or_else(|| panic!("no usage line in {help:?}"))
}

#[test]
fn every_command_has_help() {
    let dir = WorkDir::new("command_help");
    for &command in COMMANDS {
        for flag in ["--help", "-h"] {
            for args in [
                &[command, flag][..],
                &[command, "a", "b", flag],
                &[command, flag, "a"],
                &["3", command, flag],
                &["--config", "missing.ini", command, flag],
                &[command, flag, "--config"],
            ] {
                let help = help(&dir, args);
                let name = usage(&help).split_whitespace().next();
                assert_eq!(name, Some(command), "{args:?}: {help}");
                // the usage, the summary and the details
                assert!(help.trim_end().lines().count() > 2, "{args:?}: {help}");
            }
        }
    }
}

#[test]
fn the_general_help_lists_the_options_and_the_commands() {
    let dir = WorkDir::new("general_help");
    let general = help(&dir, &["--help"]);

    let listed: Vec<&str> = general
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect();
    for &command in COMMANDS {
        assert!(listed.contains(&command), "{command} is not in {general}");
    }
    for command in NOT_IMPLEMENTED {
        assert!(!listed.contains(&command), "{command} is in {general}");
    }
    assert!(general.contains("--config"), "{general}");
    assert!(general.contains("--help"), "{general}");

    for args in [
        &["-h"][..],
        &["3", "--help"],
        &["L3323H3.laz", "--help"],
        &["shapes.zip", "-h"],
        &["unknown", "--help"],
        &["--config", "missing.ini", "--help"],
        &["--help", "--config"],
    ] {
        assert_eq!(help(&dir, args), general, "{args:?}");
    }
}

#[test]
fn help_does_not_read_the_config() {
    let dir = WorkDir::new("broken_config");
    dir.write("pullauta.ini", "broken");

    help(&dir, &["--help"]);
    help(&dir, &["makevege", "--help"]);
}

#[test]
fn a_command_of_the_perl_version_and_its_help_say_it_is_not_implemented() {
    let dir = WorkDir::new("not_implemented");
    for command in NOT_IMPLEMENTED {
        let help = help(&dir, &[command, "--help"]);
        assert!(help.contains("Not implemented"), "{command}: {help}");
    }
    for command in NOT_IMPLEMENTED {
        let output = dir.run(&[command]);
        assert!(output.status.success(), "{command}: {}", stderr(&output));
        let stderr = stderr(&output);
        assert!(stderr.contains("Not implemented"), "{command}: {stderr}");
    }
}

#[test]
fn missing_arguments_are_answered_with_the_usage_of_the_help() {
    let dir = WorkDir::new("missing_arguments");
    for command in ["bin2dxf", "internal2xyz", "vectortiles"] {
        let help = help(&dir, &[command, "--help"]);

        let output = dir.run(&[command]);

        assert!(output.status.success(), "{command}: {}", stderr(&output));
        let stderr = stderr(&output);
        assert!(stderr.contains(usage(&help)), "{command}: {stderr}");
        if command == "vectortiles" {
            let last_line = help.lines().last().unwrap();
            assert!(stderr.contains(last_line), "{stderr}");
        }
        fs::remove_file(dir.0.join("pullauta.ini")).unwrap();
        fs::remove_dir(dir.0.join("temp")).unwrap();
    }
}
