//! FAA chart list, crop boundaries and FAA quirks.
//!
//! So far this holds, for each chart, where the FAA serves it and its crop
//! boundary. An FAA chart file shows more than the chart: a legend, tables
//! and notes around it, and sometimes an inset map printed over it. Only
//! the chart's main body is georeferenced. A [`Boundary`] says which part
//! of a file is that body. A [`Served`] says how to ask the FAA for the
//! chart's edition in effect and for the next one, and what [`Kind`] of
//! chart it is. The crate asks nothing itself: it has no network code. A
//! [`Sheet`] says how large the file was that the boundary was measured on,
//! and where it lay, so that a later edition's file can be held against it.
//!
//! The charts are kept in `charts.txt`, which is built into the crate and
//! explains its own format. [`chart_named`] finds a chart by the name of
//! its file, [`charts`] gives the whole list, and [`parse`] reads the same
//! format from any text.
//!
//! The list also holds regions. A [`Region`] is a set of charts that are
//! shown as one map, with the order in which they lie over one another.
//! [`regions`] gives the built-in ones, and [`parse_with_regions`] reads the
//! charts and the regions of any text.
//!
//! Positions are longitudes and latitudes in degrees on the chart's own
//! geographic system, with west and south negative.

use std::fmt;

/// The list that is built into the crate.
const CHARTS: &str = include_str!("../charts.txt");

/// The FAA's lookup service for chart editions. It answers without
/// credentials.
const LOOKUP_SERVICE: &str = "https://external-api.faa.gov/apra";

/// The highest zoom that a region's overview may reach.
const MOST_ZOOM: u8 = 30;

/// One chart of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    /// The name of the chart's file as the FAA publishes it, without the
    /// ending. For example `Washington SEC`.
    pub name: String,
    /// Where the FAA serves the chart, if the list says.
    pub served: Option<Served>,
    /// The file the boundary was measured on, if the list says.
    pub sheet: Option<Sheet>,
    pub boundary: Boundary,
}

/// Where the FAA serves a chart. The folder at the start of the lookup also
/// says what kind of chart it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Served {
    /// The part of the address of the FAA's lookup service that names the
    /// chart. For example `vfr/sectional/chart?geoname=Washington`.
    pub lookup: String,
    /// The name of the zip file the chart comes in, without the ending. For
    /// example `Washington`.
    pub zip: String,
    /// The chart's short name, if the list gives one: lower case letters,
    /// digits and dashes. A zip file may hold more than one chart, and then
    /// each needs a name of its own. For example `western-aleutian-islands-east`.
    pub short: Option<String>,
}

impl Served {
    /// The address that asks the FAA's lookup service for the chart's
    /// edition in effect. The answer is JSON: the edition's number and
    /// date, and the address of a zip file. For some kinds of chart it
    /// lists several zip files, and the chart's is the one named
    /// [`zip`](Served::zip).
    pub fn lookup_address(&self) -> String {
        format!(
            "{LOOKUP_SERVICE}/{}&edition=current&format=tiff",
            self.lookup
        )
    }

    /// The address that asks the FAA's lookup service for the edition that
    /// comes after the one in effect. The answer is JSON, with that
    /// edition's number and date.
    pub fn next_lookup_address(&self) -> String {
        format!("{LOOKUP_SERVICE}/{}&edition=next&format=tiff", self.lookup)
    }

    /// What kind of chart it is, from the folder at the start of
    /// [`lookup`](Served::lookup): `vfr/sectional/` for a sectional,
    /// `vfr/tac/` for a terminal area chart, and `enroute/` with
    /// `seriesType=low` in the query for an IFR enroute low chart. `None`
    /// for any other folder, and for an enroute chart of another series.
    pub fn kind(&self) -> Option<Kind> {
        let low = || {
            self.lookup
                .split_once('?')
                .is_some_and(|(_, query)| query.split('&').any(|part| part == "seriesType=low"))
        };
        if self.lookup.starts_with("vfr/sectional/") {
            Some(Kind::Sectional)
        } else if self.lookup.starts_with("vfr/tac/") {
            Some(Kind::TerminalArea)
        } else if self.lookup.starts_with("enroute/") && low() {
            Some(Kind::EnrouteLow)
        } else {
            None
        }
    }

    /// A short name for the chart, fit for a file name or a command line:
    /// the name the list gives, or else the zip file's name in lower case,
    /// with dashes for underscores. For example `baltimore-washington-tac`.
    pub fn short_name(&self) -> String {
        match &self.short {
            Some(short) => short.clone(),
            None => self.zip.to_ascii_lowercase().replace('_', "-"),
        }
    }
}

/// What kind of chart a chart is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A sectional chart.
    Sectional,
    /// A terminal area chart.
    TerminalArea,
    /// An IFR enroute low chart.
    EnrouteLow,
}

impl Kind {
    /// The kind in one word, fit for a file: `sectional`, `terminal-area`
    /// or `enroute-low`.
    pub fn name(self) -> &'static str {
        match self {
            Kind::Sectional => "sectional",
            Kind::TerminalArea => "terminal-area",
            Kind::EnrouteLow => "enroute-low",
        }
    }
}

/// The file a chart's boundary was measured on: how large it is, and where
/// it lies.
///
/// A boundary is measured on one edition of a chart and used for the later
/// ones. That holds only while the FAA lays the sheet out the same. A file
/// of another size, or one whose corners lie elsewhere, is a sign that it
/// has not, and that the boundary is to be looked at again. The same size
/// and place do not prove that the boundary holds: an inset can move within
/// a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    /// The file's width in pixels.
    pub width: u32,
    /// The file's height in pixels.
    pub height: u32,
    /// Where the file's four corners lie: the upper left, the upper right,
    /// the lower right and the lower left, each as `[longitude, latitude]`.
    /// A corner is the outer corner of the pixel there, not its center.
    pub corners: [[f64; 2]; 4],
}

impl Sheet {
    /// How far a corner may lie from where it was measured and still count
    /// as the same place, in degrees of longitude and of latitude. That is
    /// about a meter on the ground, or less.
    pub const TOLERANCE: f64 = 0.00001;

    /// Whether another file has this one's size and lies in the same place.
    pub fn same_as(&self, other: &Sheet) -> bool {
        self.width == other.width
            && self.height == other.height
            && self.farthest_corner(other) <= Self::TOLERANCE
    }

    /// The farthest that a corner of another file lies from the same corner
    /// of this one, in degrees, with longitude and latitude each taken by
    /// itself. Infinite if a corner has no place.
    pub fn farthest_corner(&self, other: &Sheet) -> f64 {
        let mut farthest = 0.0f64;
        for (here, there) in self.corners.iter().zip(&other.corners) {
            for (a, b) in here.iter().zip(there) {
                let apart = (a - b).abs();
                if !apart.is_finite() {
                    return f64::INFINITY;
                }
                farthest = farthest.max(apart);
            }
        }
        farthest
    }
}

/// The sheet as its line in `charts.txt`, with the corners to a millionth of
/// a degree.
impl fmt::Display for Sheet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "sheet {} {}", self.width, self.height)?;
        for [longitude, latitude] in &self.corners {
            write!(f, ", {longitude:.6} {latitude:.6}")?;
        }
        Ok(())
    }
}

/// A set of charts that are shown as one map.
///
/// The charts lie over one another in the order of [`charts`](Region::charts):
/// the first lies at the bottom, and each later one over those before it.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    /// The region's name: lower case letters, digits and dashes, starting
    /// with a letter. For example `lower-48`.
    pub name: String,
    /// The top zoom of the region's overview file, a file that holds the
    /// region's charts merged, at the low zooms. From 0 to 30.
    pub overview: u8,
    /// The names of the region's charts, the bottom one first. Each is the
    /// name of a chart of the list, as [`Chart::name`] has it.
    pub charts: Vec<String>,
}

impl Region {
    /// The short names of the region's charts, the bottom one first, as
    /// [`Served::short_name`] gives them for the charts of `list`. `None` if
    /// `list` lacks one of the region's charts, or does not say where one is
    /// served. A region lacks nothing in the list that was read with it.
    pub fn short_names(&self, list: &[Chart]) -> Option<Vec<String>> {
        self.charts
            .iter()
            .map(|name| {
                let chart = list
                    .iter()
                    .find(|chart| chart.name.eq_ignore_ascii_case(name))?;
                Some(chart.served.as_ref()?.short_name())
            })
            .collect()
    }
}

/// The part of a chart file that is the chart's main body.
///
/// It is the area between up to four limits and, if one is given, within
/// a body, less any cut-outs. A limit that is `None` leaves that side as
/// the file has it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Boundary {
    /// The western limit, a longitude.
    pub west: Option<f64>,
    /// The southern limit, a latitude.
    pub south: Option<f64>,
    /// The eastern limit, a longitude.
    pub east: Option<f64>,
    /// The northern limit, a latitude.
    pub north: Option<f64>,
    /// The body as a shape of its own, for a chart whose body does not end
    /// along lines of longitude and latitude: a polygon, given by its
    /// corners in order as `[longitude, latitude]`. The last corner joins
    /// the first. `None` when the limits alone say where the body ends.
    pub body: Option<Vec<[f64; 2]>>,
    /// Areas that are not part of the body, such as an inset map or blank
    /// paper along an edge. Each is a polygon, given by its corners in
    /// order as `[longitude, latitude]`. The last corner joins the first.
    /// A cut-out may reach past the limits.
    pub cutouts: Vec<Vec<[f64; 2]>>,
}

/// Why a chart list could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct Error {
    /// The line at fault, counted from one.
    pub line: usize,
    /// What is wrong with it.
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for Error {}

/// The charts that are built into the crate.
pub fn charts() -> Vec<Chart> {
    parse(CHARTS).expect("a test reads the built-in list")
}

/// The built-in chart whose file has this name, without the ending. Upper
/// and lower case count as the same. `None` when the list has no such chart.
pub fn chart_named(name: &str) -> Option<Chart> {
    charts()
        .into_iter()
        .find(|chart| chart.name.eq_ignore_ascii_case(name))
}

/// The regions that are built into the crate.
pub fn regions() -> Vec<Region> {
    parse_with_regions(CHARTS)
        .expect("a test reads the built-in list")
        .1
}

/// Reads a chart list in the format that `charts.txt` describes, and gives
/// its charts. Its regions are read too, so that a mistake in one is an
/// error, but [`parse_with_regions`] is what gives them.
pub fn parse(text: &str) -> Result<Vec<Chart>, Error> {
    parse_with_regions(text).map(|(charts, _)| charts)
}

/// Reads a chart list in the format that `charts.txt` describes, and gives
/// its charts and its regions, each in the order of the text.
pub fn parse_with_regions(text: &str) -> Result<(Vec<Chart>, Vec<Region>), Error> {
    let mut charts: Vec<Chart> = Vec::new();
    let mut regions: Vec<Draft> = Vec::new();
    // Whether the lines that follow belong to the last region, and not to
    // the last chart.
    let mut in_region = false;
    for (index, line) in text.lines().enumerate() {
        let fail = |message: String| Error {
            line: index + 1,
            message,
        };
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (word, rest) = match line.split_once(char::is_whitespace) {
            Some((word, rest)) => (word, rest.trim()),
            None => (line, ""),
        };
        if word == "chart" {
            if rest.is_empty() {
                return Err(fail("a chart needs a name".to_string()));
            }
            if charts
                .iter()
                .any(|chart| chart.name.eq_ignore_ascii_case(rest))
            {
                return Err(fail(format!("the chart {rest} is listed twice")));
            }
            charts.push(Chart {
                name: rest.to_string(),
                served: None,
                sheet: None,
                boundary: Boundary::default(),
            });
            in_region = false;
            continue;
        }
        if word == "region" {
            region_name(rest).map_err(fail)?;
            if regions.iter().any(|region| region.name == rest) {
                return Err(fail(format!("the region {rest} is listed twice")));
            }
            regions.push(Draft {
                line: index + 1,
                name: rest.to_string(),
                overview: None,
                charts: Vec::new(),
            });
            in_region = true;
            continue;
        }
        if in_region && let Some(region) = regions.last_mut() {
            region.read(word, rest, index + 1).map_err(fail)?;
            continue;
        }
        if word == "overview" || word == "charts" {
            return Err(fail(if charts.is_empty() {
                format!("\"{word}\" comes before any region")
            } else {
                format!("\"{word}\" is a region's line, not a chart's")
            }));
        }
        let Some(chart) = charts.last_mut() else {
            return Err(fail(format!("\"{word}\" comes before any chart")));
        };
        if word == "served" {
            let served = served(rest).map_err(fail)?;
            let short = served.short_name();
            if chart.served.replace(served).is_some() {
                return Err(fail("where it is served is given twice".to_string()));
            }
            // Files are named by the short name, so each chart has its own.
            let earlier = &charts[..charts.len() - 1];
            if let Some(other) = earlier.iter().find(|other| {
                other
                    .served
                    .as_ref()
                    .is_some_and(|served| served.short_name() == short)
            }) {
                return Err(fail(format!(
                    "the short name \"{short}\" is the short name of the chart {} too",
                    other.name
                )));
            }
            continue;
        }
        if word == "sheet" {
            let sheet = sheet(rest).map_err(fail)?;
            if chart.sheet.replace(sheet).is_some() {
                return Err(fail("the sheet is given twice".to_string()));
            }
            continue;
        }
        let boundary = &mut chart.boundary;
        match word {
            "west" | "east" => {
                let value = number(rest, 180.0).map_err(fail)?;
                let side = if word == "west" {
                    &mut boundary.west
                } else {
                    &mut boundary.east
                };
                if side.replace(value).is_some() {
                    return Err(fail(format!("the {word} limit is given twice")));
                }
                if let (Some(west), Some(east)) = (boundary.west, boundary.east)
                    && west >= east
                {
                    return Err(fail("the west limit is not west of the east".to_string()));
                }
            }
            "south" | "north" => {
                let value = number(rest, 90.0).map_err(fail)?;
                let side = if word == "south" {
                    &mut boundary.south
                } else {
                    &mut boundary.north
                };
                if side.replace(value).is_some() {
                    return Err(fail(format!("the {word} limit is given twice")));
                }
                if let (Some(south), Some(north)) = (boundary.south, boundary.north)
                    && south >= north
                {
                    return Err(fail(
                        "the south limit is not south of the north".to_string(),
                    ));
                }
            }
            "cutout" => boundary
                .cutouts
                .push(corners(rest, "cut-out").map_err(fail)?),
            "body" => {
                let body = corners(rest, "body").map_err(fail)?;
                if boundary.body.replace(body).is_some() {
                    return Err(fail("the body is given twice".to_string()));
                }
            }
            _ => return Err(fail(format!("\"{word}\" is not a word of this format"))),
        }
    }
    let regions = regions
        .into_iter()
        .map(|region| region.finish(&charts))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((charts, regions))
}

/// A region as far as it has been read. Its charts are looked up when the
/// whole text has been read, because their entries may come after it.
struct Draft {
    /// The line it starts on.
    line: usize,
    name: String,
    overview: Option<u8>,
    /// Each chart's name as the region has it, and the line it is on.
    charts: Vec<(String, usize)>,
}

impl Draft {
    /// Reads one line of the region's entry.
    fn read(&mut self, word: &str, rest: &str, line: usize) -> Result<(), String> {
        match word {
            "overview" => {
                if self.overview.replace(zoom(rest)?).is_some() {
                    return Err("the overview is given twice".to_string());
                }
            }
            "charts" => {
                for name in rest.split(',').map(str::trim) {
                    if name.is_empty() {
                        return Err("\"charts\" needs names of charts, with commas between them"
                            .to_string());
                    }
                    if self
                        .charts
                        .iter()
                        .any(|(other, _)| other.eq_ignore_ascii_case(name))
                    {
                        return Err(format!("the chart {name} is named twice in the region"));
                    }
                    self.charts.push((name.to_string(), line));
                }
            }
            "served" | "sheet" | "west" | "south" | "east" | "north" | "body" | "cutout" => {
                return Err(format!("\"{word}\" is a chart's line, not a region's"));
            }
            _ => return Err(format!("\"{word}\" is not a word of this format")),
        }
        Ok(())
    }

    /// The region, once `charts` holds every chart of the text.
    fn finish(self, charts: &[Chart]) -> Result<Region, Error> {
        let fail = |line: usize, message: String| Error { line, message };
        let Some(overview) = self.overview else {
            let message = format!("the region {} has no overview", self.name);
            return Err(fail(self.line, message));
        };
        if self.charts.len() < 2 {
            let message = format!("the region {} needs two charts or more", self.name);
            return Err(fail(self.line, message));
        }
        let mut names = Vec::with_capacity(self.charts.len());
        for (name, line) in self.charts {
            let Some(chart) = charts
                .iter()
                .find(|chart| chart.name.eq_ignore_ascii_case(&name))
            else {
                return Err(fail(line, format!("the chart {name} is not in the list")));
            };
            // A region's files are named by its charts' short names.
            if chart.served.is_none() {
                let message = format!(
                    "the chart {} has no \"served\" line, which a region's chart needs",
                    chart.name
                );
                return Err(fail(line, message));
            }
            names.push(chart.name.clone());
        }
        Ok(Region {
            name: self.name,
            overview,
            charts: names,
        })
    }
}

/// Checks a region's name: lower case letters, digits and dashes, starting
/// with a letter.
fn region_name(text: &str) -> Result<(), String> {
    if text.is_empty() {
        return Err("a region needs a name".to_string());
    }
    let lower = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if !text.starts_with(|c: char| c.is_ascii_lowercase()) || !text.chars().all(lower) {
        return Err(format!(
            "the region's name \"{text}\" is not lower case letters, digits and dashes, starting with a letter"
        ));
    }
    Ok(())
}

/// The top zoom of an overview file.
fn zoom(text: &str) -> Result<u8, String> {
    match text.parse::<u8>() {
        Ok(zoom) if zoom <= MOST_ZOOM => Ok(zoom),
        _ => Err(format!("\"{text}\" is not a zoom from 0 to {MOST_ZOOM}")),
    }
}

/// Where a chart is served: the lookup, the zip file's name and, if there is
/// one, the chart's short name.
fn served(text: &str) -> Result<Served, String> {
    let mut words = text.split_whitespace();
    let (Some(lookup), Some(zip), short, None) =
        (words.next(), words.next(), words.next(), words.next())
    else {
        return Err(
            "\"served\" needs a lookup and a zip file's name, and may have a short name"
                .to_string(),
        );
    };
    // The lookup is completed with more of a query, and the zip file's
    // name becomes part of file names.
    if !lookup.contains('?') {
        return Err(format!("the lookup \"{lookup}\" has no question mark"));
    }
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if !zip.chars().all(plain) {
        return Err(format!(
            "the zip file's name \"{zip}\" has more than letters, digits, dashes and underscores"
        ));
    }
    // The short name is a file name too, and is not made from the zip's.
    let lower = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if let Some(short) = short
        && !short.chars().all(lower)
    {
        return Err(format!(
            "the short name \"{short}\" has more than lower case letters, digits and dashes"
        ));
    }
    Ok(Served {
        lookup: lookup.to_string(),
        zip: zip.to_string(),
        short: short.map(str::to_string),
    })
}

/// The file a boundary was measured on: its width and height in pixels,
/// then its four corners, with commas between the parts.
fn sheet(text: &str) -> Result<Sheet, String> {
    let needs = "\"sheet\" needs a width and a height, then four corners";
    let (size, places) = text.split_once(',').ok_or(needs)?;
    let mut words = size.split_whitespace();
    let (Some(width), Some(height), None) = (words.next(), words.next(), words.next()) else {
        return Err(needs.to_string());
    };
    let pixels = |text: &str| match text.parse::<u32>() {
        Ok(pixels) if pixels > 0 => Ok(pixels),
        _ => Err(format!("\"{text}\" is not a number of pixels")),
    };
    let (width, height) = (pixels(width)?, pixels(height)?);
    if places.split(',').count() != 4 {
        return Err(needs.to_string());
    }
    let corners: [[f64; 2]; 4] = corners(places, "sheet")?
        .try_into()
        .map_err(|_| needs.to_string())?;
    Ok(Sheet {
        width,
        height,
        corners,
    })
}

/// One number of degrees, no farther from zero than `most`.
fn number(text: &str, most: f64) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(value) if value.abs() <= most => Ok(value),
        Ok(_) => Err(format!("{text} is outside -{most} to {most} degrees")),
        Err(_) => Err(format!("\"{text}\" is not a number")),
    }
}

/// The corners of a cut-out or a body: pairs of numbers with commas between
/// them. `what` names it in a message.
fn corners(text: &str, what: &str) -> Result<Vec<[f64; 2]>, String> {
    let mut corners = Vec::new();
    for corner in text.split(',') {
        let mut numbers = corner.split_whitespace();
        match (numbers.next(), numbers.next(), numbers.next()) {
            (Some(longitude), Some(latitude), None) => {
                corners.push([number(longitude, 180.0)?, number(latitude, 90.0)?]);
            }
            _ => {
                return Err(format!(
                    "the corner \"{}\" is not a longitude and a latitude",
                    corner.trim()
                ));
            }
        }
    }
    if corners.len() < 3 {
        return Err(format!("a {what} needs three corners or more"));
    }
    Ok(corners)
}

#[cfg(test)]
mod tests {
    use super::{
        Boundary, Chart, Kind, Region, Served, Sheet, chart_named, charts, parse,
        parse_with_regions, regions,
    };

    #[test]
    fn the_built_in_list_has_the_washington_sectional() {
        let chart = chart_named("Washington SEC").expect("the chart is listed");
        assert_eq!(chart.name, "Washington SEC");
        assert_eq!(chart.boundary.west, Some(-79.0));
        assert_eq!(chart.boundary.south, Some(36.0));
        // The chart is printed to the paper's edge on these two sides.
        assert_eq!(chart.boundary.east, None);
        assert_eq!(chart.boundary.north, None);
        // The blank paper along the north and east edges, which reaches
        // past the south limit, and the Norfolk inset, which lies inside
        // the limits.
        assert_eq!(chart.boundary.cutouts.len(), 2);
        assert_eq!(chart.boundary.cutouts[0].len(), 17);
        assert_eq!(chart.boundary.cutouts[1].len(), 10);
        for [longitude, latitude] in &chart.boundary.cutouts[1] {
            assert!(*longitude > -79.0 && *latitude > 36.0);
        }
    }

    #[test]
    fn the_built_in_list_has_the_other_sample_charts() {
        // Point Barrow is built like Washington: two limits and a cut-out
        // for blank paper.
        let chart = chart_named("Point Barrow SEC").expect("the chart is listed");
        assert_eq!(chart.boundary.west, Some(-157.0));
        assert_eq!(chart.boundary.south, Some(68.0));
        assert_eq!((chart.boundary.east, chart.boundary.north), (None, None));
        assert!(chart.boundary.body.is_none());
        assert_eq!(chart.boundary.cutouts.len(), 1);

        // So is New York, Washington's neighbor to the north. Its blank
        // paper is one column of pixels along the east edge.
        let chart = chart_named("New York SEC").expect("the chart is listed");
        assert_eq!(chart.boundary.west, Some(-77.0));
        assert_eq!(chart.boundary.south, Some(40.0));
        assert_eq!((chart.boundary.east, chart.boundary.north), (None, None));
        assert!(chart.boundary.body.is_none());
        assert_eq!(chart.boundary.cutouts.len(), 1);
        assert_eq!(chart.boundary.cutouts[0].len(), 44);

        // The others have a body of their own and nothing else.
        for (name, corners) in [
            ("Hawaiian Islands SEC", 112),
            ("Baltimore-Washington TAC", 76),
            ("ENR_L34", 157),
        ] {
            let chart = chart_named(name).expect("the chart is listed");
            let boundary = chart.boundary;
            assert_eq!(
                boundary.body.as_ref().map(Vec::len),
                Some(corners),
                "{name}"
            );
            assert!(boundary.cutouts.is_empty(), "{name}");
            assert_eq!(
                (boundary.west, boundary.south, boundary.east, boundary.north),
                (None, None, None, None),
                "{name}"
            );
        }
        assert_eq!(charts().len(), 125);
    }

    #[test]
    fn the_built_in_list_has_the_first_sectionals_beyond_the_sample_set() {
        // Each is built like Washington: a border line in the west and in
        // the south, and one cut-out for what lies beyond the chart in
        // the north and east. Jacksonville is printed to the sheet's edge
        // there, and its two cut-outs are its insets.
        for (name, west, south, cutouts) in [
            ("Charlotte SEC", -82.0, 32.0, 1),
            ("Cincinnati SEC", -85.0, 36.0, 1),
            ("Detroit SEC", -85.0, 40.0, 1),
            ("Atlanta SEC", -88.0, 32.0, 1),
            ("Jacksonville SEC", -85.0, 28.0, 2),
        ] {
            let chart = chart_named(name).expect("the chart is listed");
            let boundary = chart.boundary;
            assert_eq!(boundary.west, Some(west), "{name}");
            assert_eq!(boundary.south, Some(south), "{name}");
            assert_eq!((boundary.east, boundary.north), (None, None), "{name}");
            assert!(boundary.body.is_none(), "{name}");
            assert_eq!(boundary.cutouts.len(), cutouts, "{name}");
        }
    }

    #[test]
    fn the_built_in_list_has_the_second_group_of_sectionals() {
        // Built like the first group, each with one cut-out. New Orleans
        // is printed to the sheet's edge, and its cut-out is a diagram
        // printed over the chart. Miami's body is not a rectangle: a part
        // of it reaches up to a border line in the north, which is a
        // limit, and its cut-out takes away what lies beside that part.
        for (name, west, south, north) in [
            ("Halifax SEC", -69.0, 44.0, None),
            ("Montreal SEC", -77.0, 44.0, None),
            ("Lake Huron SEC", -85.0, 44.0, None),
            ("Green Bay SEC", -93.0, 44.0, None),
            ("Chicago SEC", -93.0, 40.0, None),
            ("St Louis SEC", -91.0, 36.0, None),
            ("Memphis SEC", -95.0, 32.0, None),
            ("New Orleans SEC", -91.0, 28.0, None),
            ("Miami SEC", -83.0, 24.0, Some(28.5)),
        ] {
            let chart = chart_named(name).expect("the chart is listed");
            let boundary = chart.boundary;
            assert_eq!(boundary.west, Some(west), "{name}");
            assert_eq!(boundary.south, Some(south), "{name}");
            assert_eq!(boundary.north, north, "{name}");
            assert_eq!(boundary.east, None, "{name}");
            assert!(boundary.body.is_none(), "{name}");
            assert_eq!(boundary.cutouts.len(), 1, "{name}");
        }
    }

    #[test]
    fn the_built_in_list_has_the_third_group_of_sectionals() {
        // Built like the second group: a border line in the west and, but
        // for two, in the south, and a cut-out for what lies beyond the
        // chart in the north and east. Brownsville is printed to the
        // sheet's east edge, so its cut-out is on the north side only.
        // Twin Cities and Billings have no border line in the south: their
        // bodies end at a black frame line, which follows no parallel, and
        // a second cut-out takes away all that lies south of it.
        for (name, west, south, cutouts) in [
            ("Omaha SEC", -101.0, Some(40.0), 1),
            ("Kansas City SEC", -97.0, Some(36.0), 1),
            ("Wichita SEC", -104.0, Some(36.0), 1),
            ("Dallas-Ft Worth SEC", -102.0, Some(32.0), 1),
            ("Houston SEC", -97.0, Some(28.0), 1),
            ("San Antonio SEC", -103.0, Some(28.0), 1),
            ("Brownsville SEC", -103.0, Some(24.0), 1),
            ("Cheyenne SEC", -109.0, Some(40.0), 1),
            ("Twin Cities SEC", -101.0, None, 2),
            ("Billings SEC", -109.0, None, 2),
        ] {
            let chart = chart_named(name).expect("the chart is listed");
            let boundary = chart.boundary;
            assert_eq!(boundary.west, Some(west), "{name}");
            assert_eq!(boundary.south, south, "{name}");
            assert_eq!((boundary.east, boundary.north), (None, None), "{name}");
            assert!(boundary.body.is_none(), "{name}");
            assert_eq!(boundary.cutouts.len(), cutouts, "{name}");
        }
    }

    #[test]
    fn the_built_in_list_has_the_fourth_group_of_sectionals() {
        // Built like the third group: a border line in the west and, but
        // for five, in the south, and cut-outs for what lies beyond the
        // chart. Great Falls, Seattle, Las Vegas and Denver have no border
        // line in the south: their bodies end at a black frame line, and a
        // cut-out takes away all that lies south of it. Phoenix has none
        // either: its body runs down to a straight edge of the tint, and a
        // cut-out takes the blank paper there. San Francisco, Los Angeles
        // and Phoenix have a frame line along the north, which a cut-out
        // follows. Las Vegas is printed to the sheet's edge in the north
        // and east, so it has the cut-out in the south only, and Salt Lake
        // City is printed to the edge on both sides and has none. Los
        // Angeles has two more, for its legend and an inset.
        for (name, west, south, cutouts) in [
            ("Great Falls SEC", -117.0, None, 2),
            ("Seattle SEC", -125.0, None, 2),
            ("Klamath Falls SEC", -125.0, Some(40.0), 1),
            ("San Francisco SEC", -125.0, Some(36.0), 1),
            ("Los Angeles SEC", -122.0, Some(32.0), 3),
            ("Las Vegas SEC", -118.0, None, 1),
            ("Salt Lake City SEC", -117.0, Some(40.0), 0),
            ("Denver SEC", -111.0, None, 2),
            ("Albuquerque SEC", -109.0, Some(32.0), 1),
            ("Phoenix SEC", -116.0, None, 2),
            ("El Paso SEC", -109.0, Some(28.0), 1),
        ] {
            let chart = chart_named(name).expect("the chart is listed");
            let boundary = chart.boundary;
            assert_eq!(boundary.west, Some(west), "{name}");
            assert_eq!(boundary.south, south, "{name}");
            assert_eq!((boundary.east, boundary.north), (None, None), "{name}");
            assert!(boundary.body.is_none(), "{name}");
            assert_eq!(boundary.cutouts.len(), cutouts, "{name}");
        }
    }

    #[test]
    fn the_built_in_list_has_the_fifth_group_of_sectionals() {
        // Built like the fourth group: a border line in the west and, but
        // for three, in the south, and cut-outs for what lies beyond the
        // chart. Four west limits lie on a half degree and not on a whole
        // one: 171 30 W for Cape Lisburne and Nome, 151 30 W for Anchorage
        // and 152 30 W for Seward. Bethel, Seward and Cold Bay have no
        // border line in the south: their bodies end at a black frame
        // line, and a cut-out takes away all that lies south of it. Each
        // chart has a cut-out for the blank paper along its north and east
        // sides, but Nome and Dawson, whose north side is left as it is,
        // have it along the east side only. Nome has one more cut-out, for
        // a panel, Juneau three, for an inset and two panels, Ketchikan and
        // Kodiak one each, and Dutch Harbor two, for insets.
        for (name, west, south, cutouts) in [
            ("Cape Lisburne SEC", -171.5, Some(68.0), 1),
            ("Nome SEC", -171.5, Some(64.0), 2),
            ("Fairbanks SEC", -158.0, Some(64.0), 1),
            ("Dawson SEC", -145.0, Some(64.0), 1),
            ("Bethel SEC", -173.0, None, 2),
            ("McGrath SEC", -162.0, Some(60.0), 1),
            ("Anchorage SEC", -151.5, Some(60.0), 1),
            ("Seward SEC", -152.5, None, 2),
            ("Juneau SEC", -141.0, Some(56.0), 4),
            ("Ketchikan SEC", -139.0, Some(52.0), 2),
            ("Kodiak SEC", -162.0, Some(56.0), 2),
            ("Cold Bay SEC", -164.0, None, 2),
            ("Dutch Harbor SEC", -173.0, Some(52.0), 3),
        ] {
            let chart = chart_named(name).expect("the chart is listed");
            let boundary = chart.boundary;
            assert_eq!(boundary.west, Some(west), "{name}");
            assert_eq!(boundary.south, south, "{name}");
            assert_eq!((boundary.east, boundary.north), (None, None), "{name}");
            assert!(boundary.body.is_none(), "{name}");
            assert_eq!(boundary.cutouts.len(), cutouts, "{name}");
        }
    }

    #[test]
    fn the_built_in_list_has_the_terminal_area_charts() {
        // The terminal area charts beyond the sample chart. Each has a body of
        // its own, which is its black frame, and nothing else, as the
        // Baltimore-Washington chart has, but for the Florida Keys inset on
        // Miami, which is cut out, and the inset and three route diagrams on
        // Puerto Rico-VI, which are cut out too. The numbers are those of the
        // entries in charts.txt, which were measured on edition 7 of each
        // chart: the body's corners, the corners of each cut-out it has, in
        // the order of the entry, the sheet's size in pixels, and the name of
        // the FAA's zip file, written as the FAA's lookup service gives it.
        type Row = (
            &'static str,
            usize,
            &'static [usize],
            (u32, u32),
            &'static str,
        );
        let table: &[Row] = &[
            ("Boston TAC", 70, &[], (12478, 8969), "Boston_TAC"),
            ("New York TAC", 58, &[], (12027, 6222), "New_York_TAC"),
            (
                "Philadelphia TAC",
                48,
                &[],
                (10203, 8515),
                "PHILADELPHIA_TAC",
            ),
            ("Pittsburgh TAC", 46, &[], (9554, 6136), "PITTSBURGH_TAC"),
            ("Charlotte TAC", 58, &[], (9019, 7544), "CHARLOTTE_TAC"),
            ("Atlanta TAC", 58, &[], (9035, 7641), "ATLANTA_TAC"),
            ("Cleveland TAC", 46, &[], (9605, 6234), "CLEVELAND_TAC"),
            ("Detroit TAC", 56, &[], (10503, 7502), "Detroit_TAC"),
            ("Cincinnati TAC", 64, &[], (9019, 8784), "CINCINNATI_TAC"),
            ("Chicago TAC", 46, &[], (9015, 6068), "Chicago_TAC"),
            ("St Louis TAC", 46, &[], (9141, 6329), "St_Louis_TAC"),
            ("Kansas City TAC", 58, &[], (11054, 7662), "Kansas_City_TAC"),
            (
                "Minneapolis-St Paul TAC",
                46,
                &[],
                (10696, 6151),
                "Minneapolis-St_Paul_TAC",
            ),
            ("Memphis TAC", 58, &[], (11132, 7597), "MEMPHIS_TAC"),
            ("New Orleans TAC", 52, &[], (10513, 6098), "New_Orleans_TAC"),
            (
                "Dallas-Ft Worth TAC",
                76,
                &[],
                (12011, 8738),
                "Dallas-Ft_Worth_TAC",
            ),
            ("Houston TAC", 60, &[], (9067, 8140), "Houston_TAC"),
            ("Tampa TAC", 52, &[], (8995, 7747), "TAMPA-ORLANDO_TAC"),
            ("Orlando TAC", 66, &[], (11839, 7806), "TAMPA-ORLANDO_TAC"),
            ("Miami TAC", 72, &[26], (10552, 8984), "MIAMI_TAC"),
            (
                "Anchorage TAC",
                60,
                &[],
                (13546, 6067),
                "ANCHORAGE-FAIRBANKS_TAC",
            ),
            (
                "Fairbanks TAC",
                58,
                &[],
                (11259, 6092),
                "ANCHORAGE-FAIRBANKS_TAC",
            ),
            (
                "Puerto Rico-VI TAC",
                90,
                &[8, 18, 16, 25],
                (17871, 6195),
                "Puerto_Rico-VI_TAC",
            ),
            ("Denver TAC", 58, &[], (9027, 8704), "DENVER_TAC"),
            ("Colorado Springs TAC", 66, &[], (11710, 8603), "DENVER_TAC"),
            (
                "Salt Lake City TAC",
                58,
                &[],
                (10489, 7619),
                "Salt_Lake_City_TAC",
            ),
            ("Las Vegas TAC", 52, &[], (10565, 6251), "Las_Vegas_TAC"),
            ("Phoenix TAC", 58, &[], (10518, 7548), "PHOENIX_TAC"),
            ("Los Angeles TAC", 66, &[], (16501, 6040), "Los_Angeles_TAC"),
            ("San Diego TAC", 54, &[], (12103, 6175), "San_Diego_TAC"),
            (
                "San Francisco TAC",
                56,
                &[],
                (10493, 7265),
                "San_Francisco_TAC",
            ),
            ("Seattle TAC", 52, &[], (9306, 7708), "SEATTLE_TAC"),
            ("Portland TAC", 36, &[], (6056, 7626), "SEATTLE_TAC"),
        ];
        for &(name, corners, cutout, size, zip) in table {
            let chart = chart_named(name).expect("the chart is listed");
            let boundary = &chart.boundary;
            assert_eq!(
                boundary.body.as_ref().map(Vec::len),
                Some(corners),
                "{name}"
            );
            // The cut-outs, as many as the entry has, each with this many
            // corners, in the order of the entry.
            let cutouts: Vec<usize> = boundary.cutouts.iter().map(Vec::len).collect();
            assert_eq!(cutouts, cutout, "{name}");
            assert_eq!(
                (boundary.west, boundary.south, boundary.east, boundary.north),
                (None, None, None, None),
                "{name}"
            );
            let sheet = chart.sheet.as_ref().expect(name);
            assert_eq!((sheet.width, sheet.height), size, "{name}");
            let served = chart.served.as_ref().expect(name);
            assert_eq!(served.zip, zip, "{name}");
        }
    }

    #[test]
    fn the_built_in_list_has_the_ifr_enroute_low_charts() {
        // Each has a body of its own and nothing else, as L-34 has: the
        // black frame, which is a rectangle in the file, with each side in
        // pieces of 400 pixels at most. L-6 comes as two charts in one zip
        // file. These are each chart's name, the corners of its body, the
        // size of the sheet it was measured on, its zip file and its short
        // name.
        for (name, corners, size, zip, short) in [
            ("ENR_L01", 136, (22000, 8000), "enr_l01", "enr-l01"),
            ("ENR_L02", 126, (22000, 8000), "enr_l02", "enr-l02"),
            ("ENR_L03", 136, (24000, 8000), "enr_l03", "enr-l03"),
            ("ENR_L04", 126, (24000, 8000), "enr_l04", "enr-l04"),
            ("ENR_L05", 117, (24000, 8000), "enr_l05", "enr-l05"),
            ("ENR_L06N", 106, (14000, 8000), "enr_l06", "enr-l06n"),
            ("ENR_L06S", 76, (8000, 8000), "enr_l06", "enr-l06s"),
            ("ENR_L07", 136, (22000, 8000), "enr_l07", "enr-l07"),
            ("ENR_L08", 126, (22000, 8000), "enr_l08", "enr-l08"),
            ("ENR_L09", 136, (24000, 8000), "enr_l09", "enr-l09"),
            ("ENR_L10", 126, (24000, 8000), "enr_l10", "enr-l10"),
            ("ENR_L11", 137, (24000, 8000), "enr_l11", "enr-l11"),
            ("ENR_L12", 126, (24000, 8000), "enr_l12", "enr-l12"),
            ("ENR_L13", 136, (24000, 8000), "enr_l13", "enr-l13"),
            ("ENR_L14", 126, (24000, 8000), "enr_l14", "enr-l14"),
            ("ENR_L15", 136, (24000, 8000), "enr_l15", "enr-l15"),
            ("ENR_L16", 127, (24000, 8000), "enr_l16", "enr-l16"),
            ("ENR_L17", 126, (24000, 8000), "enr_l17", "enr-l17"),
            ("ENR_L18", 137, (24000, 8000), "enr_l18", "enr-l18"),
            ("ENR_L19", 136, (24000, 8000), "enr_l19", "enr-l19"),
            ("ENR_L20", 126, (24000, 8000), "enr_l20", "enr-l20"),
            ("ENR_L21", 116, (24000, 8000), "enr_l21", "enr-l21"),
            ("ENR_L22", 146, (24000, 8000), "enr_l22", "enr-l22"),
            ("ENR_L23", 122, (24000, 8000), "enr_l23", "enr-l23"),
            ("ENR_L24", 126, (24000, 8000), "enr_l24", "enr-l24"),
            ("ENR_L25", 126, (22000, 8000), "enr_l25", "enr-l25"),
            ("ENR_L26", 136, (22000, 8000), "enr_l26", "enr-l26"),
            ("ENR_L27", 136, (24000, 8000), "enr_l27", "enr-l27"),
            ("ENR_L28", 126, (24000, 8000), "enr_l28", "enr-l28"),
            ("ENR_L29", 136, (24000, 8000), "enr_l29", "enr-l29"),
            ("ENR_L30", 136, (24000, 8000), "enr_l30", "enr-l30"),
            ("ENR_L31", 126, (24000, 8000), "enr_l31", "enr-l31"),
            ("ENR_L32", 136, (24000, 8000), "enr_l32", "enr-l32"),
            ("ENR_L33", 116, (24000, 8000), "enr_l33", "enr-l33"),
            ("ENR_L35", 116, (24000, 8000), "enr_l35", "enr-l35"),
            ("ENR_L36", 146, (24000, 8000), "enr_l36", "enr-l36"),
        ] {
            let chart = chart_named(name).expect("the chart is listed");
            let boundary = &chart.boundary;
            assert_eq!(
                boundary.body.as_ref().map(Vec::len),
                Some(corners),
                "{name}"
            );
            assert!(boundary.cutouts.is_empty(), "{name}");
            assert_eq!(
                (boundary.west, boundary.south, boundary.east, boundary.north),
                (None, None, None, None),
                "{name}"
            );
            let sheet = chart.sheet.as_ref().expect(name);
            assert_eq!((sheet.width, sheet.height), size, "{name}");
            let served = chart.served.as_ref().expect(name);
            assert_eq!(served.zip, zip, "{name}");
            assert_eq!(served.short_name(), short, "{name}");
            assert_eq!(served.kind(), Some(Kind::EnrouteLow), "{name}");
        }
    }

    #[test]
    fn every_built_in_chart_says_where_the_faa_serves_it() {
        let short_names: Vec<String> = charts()
            .iter()
            .map(|chart| {
                let served = chart.served.as_ref().expect(&chart.name);
                served.short_name()
            })
            .collect();
        // The names the scripts have for the sample charts, which come
        // first, for the sectionals added after them, and for the terminal
        // area charts after those.
        assert_eq!(
            short_names,
            [
                "washington",
                "point-barrow",
                "hawaiian-islands",
                "baltimore-washington-tac",
                "enr-l34",
                "new-york",
                "charlotte",
                "cincinnati",
                "detroit",
                "atlanta",
                "jacksonville",
                "halifax",
                "montreal",
                "lake-huron",
                "green-bay",
                "chicago",
                "st-louis",
                "memphis",
                "new-orleans",
                "miami",
                "omaha",
                "kansas-city",
                "wichita",
                "dallas-ft-worth",
                "houston",
                "san-antonio",
                "brownsville",
                "cheyenne",
                "twin-cities",
                "billings",
                "great-falls",
                "seattle",
                "klamath-falls",
                "san-francisco",
                "los-angeles",
                "las-vegas",
                "salt-lake-city",
                "denver",
                "albuquerque",
                "phoenix",
                "el-paso",
                "cape-lisburne",
                "nome",
                "fairbanks",
                "dawson",
                "bethel",
                "mcgrath",
                "anchorage",
                "seward",
                "juneau",
                "ketchikan",
                "kodiak",
                "cold-bay",
                "dutch-harbor",
                "western-aleutian-islands-west",
                "western-aleutian-islands-east",
                "boston-tac",
                "new-york-tac",
                "philadelphia-tac",
                "pittsburgh-tac",
                "charlotte-tac",
                "atlanta-tac",
                "cleveland-tac",
                "detroit-tac",
                "cincinnati-tac",
                "chicago-tac",
                "st-louis-tac",
                "kansas-city-tac",
                "minneapolis-st-paul-tac",
                "memphis-tac",
                "new-orleans-tac",
                "dallas-ft-worth-tac",
                "houston-tac",
                "tampa-tac",
                "orlando-tac",
                "miami-tac",
                "anchorage-tac",
                "fairbanks-tac",
                "puerto-rico-vi-tac",
                "denver-tac",
                "colorado-springs-tac",
                "salt-lake-city-tac",
                "las-vegas-tac",
                "phoenix-tac",
                "los-angeles-tac",
                "san-diego-tac",
                "san-francisco-tac",
                "seattle-tac",
                "portland-tac",
                "enr-l01",
                "enr-l02",
                "enr-l03",
                "enr-l04",
                "enr-l05",
                "enr-l06n",
                "enr-l06s",
                "enr-l07",
                "enr-l08",
                "enr-l09",
                "enr-l10",
                "enr-l11",
                "enr-l12",
                "enr-l13",
                "enr-l14",
                "enr-l15",
                "enr-l16",
                "enr-l17",
                "enr-l18",
                "enr-l19",
                "enr-l20",
                "enr-l21",
                "enr-l22",
                "enr-l23",
                "enr-l24",
                "enr-l25",
                "enr-l26",
                "enr-l27",
                "enr-l28",
                "enr-l29",
                "enr-l30",
                "enr-l31",
                "enr-l32",
                "enr-l33",
                "enr-l35",
                "enr-l36",
            ]
        );
        let served = chart_named("Washington SEC").unwrap().served.unwrap();
        assert_eq!(
            served.lookup_address(),
            "https://external-api.faa.gov/apra/vfr/sectional/chart?geoname=Washington&edition=current&format=tiff"
        );
        let served = chart_named("ENR_L34").unwrap().served.unwrap();
        assert_eq!(
            served.lookup_address(),
            "https://external-api.faa.gov/apra/enroute/chart?geoname=US&seriesType=low&edition=current&format=tiff"
        );
        assert_eq!(served.zip, "enr_l34");
    }

    #[test]
    fn a_served_line_says_what_kind_of_chart_it_is_by_its_folder() {
        let kind = |lookup: &str| {
            let charts = parse(&format!("chart A\nserved {lookup} Z")).unwrap();
            charts[0].served.as_ref().unwrap().kind()
        };
        assert_eq!(
            kind("vfr/sectional/chart?geoname=One"),
            Some(Kind::Sectional)
        );
        assert_eq!(kind("vfr/tac/chart?geoname=One"), Some(Kind::TerminalArea));
        // The series may stand anywhere in the query.
        for lookup in [
            "enroute/chart?geoname=US&seriesType=low",
            "enroute/chart?seriesType=low&geoname=US",
        ] {
            assert_eq!(kind(lookup), Some(Kind::EnrouteLow), "{lookup}");
        }
        // A folder that is not known, a folder that does not come first, and
        // an enroute chart of another series, or of none. Each is read all
        // the same.
        for lookup in [
            "kind/chart?geoname=One",
            "a?b",
            "old/vfr/tac/chart?geoname=One",
            "vfr/helicopter/chart?geoname=One",
            "enroute/chart?geoname=US&seriesType=high",
            "enroute/chart?geoname=US&seriesType=lower",
            "enroute/chart?geoname=US",
            "enroute/seriesType=low/chart?geoname=US",
        ] {
            assert_eq!(kind(lookup), None, "{lookup}");
        }
    }

    #[test]
    fn each_kind_has_the_word_that_goes_into_files() {
        assert_eq!(Kind::Sectional.name(), "sectional");
        assert_eq!(Kind::TerminalArea.name(), "terminal-area");
        assert_eq!(Kind::EnrouteLow.name(), "enroute-low");
    }

    #[test]
    fn every_served_built_in_chart_is_of_the_kind_that_its_name_says() {
        let mut kinds = Vec::new();
        for chart in charts() {
            let Some(served) = &chart.served else {
                continue;
            };
            let kind = if chart.name.ends_with(" SEC") {
                Kind::Sectional
            } else if chart.name.ends_with(" TAC") {
                Kind::TerminalArea
            } else {
                assert!(chart.name.starts_with("ENR_L"), "{}", chart.name);
                Kind::EnrouteLow
            };
            assert_eq!(served.kind(), Some(kind), "{}", chart.name);
            kinds.push(kind);
        }
        let count = |kind| kinds.iter().filter(|&&each| each == kind).count();
        assert_eq!(count(Kind::Sectional), 54);
        assert_eq!(count(Kind::TerminalArea), 34);
        assert_eq!(count(Kind::EnrouteLow), 37);
    }

    #[test]
    fn the_next_edition_is_asked_for_at_an_address_of_its_own() {
        let served = chart_named("Washington SEC").unwrap().served.unwrap();
        assert_eq!(
            served.next_lookup_address(),
            "https://external-api.faa.gov/apra/vfr/sectional/chart?geoname=Washington&edition=next&format=tiff"
        );
        let served = chart_named("ENR_L34").unwrap().served.unwrap();
        assert_eq!(
            served.next_lookup_address(),
            "https://external-api.faa.gov/apra/enroute/chart?geoname=US&seriesType=low&edition=next&format=tiff"
        );
    }

    #[test]
    fn every_built_in_chart_says_what_sheet_its_boundary_was_measured_on() {
        for chart in charts() {
            let sheet = chart.sheet.as_ref().expect(&chart.name);
            // The line that the sheet is written back as reads as the same
            // sheet.
            let text = format!("chart A\n{sheet}");
            let read = parse(&text).unwrap()[0].sheet.clone().unwrap();
            assert!(sheet.same_as(&read), "{}", chart.name);
            assert!(sheet.farthest_corner(&read) < 1e-6, "{}", chart.name);
        }
        let sheet = chart_named("Washington SEC").unwrap().sheet.unwrap();
        assert_eq!((sheet.width, sheet.height), (16708, 12341));
    }

    #[test]
    fn a_sheet_of_another_size_or_place_is_not_the_same() {
        let sheet = Sheet {
            width: 16708,
            height: 12341,
            corners: [[-79.9, 40.2], [-71.6, 40.2], [-71.8, 35.5], [-79.6, 35.4]],
        };
        assert!(sheet.same_as(&sheet));
        assert_eq!(sheet.farthest_corner(&sheet), 0.0);

        // One pixel wider, and one pixel less high.
        let mut other = sheet.clone();
        other.width += 1;
        assert!(!sheet.same_as(&other));
        let mut other = sheet.clone();
        other.height -= 1;
        assert!(!sheet.same_as(&other));

        // Each corner by itself, east and north, by less than the tolerance
        // and by more. A pixel of a sectional is about 0.0004 degrees.
        for corner in 0..4 {
            for axis in 0..2 {
                let mut other = sheet.clone();
                other.corners[corner][axis] += Sheet::TOLERANCE / 2.0;
                assert!(sheet.same_as(&other), "corner {corner}, axis {axis}");
                other.corners[corner][axis] -= Sheet::TOLERANCE * 3.0;
                assert!(!sheet.same_as(&other), "corner {corner}, axis {axis}");
                assert!(other.same_as(&other));
            }
        }

        // A corner that has no place is no place to agree with.
        let mut other = sheet.clone();
        other.corners[2][1] = f64::NAN;
        assert_eq!(sheet.farthest_corner(&other), f64::INFINITY);
        assert!(!sheet.same_as(&other));
        assert!(!other.same_as(&sheet));
    }

    #[test]
    fn a_sheet_is_written_as_its_line_in_the_list() {
        let sheet = Sheet {
            width: 300,
            height: 200,
            corners: [
                [-79.5, 40.25],
                [-71.0, 40.0],
                [-71.1234564, 35.5],
                [-79.0, 35.0],
            ],
        };
        assert_eq!(
            sheet.to_string(),
            "sheet 300 200, -79.500000 40.250000, -71.000000 40.000000, \
             -71.123456 35.500000, -79.000000 35.000000"
        );
    }

    #[test]
    fn a_short_name_is_the_one_given_or_else_the_zips() {
        // Two charts in one zip file have a short name each. One of them
        // may leave it out, and then has the zip's name.
        let text = "\
chart West SEC
served kind/chart?geoname=Two Two_Zip two-west
chart East SEC
served kind/chart?geoname=Two Two_Zip two-east
chart Other
served kind/chart?geoname=Other Other_Zip
";
        let charts = parse(text).unwrap();
        let short = |chart: &Chart| chart.served.as_ref().unwrap().short_name();
        assert_eq!(short(&charts[0]), "two-west");
        assert_eq!(short(&charts[1]), "two-east");
        assert_eq!(short(&charts[2]), "other-zip");
        assert_eq!(
            charts[0].served.as_ref().unwrap().short.as_deref(),
            Some("two-west")
        );
        assert_eq!(charts[2].served.as_ref().unwrap().short, None);
        // The zip file is the same for both, and is still the zip's name.
        assert_eq!(charts[1].served.as_ref().unwrap().zip, "Two_Zip");

        // Without short names, two charts of one zip file have one name.
        let error = parse("chart A\nserved a?b Z\nchart B\nserved a?b Z").unwrap_err();
        assert_eq!(error.line, 4);
        assert!(error.message.contains("\"z\""), "{}", error.message);
    }

    #[test]
    fn every_built_in_chart_has_a_boundary_that_crops() {
        let charts = charts();
        assert!(!charts.is_empty());
        for chart in charts {
            assert_ne!(chart.boundary, Boundary::default(), "{}", chart.name);
        }
    }

    #[test]
    fn a_chart_is_found_whatever_the_case_of_its_name() {
        assert!(chart_named("washington sec").is_some());
        assert!(chart_named("WASHINGTON SEC").is_some());
        assert!(chart_named("Washington").is_none());
        assert!(chart_named("Washington SEC.tif").is_none());
        assert!(chart_named("").is_none());
    }

    #[test]
    fn a_list_is_read_with_its_comments_and_empty_lines() {
        let text = "\
# Two charts.

chart First One
  west -10.5
served kind/chart?geoname=One  One_1
sheet 300 200, -11 61, -9 61 , -9 59,-11 59
north 60

chart Second
cutout 1 2, 3 4 , 5 6
body 10 20, 30 20, 30 40, 10 40
cutout -1 -2,-3 -4,-5 -6,-7 -8
";
        assert_eq!(
            parse(text).unwrap(),
            vec![
                Chart {
                    name: "First One".to_string(),
                    served: Some(Served {
                        lookup: "kind/chart?geoname=One".to_string(),
                        zip: "One_1".to_string(),
                        short: None,
                    }),
                    sheet: Some(Sheet {
                        width: 300,
                        height: 200,
                        corners: [[-11.0, 61.0], [-9.0, 61.0], [-9.0, 59.0], [-11.0, 59.0]],
                    }),
                    boundary: Boundary {
                        west: Some(-10.5),
                        north: Some(60.0),
                        ..Boundary::default()
                    },
                },
                Chart {
                    name: "Second".to_string(),
                    served: None,
                    sheet: None,
                    boundary: Boundary {
                        body: Some(vec![[10.0, 20.0], [30.0, 20.0], [30.0, 40.0], [10.0, 40.0]]),
                        cutouts: vec![
                            vec![[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]],
                            vec![[-1.0, -2.0], [-3.0, -4.0], [-5.0, -6.0], [-7.0, -8.0]],
                        ],
                        ..Boundary::default()
                    },
                },
            ]
        );
        assert_eq!(parse("").unwrap(), vec![]);
    }

    #[test]
    fn a_mistake_is_reported_with_its_line() {
        let cases = [
            ("west -79", 1, "before any chart"),
            ("chart", 1, "needs a name"),
            ("chart A\nchart a", 2, "listed twice"),
            ("chart A\nwest -79\nwest -78", 3, "given twice"),
            ("chart A\nwest seventy", 2, "not a number"),
            ("chart A\nwest", 2, "not a number"),
            ("chart A\nwest -181", 2, "outside"),
            ("chart A\nsouth 91", 2, "outside"),
            ("chart A\nsouth NaN", 2, "outside"),
            ("chart A\nwest 5\neast 5", 3, "not west of"),
            ("chart A\nnorth 30\nsouth 40", 3, "not south of"),
            ("chart A\ncutout 1 2, 3 4", 2, "three corners"),
            ("chart A\nbody 1 2, 3 4", 2, "a body needs three corners"),
            (
                "chart A\nbody 1 2, 3 4, 5 6\nbody 1 2, 3 4, 5 6",
                3,
                "given twice",
            ),
            ("chart A\nbody 1 2, 3 4, 5 x", 2, "not a number"),
            (
                "chart A\ncutout 1 2, 3, 5 6",
                2,
                "not a longitude and a latitude",
            ),
            (
                "chart A\ncutout 1 2 3, 4 5, 6 7",
                2,
                "not a longitude and a latitude",
            ),
            ("chart A\ncutout 1 2, 3 4, 5 95", 2, "outside"),
            ("chart A\n\n# note\nsouthwest 3", 4, "not a word"),
            ("served a?b c", 1, "before any chart"),
            ("chart A\nserved a?b", 2, "needs a lookup and a zip"),
            ("chart A\nserved a?b c d e", 2, "needs a lookup and a zip"),
            ("chart A\nserved ab c", 2, "no question mark"),
            ("chart A\nserved a?b c/d", 2, "more than letters"),
            (
                "chart A\nserved a?b c Dd",
                2,
                "more than lower case letters",
            ),
            (
                "chart A\nserved a?b c d_e",
                2,
                "more than lower case letters",
            ),
            (
                "chart A\nserved a?b c d/e",
                2,
                "more than lower case letters",
            ),
            (
                "chart A\nserved a?b One_1\nchart B\nserved a?b one-1",
                4,
                "short name of the chart A too",
            ),
            (
                "chart A\nserved a?b One_1 two-2\nchart B\nserved a?b Two_2",
                4,
                "short name of the chart A too",
            ),
            (
                "chart A\nserved a?b One_1 x\nchart B\nserved a?b One_1 y\nchart C\nserved a?b Z x",
                6,
                "\"x\" is the short name of the chart A too",
            ),
            ("chart A\nserved a?b c\nserved a?b c", 3, "given twice"),
            ("sheet 3 2, 1 2, 3 4, 5 6, 7 8", 1, "before any chart"),
            ("chart A\nsheet 3 2", 2, "needs a width and a height"),
            ("chart A\nsheet 3, 1 2, 3 4, 5 6, 7 8", 2, "needs a width"),
            (
                "chart A\nsheet 3 2 1, 1 2, 3 4, 5 6, 7 8",
                2,
                "needs a width",
            ),
            ("chart A\nsheet 3 2, 1 2, 3 4, 5 6", 2, "four corners"),
            (
                "chart A\nsheet 3 2, 1 2, 3 4, 5 6, 7 8, 9 10",
                2,
                "four corners",
            ),
            (
                "chart A\nsheet 0 2, 1 2, 3 4, 5 6, 7 8",
                2,
                "not a number of pixels",
            ),
            (
                "chart A\nsheet 3 -2, 1 2, 3 4, 5 6, 7 8",
                2,
                "not a number of pixels",
            ),
            (
                "chart A\nsheet 3 2.5, 1 2, 3 4, 5 6, 7 8",
                2,
                "not a number of pixels",
            ),
            ("chart A\nsheet 3 2, 1 2, 3 4, 5 6, 7 x", 2, "not a number"),
            ("chart A\nsheet 3 2, 1 2, 3 4, 5 6, 7 95", 2, "outside"),
            (
                "chart A\nsheet 3 2, 1 2, 3 4, 5 6, 7 8\nsheet 3 2, 1 2, 3 4, 5 6, 7 8",
                3,
                "given twice",
            ),
        ];
        for (text, line, part) in cases {
            let error = parse(text).expect_err(text);
            assert_eq!(error.line, line, "{text}");
            assert!(error.message.contains(part), "{text}: {}", error.message);
            assert!(error.to_string().starts_with(&format!("line {line}: ")));
        }
    }

    #[test]
    fn the_built_in_list_has_the_region_of_the_lower_48_states() {
        let regions = regions();
        assert_eq!(regions.len(), 2);
        assert_eq!(regions[0].name, "lower-48");
        assert_eq!(regions[0].overview, 7);
        // The bottom one first, in the order that the owner accepted.
        assert_eq!(
            regions[0].charts,
            [
                "Brownsville SEC",
                "Miami SEC",
                "Los Angeles SEC",
                "San Francisco SEC",
                "Las Vegas SEC",
                "Denver SEC",
                "Phoenix SEC",
                "El Paso SEC",
                "San Antonio SEC",
                "Houston SEC",
                "New Orleans SEC",
                "Jacksonville SEC",
                "Albuquerque SEC",
                "Dallas-Ft Worth SEC",
                "Memphis SEC",
                "Atlanta SEC",
                "Charlotte SEC",
                "Wichita SEC",
                "Kansas City SEC",
                "St Louis SEC",
                "Cincinnati SEC",
                "Washington SEC",
                "Klamath Falls SEC",
                "Seattle SEC",
                "Salt Lake City SEC",
                "Great Falls SEC",
                "Cheyenne SEC",
                "Billings SEC",
                "Omaha SEC",
                "Chicago SEC",
                "Detroit SEC",
                "New York SEC",
                "Twin Cities SEC",
                "Green Bay SEC",
                "Lake Huron SEC",
                "Montreal SEC",
                "Halifax SEC",
            ]
        );
    }

    #[test]
    fn washington_lies_below_new_york_in_the_lower_48() {
        let region = &regions()[0];
        let place = |name: &str| {
            let found = region.charts.iter().position(|chart| chart == name);
            found.expect(name)
        };
        assert!(place("Washington SEC") < place("New York SEC"));
    }

    #[test]
    fn the_sectionals_outside_the_lower_48_are_alaskas_and_hawaiis() {
        let charts = charts();
        let region = &regions()[0];
        let sectional =
            |chart: &Chart| chart.served.as_ref().and_then(Served::kind) == Some(Kind::Sectional);
        for name in &region.charts {
            let chart = charts.iter().find(|chart| &chart.name == name);
            assert!(sectional(chart.expect(name)), "{name}");
        }
        let mut outside: Vec<&str> = charts
            .iter()
            .filter(|chart| sectional(chart) && !region.charts.contains(&chart.name))
            .map(|chart| chart.name.as_str())
            .collect();
        outside.sort_unstable();
        assert_eq!(
            outside,
            [
                "Anchorage SEC",
                "Bethel SEC",
                "Cape Lisburne SEC",
                "Cold Bay SEC",
                "Dawson SEC",
                "Dutch Harbor SEC",
                "Fairbanks SEC",
                "Hawaiian Islands SEC",
                "Juneau SEC",
                "Ketchikan SEC",
                "Kodiak SEC",
                "McGrath SEC",
                "Nome SEC",
                "Point Barrow SEC",
                "Seward SEC",
                "Western Aleutian Islands East SEC",
                "Western Aleutian Islands West SEC",
            ]
        );
        let sectionals = charts.iter().filter(|chart| sectional(chart)).count();
        assert_eq!(sectionals, region.charts.len() + outside.len());
    }

    #[test]
    fn the_built_in_list_has_the_region_of_the_enroute_low_charts() {
        let regions = regions();
        let region = &regions[1];
        assert_eq!(region.name, "lower-48-enroute-low");
        assert_eq!(region.overview, 7);
        // The bottom one first: the chart printed at the larger scale lies on
        // top, and among charts of one scale the one with the higher number.
        // The scales are 23, 16, 14, 12, 10, 8 and 7 nautical miles to the
        // inch, one to a line here.
        let by_scale: [&[&str]; 7] = [
            &["ENR_L21"],
            &["ENR_L13"],
            &["ENR_L09", "ENR_L11", "ENR_L12", "ENR_L14", "ENR_L32"],
            &["ENR_L10", "ENR_L31"],
            &[
                "ENR_L05", "ENR_L06N", "ENR_L06S", "ENR_L08", "ENR_L15", "ENR_L16", "ENR_L17",
                "ENR_L18", "ENR_L19", "ENR_L20", "ENR_L22", "ENR_L23", "ENR_L24", "ENR_L27",
                "ENR_L28",
            ],
            &["ENR_L01", "ENR_L02", "ENR_L03"],
            &[
                "ENR_L04", "ENR_L07", "ENR_L25", "ENR_L26", "ENR_L29", "ENR_L30", "ENR_L33",
                "ENR_L34", "ENR_L35", "ENR_L36",
            ],
        ];
        assert_eq!(region.charts, by_scale.concat());
        // Among charts of one scale the names go up, and with them the
        // numbers.
        for charts in by_scale {
            assert!(charts.is_sorted(), "{charts:?}");
        }
    }

    #[test]
    fn every_enroute_low_chart_is_in_its_region_and_nothing_else_is() {
        let charts = charts();
        let region = &regions()[1];
        let low =
            |chart: &Chart| chart.served.as_ref().and_then(Served::kind) == Some(Kind::EnrouteLow);
        for name in &region.charts {
            let chart = charts.iter().find(|chart| &chart.name == name);
            assert!(low(chart.expect(name)), "{name}");
        }
        let mut listed: Vec<&str> = charts
            .iter()
            .filter(|chart| low(chart))
            .map(|chart| chart.name.as_str())
            .collect();
        listed.sort_unstable();
        let mut named: Vec<&str> = region.charts.iter().map(String::as_str).collect();
        named.sort_unstable();
        assert_eq!(named, listed);
        assert_eq!(named.len(), 37);
        // No chart is in both regions.
        let other = &regions()[0];
        assert!(
            region
                .charts
                .iter()
                .all(|name| !other.charts.contains(name))
        );
    }

    #[test]
    fn a_region_gives_its_charts_short_names_in_order() {
        let charts = charts();
        let region = &regions()[0];
        let names = region.short_names(&charts).expect("each chart is served");
        assert_eq!(names.len(), 37);
        assert_eq!(names[..3], ["brownsville", "miami", "los-angeles"]);
        assert_eq!(names[34..], ["lake-huron", "montreal", "halifax"]);
        // A chart that shares its zip file with another has a short name of
        // its own, and the region gives that one.
        let low = regions()[1]
            .short_names(&charts)
            .expect("each chart is served");
        assert_eq!(low.len(), 37);
        assert_eq!(low[..3], ["enr-l21", "enr-l13", "enr-l09"]);
        assert_eq!(low[10..12], ["enr-l06n", "enr-l06s"]);
        assert_eq!(low[34..], ["enr-l34", "enr-l35", "enr-l36"]);
        // A list that lacks a chart of the region gives no names, and neither
        // does one that does not say where the charts are served.
        assert_eq!(region.short_names(&charts[..1]), None);
        let mut unserved = charts.clone();
        for chart in &mut unserved {
            chart.served = None;
        }
        assert_eq!(region.short_names(&unserved), None);
    }

    #[test]
    fn a_region_is_read_whether_its_charts_come_before_or_after_it() {
        let text = "\
chart A SEC
served kind/chart?geoname=A A_Zip
region two-of-2
overview 0
charts b sec, A SEC
charts C SEC
chart B SEC
served kind/chart?geoname=B Zip b-name
chart C SEC
served kind/chart?geoname=C C_Zip
region other
charts A SEC, C SEC
overview 30
";
        let (charts, regions) = parse_with_regions(text).unwrap();
        let names: Vec<&str> = charts.iter().map(|chart| chart.name.as_str()).collect();
        assert_eq!(names, ["A SEC", "B SEC", "C SEC"]);
        // A chart is named as its own entry names it, whatever the case the
        // region has.
        assert_eq!(
            regions,
            vec![
                Region {
                    name: "two-of-2".to_string(),
                    overview: 0,
                    charts: vec![
                        "B SEC".to_string(),
                        "A SEC".to_string(),
                        "C SEC".to_string(),
                    ],
                },
                Region {
                    name: "other".to_string(),
                    overview: 30,
                    charts: vec!["A SEC".to_string(), "C SEC".to_string()],
                },
            ]
        );
        assert_eq!(
            regions[0].short_names(&charts).unwrap(),
            ["b-name", "a-zip", "c-zip"]
        );
        assert_eq!(parse(text).unwrap(), charts);
        assert_eq!(parse_with_regions("").unwrap(), (vec![], vec![]));
    }

    #[test]
    fn a_mistake_in_a_region_is_reported_with_its_line() {
        // Two charts that a region can name, on the first four lines.
        let two = "chart A\nserved a?b A\nchart B\nserved a?b B\n";
        let after_two = [
            (
                "region r\noverview 7\ncharts A, C",
                7,
                "the chart C is not in the list",
            ),
            ("region r\noverview 7\ncharts A, A", 7, "named twice"),
            (
                "region r\noverview 7\ncharts A, B\ncharts a",
                8,
                "named twice",
            ),
            (
                "chart C\nregion r\noverview 7\ncharts A, C",
                8,
                "no \"served\" line",
            ),
            (
                "region r\noverview 7\ncharts A, B\nregion r",
                8,
                "listed twice",
            ),
            ("region", 5, "needs a name"),
            ("region Lower", 5, "starting with a letter"),
            ("region 48-lower", 5, "starting with a letter"),
            ("region -r", 5, "starting with a letter"),
            ("region lower 48", 5, "starting with a letter"),
            ("region lower_48", 5, "starting with a letter"),
            ("region r\ncharts A, B", 5, "has no overview"),
            ("region r\noverview 7\noverview 7", 7, "given twice"),
            ("region r\noverview seven", 6, "not a zoom"),
            ("region r\noverview 31", 6, "not a zoom"),
            ("region r\noverview -1", 6, "not a zoom"),
            ("region r\noverview 7.5", 6, "not a zoom"),
            ("region r\noverview 7 8", 6, "not a zoom"),
            ("region r\noverview", 6, "not a zoom"),
            ("region r\noverview 7", 5, "two charts or more"),
            ("region r\noverview 7\ncharts A", 5, "two charts or more"),
            ("region r\noverview 7\ncharts", 7, "needs names of charts"),
            (
                "region r\noverview 7\ncharts A,, B",
                7,
                "needs names of charts",
            ),
            (
                "region r\noverview 7\ncharts A, B,",
                7,
                "needs names of charts",
            ),
            ("overview 7", 5, "a region's line, not a chart's"),
            ("charts A, B", 5, "a region's line, not a chart's"),
            ("region r\nnorthwest 3", 6, "not a word"),
        ];
        let mut cases: Vec<(String, usize, &str)> = after_two
            .into_iter()
            .map(|(rest, line, part)| (format!("{two}{rest}"), line, part))
            .collect();
        // Before any entry.
        cases.push(("overview 7".to_string(), 1, "before any region"));
        cases.push(("# none\n\ncharts A, B".to_string(), 3, "before any region"));
        // A chart's lines, in a region.
        for chart_line in [
            "served a?b c",
            "sheet 3 2, 1 2, 3 4, 5 6, 7 8",
            "west 1",
            "south 1",
            "east 1",
            "north 1",
            "body 1 2, 3 4, 5 6",
            "cutout 1 2, 3 4, 5 6",
        ] {
            let text = format!("{two}region r\n{chart_line}");
            cases.push((text, 6, "a chart's line, not a region's"));
        }
        for (text, line, part) in cases {
            let error = parse_with_regions(&text).expect_err(&text);
            assert_eq!(error.line, line, "{text}");
            assert!(error.message.contains(part), "{text}: {}", error.message);
            assert!(error.to_string().starts_with(&format!("line {line}: ")));
            // The charts alone are not given either.
            assert_eq!(parse(&text), Err(error), "{text}");
        }
    }
}
