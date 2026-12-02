//! FAA chart list, crop boundaries and FAA quirks.
//!
//! So far this holds, for each chart, where the FAA serves it and its crop
//! boundary. An FAA chart file shows more than the chart: a legend, tables
//! and notes around it, and sometimes an inset map printed over it. Only
//! the chart's main body is georeferenced. A [`Boundary`] says which part
//! of a file is that body. A [`Served`] says how to ask the FAA for the
//! chart's edition in effect. The crate asks nothing itself: it has no
//! network code.
//!
//! The charts are kept in `charts.txt`, which is built into the crate and
//! explains its own format. [`chart_named`] finds a chart by the name of
//! its file, [`charts`] gives the whole list, and [`parse`] reads the same
//! format from any text.
//!
//! Positions are longitudes and latitudes in degrees on the chart's own
//! geographic system, with west and south negative.

use std::fmt;

/// The list that is built into the crate.
const CHARTS: &str = include_str!("../charts.txt");

/// The FAA's lookup service for chart editions. It answers without
/// credentials.
const LOOKUP_SERVICE: &str = "https://external-api.faa.gov/apra";

/// One chart of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    /// The name of the chart's file as the FAA publishes it, without the
    /// ending. For example `Washington SEC`.
    pub name: String,
    /// Where the FAA serves the chart, if the list says.
    pub served: Option<Served>,
    pub boundary: Boundary,
}

/// Where the FAA serves a chart.
#[derive(Clone, Debug, PartialEq)]
pub struct Served {
    /// The part of the address of the FAA's lookup service that names the
    /// chart. For example `vfr/sectional/chart?geoname=Washington`.
    pub lookup: String,
    /// The name of the zip file the chart comes in, without the ending. For
    /// example `Washington`.
    pub zip: String,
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

    /// A short name for the chart, fit for a file name or a command line:
    /// the zip file's name in lower case, with dashes for underscores. For
    /// example `baltimore-washington-tac`.
    pub fn short_name(&self) -> String {
        self.zip.to_ascii_lowercase().replace('_', "-")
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

/// Reads a chart list in the format that `charts.txt` describes.
pub fn parse(text: &str) -> Result<Vec<Chart>, Error> {
    let mut charts: Vec<Chart> = Vec::new();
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
                boundary: Boundary::default(),
            });
            continue;
        }
        let Some(chart) = charts.last_mut() else {
            return Err(fail(format!("\"{word}\" comes before any chart")));
        };
        if word == "served" {
            let served = served(rest).map_err(fail)?;
            if chart.served.replace(served).is_some() {
                return Err(fail("where it is served is given twice".to_string()));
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
    Ok(charts)
}

/// Where a chart is served: the lookup and the zip file's name.
fn served(text: &str) -> Result<Served, String> {
    let mut words = text.split_whitespace();
    let (Some(lookup), Some(zip), None) = (words.next(), words.next(), words.next()) else {
        return Err("\"served\" needs a lookup and a zip file's name".to_string());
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
    Ok(Served {
        lookup: lookup.to_string(),
        zip: zip.to_string(),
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
    use super::{Boundary, Chart, Served, chart_named, charts, parse};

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
        assert_eq!(charts().len(), 6);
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
        // The names the scripts have for the sample charts.
        assert_eq!(
            short_names,
            [
                "washington",
                "point-barrow",
                "hawaiian-islands",
                "baltimore-washington-tac",
                "enr-l34",
                "new-york"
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
            ("chart A\nserved a?b c d", 2, "needs a lookup and a zip"),
            ("chart A\nserved ab c", 2, "no question mark"),
            ("chart A\nserved a?b c/d", 2, "more than letters"),
            ("chart A\nserved a?b c\nserved a?b c", 3, "given twice"),
        ];
        for (text, line, part) in cases {
            let error = parse(text).expect_err(text);
            assert_eq!(error.line, line, "{text}");
            assert!(error.message.contains(part), "{text}: {}", error.message);
            assert!(error.to_string().starts_with(&format!("line {line}: ")));
        }
    }
}
