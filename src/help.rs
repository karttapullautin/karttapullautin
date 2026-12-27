//! The texts of `--help`, also used by the commands that answer missing arguments with their usage.

/// What `--help` tells about one command.
pub struct Command {
    /// The name of the command and its arguments.
    pub usage: &'static str,
    /// What it does, in the one line of the list of commands.
    pub summary: &'static str,
    /// What its arguments mean and which files it reads and writes.
    pub details: &'static str,
}

impl Command {
    fn name(&self) -> &'static str {
        self.usage.split(' ').next().unwrap_or_default()
    }
}

pub const BIN2DXF: Command = Command {
    usage: "bin2dxf [.dxf.bin input file] [.dxf output file]",
    summary: "Converts a .dxf.bin file to a text DXF file",
    details: "Both arguments are needed.",
};

pub const INTERNAL2XYZ: Command = Command {
    usage: "internal2xyz [input file] [output file]",
    summary: "Converts a .xyz.bin or .hmap file to a text XYZ file",
    details: "Both arguments are needed. The output has one line per point: x, y, z, classification, number of returns and\n\
              return number for a .xyz.bin file, and x, y and height for a .hmap file.",
};

// the vector tile builder is not part of the browser/WebAssembly builds
#[cfg(not(target_family = "wasm"))]
pub const VECTORTILES: Command = Command {
    usage: "vectortiles <run folder> <output folder> [--no-tile-files] [--threads N] [--crs <name>] [--overview-zoom N|none]",
    summary: "Builds vector tiles for web maps from the temp folders of finished runs",
    details: "The run folder has the pullautin runs, made with vector_output=1: one sub-folder per laser file with its temp folder, or the temp_<name>_dir folders that the batch mode saves with savetempfolders=1\n\
              (or the folder that has the temp folder of a single run).\n\
              (temp must hold the .dxf.bin files of the layers, vegetation.png, vegetation.pgw and water.txt).\n\
              Writes map.pmtiles and metadata.json, and the tiles as tiles/z/x/y.pbf unless --no-tile-files is given.\n\
              --threads N sets the threads of the vegetation polygons (default 2, 0 = all cores, 1 = one thread).\n\
              --crs sets the coordinate system of the runs, any projected CRS in metres: an EPSG code (3067, EPSG:25832), a UTM zone (utm33n, etrs89utm32),\n\
              tm35fin (default, Finland), sweref99tm (Sweden) or a PROJ string (\"+proj=utm +zone=33 +ellps=GRS80 +units=m\").\n\
              --overview-zoom N adds a lighter, simplified zoom N below z14 (default 13, none = only z14).",
};

const COMMANDS: &[Command] = &[
    BIN2DXF,
    Command {
        usage: "blocks",
        summary: "Detects buildings",
        details: "Reads xyz2.hmap and xyztemp.xyz.bin in the temp folder and writes blocks.png and blocks2.png there.\n\
                  The next rendering draws the buildings of blocks.png.",
    },
    Command {
        usage: "dotknolls",
        summary: "Finds which dot knolls and small depressions are too close to a contour",
        details: "Reads xyz_knolls.hmap, out2.dxf.bin and dotknolls.bin in the temp folder and writes dotknolls.dxf.bin there\n\
                  (with output_dxf=1 also dotknolls.dxf).",
    },
    Command {
        usage: "dxfmerge",
        summary: "Merges the DXF files of a batch run",
        details: "Reads the .dxf.bin files of the tiles in `batchoutfolder` and writes merged_<layer>.dxf.bin for each layer and\n\
                  merged.dxf.bin with all of them to the working directory (with output_dxf=1 also as .dxf). merged.dxf.bin has the\n\
                  intermediate contours only with merge_dxf_full=1.",
    },
    INTERNAL2XYZ,
    Command {
        usage: "knolldetector",
        summary: "Detects the knolls again",
        details: "Reads xyz_03.hmap and contours03.dxf.bin in the temp folder and writes detected.dxf.bin and pins.bin there\n\
                  (with output_dxf=1 also detected.dxf).",
    },
    Command {
        usage: "makecliffs",
        summary: "Makes the cliffs again, with the cliff settings of the config file",
        details: "Reads xyz2.hmap and xyztemp.xyz.bin in the temp folder and writes c2g.dxf.bin, c3g.dxf.bin and c2.png there\n\
                  (with output_dxf=1 also c2g.dxf and c3g.dxf). Run pullauta without a command to render the maps with them.",
    },
    Command {
        usage: "makevege",
        summary: "Makes the vegetation again, with the vegetation settings of the config file",
        details: "Reads xyz2.hmap and xyztemp.xyz.bin in the temp folder and writes the vegetation, undergrowth and water images\n\
                  there, with vegetation.pgw and undergrowth.pgw. Run pullauta without a command to render the maps with them.",
    },
    Command {
        usage: "merge [scale]",
        summary: "Merges the DXF files and the vegetation images of a batch run",
        details: "The same as dxfmerge and then pngmergevege with the scale factor (default 1).",
    },
    #[cfg(feature = "shapefile")]
    Command {
        usage: "mtkshaperender",
        summary: "Draws the shape files that are in the temp folder",
        details: "Draws the .shp files as `vectorconf` tells, or as Maastotietokanta when it is empty, over the area of\n\
                  vegetation.png. Writes low.png and high.png to the temp folder, which the next rendering adds to the maps, and\n\
                  removes the shape files it has drawn.",
    },
    Command {
        usage: "pngmerge [scale]",
        summary: "Merges the maps without depressions of a batch run",
        details: "Reads the .png and .pgw files of the tiles in `batchoutfolder` and writes merged.png and merged.jpg to the\n\
                  working directory, with their .pgw and .jgw files. The size is divided by the scale factor (default 4).",
    },
    Command {
        usage: "pngmergedepr [scale]",
        summary: "Merges the maps with depressions of a batch run",
        details: "Reads the _depr.png and .pgw files of the tiles in `batchoutfolder` and writes merged_depr.png and\n\
                  merged_depr.jpg to the working directory, with their .pgw and .jgw files. The size is divided by the scale\n\
                  factor (default 4).",
    },
    Command {
        usage: "pngmergevege [scale]",
        summary: "Merges the vegetation images of a batch run",
        details: "Reads the _vege.png and .pgw files of the tiles in `batchoutfolder` and writes merged_vege.png and\n\
                  merged_vege.jpg to the working directory, with their .pgw and .jgw files. The size is divided by the scale\n\
                  factor (default 1).",
    },
    Command {
        usage: "pngmergevegeundergrowth [scale]",
        summary: "Merges the vegetation images of a batch run, with the undergrowth on top",
        details: "Reads the _vege.png, _undergrowth.png and .pgw files of the tiles in `batchoutfolder` and writes\n\
                  merged_vege_undergrowth.png and merged_vege_undergrowth.jpg to the working directory, with their .pgw and .jgw\n\
                  files. The size is divided by the scale factor (default 1).",
    },
    Command {
        usage: "pointdxfcrop <.dxf.bin input file> <.dxf.bin output file> <min x> <min y> <max x> <max y>",
        summary: "Crops the points of a .dxf.bin file to a rectangle",
        details: "For a file of points, like dotknolls.dxf.bin. With output_dxf=1 it also writes a text DXF file, named as the\n\
                  output file without .bin.",
    },
    Command {
        usage: "polylinedxfcrop <.dxf.bin input file> <.dxf.bin output file> <min x> <min y> <max x> <max y>",
        summary: "Crops the lines of a .dxf.bin file to a rectangle",
        details: "For a file of lines, like out2.dxf.bin. With output_dxf=1 it also writes a text DXF file, named as the output\n\
                  file without .bin.",
    },
    Command {
        usage: "render <angle> <width> [nodepressions]",
        summary: "Renders one map from the temp folder",
        details: "Draws the north lines at the angle in degrees and with the width in pixels (0 = no lines), not as the config\n\
                  file tells. Writes pullautus_depr.png and pullautus_depr.pgw to the working directory and, with formline=2,\n\
                  formlines.dxf.bin to the temp folder (with output_dxf=1 also formlines.dxf); with nodepressions it writes only\n\
                  pullautus.png and pullautus.pgw.",
    },
    Command {
        usage: "smoothjoin",
        summary: "Joins and smooths the contours again and finds the dot knolls",
        details: "Reads xyz_knolls.hmap and out.dxf.bin in the temp folder and writes out2.dxf.bin, dotknolls.bin,\n\
                  depressions.txt and knollheads.txt there (with output_dxf=1 also out2.dxf).",
    },
    #[cfg(feature = "shapefile")]
    Command {
        usage: "unzipmtk [zip file] ...",
        summary: "Extracts zip files to the temp folder and draws the shape files",
        details: "Any number of zip files. Then does the same as mtkshaperender; it does not render the maps.",
    },
    #[cfg(not(target_family = "wasm"))]
    VECTORTILES,
    Command {
        usage: "xyz2contours <contour interval> <.xyz.bin input file> <.hmap output file> <.dxf.bin output file>",
        summary: "Makes contours from a point cloud",
        details: "The interval is in metres. The input file and the .dxf.bin file are in the temp folder, the .hmap file is relative\n\
                  to the working directory; give null for it to leave the heightmap out. With output_dxf=1 it also writes a text\n\
                  DXF file, named as the .dxf.bin file without .bin.",
    },
    Command {
        usage: "xyzknolls",
        summary: "Smooths the heightmap of the contours and raises the detected knolls in it",
        details: "Reads xyz_03.hmap and, if it exists, pins.bin in the temp folder and writes xyz_knolls.hmap there.",
    },
];

/// The commands that only the original perl version has.
pub const NOT_IMPLEMENTED: &[&str] = &[
    "cliffgeneralize",
    "ground",
    "ground2",
    "groundfix",
    "profile",
    "makecliffsold",
    "makeheight",
    "xyzfixer",
    "vege",
];

pub const NOT_IMPLEMENTED_MESSAGE: &str = "Not implemented in this version, use the perl version";

/// The help of the command, or the general help when there is no such command.
pub fn text(command: &str) -> String {
    if NOT_IMPLEMENTED.contains(&command) {
        return NOT_IMPLEMENTED_MESSAGE.to_string();
    }
    match COMMANDS.iter().find(|c| c.name() == command) {
        Some(c) => format!("USAGE: pullauta {}\n{}.\n{}", c.usage, c.summary, c.details),
        None => general(),
    }
}

fn general() -> String {
    let mut text = String::from(
        "USAGE: pullauta [options] [thread number] [command or input files]\n\
         \n\
         Without a command:\n\
         \x20 pullauta                   Renders the maps again from the temp folder, or with batch=1 in the config file\n\
         \x20                            processes the .laz and .las files of `lazfolder`\n\
         \x20 pullauta <input file>      Makes the maps of a .laz, .las, .xyz or .xyz.bin file\n",
    );
    if cfg!(feature = "shapefile") {
        text += "  pullauta <zip file> ...    Draws the shape files in the zip files and renders the maps again\n";
    }
    text += "\n\
         With a thread number N the run uses the folder tempN instead of temp and puts N in the names of the maps\n\
         (pullautusN.png), so that several runs can share a directory.\n\
         \n\
         Options:\n\
         \x20 --config <file>            Uses this config file instead of pullauta.ini\n\
         \x20 -h, --help                 Prints this help, or after a command the help of that command\n\
         \n\
         Commands:\n";
    for command in COMMANDS {
        text += &format!("  {:<25}  {}\n", command.name(), command.summary);
    }
    text.trim_end().to_string()
}
