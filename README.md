# ***Karttapullautin***
## What is this?

Karttapullautin is an application used to generate ISOM accurate maps out of LiDAR data. It can ingest files in the LAS, LAZ, and XYZ file formats, and output maps as raster images and vector files. It runs on a computer through the command line tool named ***pullauta*** and is distributed as a compiled binary executable for Linux, Mac and Windows.

## Download ***pullauta*** 

Download the latest binary for your platform (Linux, Mac or Windows) from https://github.com/karttapullautin/karttapullautin/releases/latest and extract the files where you want to use them.

### Converting a LiDAR file

***pullauta*** accepts as input .LAS, .LAZ or .XYZ files.

You can run the `pullauta` executable with the path to your file as argument:  
    
    ./pullauta L3323H3.laz

> Note: By defaut messages with the log level _info_ will be printed to the console. To show more information (eg. timings of each operation),
> set the `RUST_LOG` environment variable to `debug` or specify it on the command line like so:
> ```bash
> RUST_LOG=debug ./pullauta [..]
> ```
> Other log level available is `warn`, in which no info of current run will be displayed, `error`, which will only show errors, and `trace` which will output a lot of log messages about small details during the processing.

To see the general usage and the list of commands, use `--help` (or `-h`). After a command it prints the arguments of that command and what it does:

    ./pullauta --help
    ./pullauta pngmerge --help

As output Karttapullautin writes two 600 dpi png map images. One with and one without depressions. It also writes contours and cliffs as dxf files to temp folder to be post processed, for example using Open Orienteering Mapper or OCAD.

You can re-render png map files (like with changed north line settings) by running the binary without arguments.  
    
    ./pullauta

Karttapullautin can also render zip files containing shape files downloaded from differents sources. After normal process just run the binary with the zip(s) as arguments. You must define your configuration file describing the shape file content, in the ini file, parameter `vectorconf` (see osm.txt and fastighetskartan.txt).

    ./pullauta yourzipfile1.zip yourzipfile2.zip yourzipfile3.zip yourzipfile4.zip

For Finns: Karttapullautin render Maastotietokanta zip files (shape files) downloaded from the download site of Maanmittauslaitos without setting a configuration file. Just leave `vectorconf` parameter empty.

The png maps carry their print resolution. To print a map at right scale, you download for example IrfanView http://www.irfanview.com/ and open png map. Crop map if needed (Select area with mouse and Edit -> crop selection). Print using "Print size: Original Size from DPI". Like this your map should end up 1:10000 scale on paper.

#### Creating shape file from OSM file

You can download OSM files from Open Street Map website https://www.openstreetmap.org/export in a form of a .osm file extension. To convert this file in something that can be used by karttapullautin you'll need the GDAL ogr2ogr program (Download from https://gdal.org/en/latest/download.html)

Run the following commands in your terminal
```
ogr2ogr --config OSM_USE_CUSTOM_INDEXING NO -skipfailures -f "ESRI Shapefile" output_shapes map.osm -overwrite -t_srs EPSG:3067
zip -r -j map.shp.zip output_shapes/*
```

Replace `EPSG:3067` by the coordinates ESPG codename of that the LAZ file uses.

You will have a zip file `map.shp.zip` that you can use with karttapullautin.

#### Converting the internal XYZ format

Previously, Karttapullautin used regular text-based `.xyz` files to store the temporary files which could be opened and visualized by many external tools. But with the introduction of an internal (non-stable) binary format for increased performance and reduced disk usage, there is now a new command that can do the conversion into the previous format for you. This will, for example, convert the `xyztemp.xyz.bin` file into a regular `xyztemp.xyz` file (with one line per point) which can be opened by external tools:
```
./pullauta internal2xyz temp/xyztemp.xyz.bin temp/xyztemp.xyz
```
> Note: this also works for the binary `.hmap` files.

#### Converting the internal binary geometry format to DXF

Similar as the XYZ files mentioned above, Karttapullautin previously used regular text-based `.dxf` files to store the temporary geometry which could be opened and visualized by many external tools. But with the introduction of an internal (non-stable) binary format for increased performance and reduced disk usage, there is now a new command that can do the conversion into `DXF` for you. Example usage:
```
./pullauta bin2dxf temp/c2g.dxf.bin temp/c2g.dxf
```

There is also a configuration option `output_dxf` which when set to `1` will output regular `.dxf` files next to the binary files at the expense of higher disk usage and performance.

### Fine tuning the output

`pullauta` creates a `pullauta.ini` file if it doesn't already exists. Your settings are there. For the second run you can change settings as you wish. Experiment with small file to find best settings for your taste/terrain/lidar data.

For Ini file configuration explanation, see ini file comments.

To use another file instead of `pullauta.ini`, give it with the `--config` option. It works with every command, for a single file and for batch processing:

    ./pullauta --config forest.ini L3323H3.laz

The file must exist, and `pullauta.ini` is then neither created nor read. Relative paths in the file, like those of `lazfolder` and `vectorconf`, are relative to the directory you run `pullauta` in, not to the directory of the file.

### Re-processing steps again

When the process is done and you find there is too much green or too small cliffs, you can make parts of the process again with different parameters without having to do it all again. To re-generate only vegetation type from command line:

    ./pullauta makevege
    ./pullauta 

To make cliffs again:

    ./pullauta makecliffs xyztemp.xyz 1.0 1.15
    ./pullauta

### Vectors

In additon to the png raster map imges, Karttapullautin makes also vector contours and cliffs and also some raster vector files one might find intresting for mapping use. After the process you can find them in temp folder.

- `out2.dxf`: final contours with 2.5 m interval
- `dotknolls.dxf`: dot knolls and small U -depressions. Some are not rendered to png files for legibility reasons.
- `c1g.dxf`: small cliffs
- `c2g.dxf`: big cliffs
- `vegetation.png + vegetation.pgw`: generalized green/yellow as raster, same as at the background of final map png files.

For importing Maastotietokanta, try reading shape filed directly to your mapping app. Note that the `dxf` files need to be converted from the internal `.bin.dxf` format using the command `bin2dxf` as mentioned above.

### Batch processing

Karttapulautin can also batch process all las/las files + Maastotietokanta zips in a directory. To do it, turn batch processing on in ini file. configure your input file directory and output directory for map tiles. Copy your input files to input directory and run `./pullauta`. It starts processing las/laz files one by one until everything is done. If you have several cores 
in your CPU, you can make use of all of them to process multiple file at once. you can configure it with `processes` parameter in ini file. Note, processes parameter effects only batch mode, in normal mode it uses just one worker process. You will also need lots of RAM to process simultaneously several large laser files. To re-process tiles in bach mode you need to remove previous png files from output folder.

You can merge png files in output folder with Karttapullautin.

Without the depressions

    ./pullauta pngmerge 1

and depression versions

    ./pullauta pngmergedepr 1

vegetation backround images (if saved, there is parameter for saving there)

    ./pullauta pngmergevege

and vegetation background images with the undergrowth drawn on top (if saved, there is parameter for saving there)

    ./pullauta pngmergevegeundergrowth


The last paramameter (number) is scale factor. 2 reduces size to 50%, 4 to 25%, 20 to 5% and so on. Command writes out jpg and png versions. 
Note, you easily run out of memory if you try merging together too large area with too high resolution.

You can also merge dxf files (if saved, there is parameter for saving there)

    ./pullauta dxfmerge

By default `merged.dxf` leaves out the intermediate contours, which are only in `merged_contours.dxf`. Set `merge_dxf_full=1` in `pullauta.ini` to keep them in `merged.dxf` too.

### Note:

Some commands from the original perl karttapullatin that are either obsolete or not necessary for the map generation are not supported by this new rust version:  

They are:
  - `cliffgeneralize`
  - `ground`
  - `ground2`
  - `groundfix`
  - `makecliffsold`
  - `makeheight`
  - `vege`
  - `profile`
  - `xyzfixer`

If you need to run one of those, you must use the original perl script https://www.routegadget.net/karttapullautin/ or https://github.com/linville/kartta-pack for mac and linux


## Vector tiles (MVT / PMTiles)

***pullauta*** can also turn its output into **vector tiles** for web maps, without GeoJSON or any other intermediate step: contours, form lines, cliffs, knolls and
the vegetation (as polygons) of many sheets become one [PMTiles](https://github.com/protomaps/PMTiles) archive of Mapbox Vector Tiles (z14 and a lighter z13 overview).

1. In `pullauta.ini` set `vector_output = 1` (and `output_dxf = 0`): the PNG maps are skipped, and the layers (`.dxf.bin`), the vegetation raster and the water cells are written to the `temp` folder.
2. Run ***pullauta*** on every sheet, each in its own folder (or in batch mode with `savetempfolders = 1`).
3. Build the tiles from the folder of runs:

       ./pullauta vectortiles <run folder> <output folder> [--crs <name>] [--threads N] [--no-tile-files] [--overview-zoom N|none]

   `<run folder>` is a folder with one sub-folder per sheet (each with its `temp` folder), the `temp_<name>_dir` folders that batch mode saves with `savetempfolders = 1`, or a single run.
   `--crs` is the coordinate system of the laser data, any projected CRS in metres: an EPSG code (`3067`, `EPSG:25832`), a UTM zone (`utm33n`), or a PROJ string; the default is ETRS-TM35FIN (`tm35fin`).

The result is `map.pmtiles` and `metadata.json` (and `tiles/z/x/y.pbf` unless `--no-tile-files`). [examples/laz-to-pmtiles.sh](examples/laz-to-pmtiles.sh) runs the whole chain for a folder of LAZ files.
See [doc/vectortiles.md](doc/vectortiles.md) for the tile layers, the options, the coordinate systems and the measurements, and [doc/optimizations.md](doc/optimizations.md) for how the processing was sped up.

## Compiling ***pullauta*** from source code

1) You need first to install the rust toolchain.

 - See https://rustup.rs  

2) Then download the latest code at https://github.com/karttapullautin/karttapullautin/releases/latest

3) Finally compile it
   
    ```
    cargo build --release
    ```

    For maximum performance, it is recommended to compile targeting the native CPU by specifying the `target-cpu` flag. This makes sure that any instruction set extensions such as SIMD and FMA are used. This includes if your processor supports AVX, AVX2 and AVX512 (and NEON on ARM targets) as 
the default release binaries are compiled without these enabled to be as portable as possible. If you have a relatively recent CPU (eg. Intel `skylake` or later) you should instead compile like this:
    
    ```
    RUSTFLAGS="-C target-cpu=native" cargo build --release
    ```

4) The ***pullauta*** binary will be accessible in the `target/release/` directory. You can proceed and copy it to your desired directory.

## Credits

@jagge - Jarkko Ryyppö: Original developer of Karttapullautin

@rphlo - Raphaël Stefanini: Developer who ported Karttapullautin from Perl to Rust

@antbern - Anton Berneving: Developer responsible for multiple optimizations after the Rust port
