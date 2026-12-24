# The chart cycle

The FAA reissues its charts every 56 days. The chart cycle is what turns an
edition into published tiles with nobody's hand in it: it asks the FAA which
edition of each chart is in effect, fetches the charts, tiles each one,
compares the tiles with GDAL's, and publishes them with a manifest. If one
chart fails its comparison, nothing is published.

Since M17 a set also holds one file more for each region, a set of charts
that are shown as one map: the region's charts merged, at the low zooms. It
is made after the charts' tiles and held against them, and a region that
fails its check keeps the set from being published too.
[regions.md](regions.md) tells what a region is and how a reader puts its
parts together. There are two regions: the sectionals of the lower 48
states, and since M19 the IFR enroute low charts of the lower 48 states. No
set with a region has been published.

It covers the charts viGeo has a crop boundary for. Fifty-six of them are
in the cycle on GitHub: forty-one since 2026-12-05,
thirteen more, the Alaska sectionals of the fifth group, since 2026-12-15,
when the owner accepted them and they were pushed, and the two Western
Aleutian Islands charts, West and East, since 2026-12-18. The owner
accepted those two on 2026-12-16, and they were pushed on 2026-12-18, at
03:49 UTC, when he said so. Thirty-three more charts have a boundary since
2026-12-22, the five groups of the terminal area charts (see "The
charts"). Thirty-six more have a boundary since 2026-12-23, the other IFR
enroute low charts. All of these are in the chart list and not on GitHub, so
the cycle there does not have them yet. Its workflow has had a schedule since
2026-12-02: one run a day, and four a day by the owner's decision of
2026-12-04. The schedule of one a day started two runs, both on
2026-12-04, and neither published: they found nothing new. The first run
on the schedule of four a day started at 13:19 UTC on 2026-12-05 and
published the second set, as the release
[`charts-2026-10-29-2`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-2),
with thirty charts. The second started at 22:42 UTC the same day and
published the third set, as the release
[`charts-2026-10-29-3`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-3),
with the forty-one charts of that day: see "On GitHub". Twenty-one runs on
the schedule have started since, from 2026-12-06 to 2026-12-18. Twenty of
them made no release. The last started at 10:32 UTC on 2026-12-18 and
published the fifth set, as the release
[`charts-2026-10-29-5`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-5),
with all fifty-six charts. The fourth set was published by a run started
by hand at 20:50 UTC on 2026-12-15, as the release
[`charts-2026-10-29-4`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-4),
with all fifty-four charts. "On GitHub" tells of all of them. The first
set was published by hand on 2026-12-02, as the release
[`charts-2026-10-29`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29),
with the six charts there were then.

## The steps

| Step | Made by | What it does |
|---|---|---|
| Look | `scripts/cycle-look.sh` | asks the FAA for each chart's edition in effect, and for the date of the next edition |
| New? | `scripts/cycle-new.sh` | holds the answers against the set that was published last |
| Chart | `scripts/cycle-chart.sh <chart>` | fetches one chart, tiles it and compares the tiles with GDAL's |
| Region | `scripts/cycle-region.sh <region>` | merges a region's charts into its overview file, and holds that against the charts' tiles |
| Manifest | `scripts/cycle-manifest.sh` | checks that the set is complete, and writes its manifest |
| Publish | `scripts/cycle-publish.sh <tag>`, and the workflow | the workflow makes a draft release, the script fills it with the tile files, one at a time, and the manifest, and the workflow publishes it |

The first five scripts run on any machine that has cargo, Docker, curl,
unzip and jq, and the region's needs no Docker. The sixth needs `gh` and the
artifacts of a run, so it is of use in the workflow only.
`.github/workflows/cycle.yml` runs them on GitHub and does the publishing.

`scripts/cycle-new-test.sh` tries `cycle-new.sh` on made-up answers. It asks
nobody, needs bash and jq, and CI runs it.

```sh
scripts/cycle-look.sh
scripts/cycle-chart.sh washington
scripts/cycle-region.sh lower-48
scripts/cycle-manifest.sh
scripts/cycle-look-test.sh    # the lookup on saved answers: asks nobody
```

`cycle-chart.sh` takes one chart. `cycle-region.sh` takes one region, and
wants the tiles of every chart of it. The manifest, with no argument, wants
all the charts and regions. The charts go to `testdata/current/` and
everything else to `out/current/`. Git ignores both.

## The charts

`vigeo charts` lists the charts of the cycle. A chart is in it when its
entry in `crates/faa-charts/charts.txt` has a `served` line, which says
where the FAA serves it. All one hundred and twenty-five charts with a
boundary have one:

| Name in the cycle | Chart | Its file in the FAA's zip |
|---|---|---|
| `washington` | Washington sectional | `Washington SEC.tif` |
| `new-york` | New York sectional | `New York SEC.tif` |
| `point-barrow` | Point Barrow sectional | `Point Barrow SEC.tif` |
| `hawaiian-islands` | Hawaiian Islands sectional | `Hawaiian Islands SEC.tif` |
| `baltimore-washington-tac` | Baltimore-Washington terminal area chart | `Baltimore-Washington TAC.tif` |
| `enr-l34` | IFR enroute low chart L-34 | `ENR_L34.tif` |
| `charlotte` | Charlotte sectional | `Charlotte SEC.tif` |
| `cincinnati` | Cincinnati sectional | `Cincinnati SEC.tif` |
| `detroit` | Detroit sectional | `Detroit SEC.tif` |
| `atlanta` | Atlanta sectional | `Atlanta SEC.tif` |
| `jacksonville` | Jacksonville sectional | `Jacksonville SEC.tif` |
| `halifax` | Halifax sectional | `Halifax SEC.tif` |
| `montreal` | Montreal sectional | `Montreal SEC.tif` |
| `lake-huron` | Lake Huron sectional | `Lake Huron SEC.tif` |
| `green-bay` | Green Bay sectional | `Green Bay SEC.tif` |
| `chicago` | Chicago sectional | `Chicago SEC.tif` |
| `st-louis` | St. Louis sectional | `St Louis SEC.tif` |
| `memphis` | Memphis sectional | `Memphis SEC.tif` |
| `new-orleans` | New Orleans sectional | `New Orleans SEC.tif` |
| `miami` | Miami sectional | `Miami SEC.tif` |
| `omaha` | Omaha sectional | `Omaha SEC.tif` |
| `kansas-city` | Kansas City sectional | `Kansas City SEC.tif` |
| `wichita` | Wichita sectional | `Wichita SEC.tif` |
| `dallas-ft-worth` | Dallas-Ft Worth sectional | `Dallas-Ft Worth SEC.tif` |
| `houston` | Houston sectional | `Houston SEC.tif` |
| `san-antonio` | San Antonio sectional | `San Antonio SEC.tif` |
| `brownsville` | Brownsville sectional | `Brownsville SEC.tif` |
| `cheyenne` | Cheyenne sectional | `Cheyenne SEC.tif` |
| `twin-cities` | Twin Cities sectional | `Twin Cities SEC.tif` |
| `billings` | Billings sectional | `Billings SEC.tif` |
| `great-falls` | Great Falls sectional | `Great Falls SEC.tif` |
| `seattle` | Seattle sectional | `Seattle SEC.tif` |
| `klamath-falls` | Klamath Falls sectional | `Klamath Falls SEC.tif` |
| `san-francisco` | San Francisco sectional | `San Francisco SEC.tif` |
| `los-angeles` | Los Angeles sectional | `Los Angeles SEC.tif` |
| `las-vegas` | Las Vegas sectional | `Las Vegas SEC.tif` |
| `salt-lake-city` | Salt Lake City sectional | `Salt Lake City SEC.tif` |
| `denver` | Denver sectional | `Denver SEC.tif` |
| `albuquerque` | Albuquerque sectional | `Albuquerque SEC.tif` |
| `phoenix` | Phoenix sectional | `Phoenix SEC.tif` |
| `el-paso` | El Paso sectional | `El Paso SEC.tif` |
| `cape-lisburne` | Cape Lisburne sectional | `Cape Lisburne SEC.tif` |
| `nome` | Nome sectional | `Nome SEC.tif` |
| `fairbanks` | Fairbanks sectional | `Fairbanks SEC.tif` |
| `dawson` | Dawson sectional | `Dawson SEC.tif` |
| `bethel` | Bethel sectional | `Bethel SEC.tif` |
| `mcgrath` | McGrath sectional | `McGrath SEC.tif` |
| `anchorage` | Anchorage sectional | `Anchorage SEC.tif` |
| `seward` | Seward sectional | `Seward SEC.tif` |
| `juneau` | Juneau sectional | `Juneau SEC.tif` |
| `ketchikan` | Ketchikan sectional | `Ketchikan SEC.tif` |
| `kodiak` | Kodiak sectional | `Kodiak SEC.tif` |
| `cold-bay` | Cold Bay sectional | `Cold Bay SEC.tif` |
| `dutch-harbor` | Dutch Harbor sectional | `Dutch Harbor SEC.tif` |
| `western-aleutian-islands-west` | Western Aleutian Islands West sectional | `Western Aleutian Islands West SEC.tif` |
| `western-aleutian-islands-east` | Western Aleutian Islands East sectional | `Western Aleutian Islands East SEC.tif` |
| `boston-tac` | Boston terminal area chart | `Boston TAC.tif` |
| `new-york-tac` | New York terminal area chart | `New York TAC.tif` |
| `philadelphia-tac` | Philadelphia terminal area chart | `Philadelphia TAC.tif` |
| `pittsburgh-tac` | Pittsburgh terminal area chart | `Pittsburgh TAC.tif` |
| `charlotte-tac` | Charlotte terminal area chart | `Charlotte TAC.tif` |
| `atlanta-tac` | Atlanta terminal area chart | `Atlanta TAC.tif` |
| `cleveland-tac` | Cleveland terminal area chart | `Cleveland TAC.tif` |
| `detroit-tac` | Detroit terminal area chart | `Detroit TAC.tif` |
| `cincinnati-tac` | Cincinnati terminal area chart | `Cincinnati TAC.tif` |
| `chicago-tac` | Chicago terminal area chart | `Chicago TAC.tif` |
| `st-louis-tac` | St Louis terminal area chart | `St Louis TAC.tif` |
| `kansas-city-tac` | Kansas City terminal area chart | `Kansas City TAC.tif` |
| `minneapolis-st-paul-tac` | Minneapolis-St Paul terminal area chart | `Minneapolis-St Paul TAC.tif` |
| `memphis-tac` | Memphis terminal area chart | `Memphis TAC.tif` |
| `new-orleans-tac` | New Orleans terminal area chart | `New Orleans TAC.tif` |
| `dallas-ft-worth-tac` | Dallas-Ft Worth terminal area chart | `Dallas-Ft Worth TAC.tif` |
| `houston-tac` | Houston terminal area chart | `Houston TAC.tif` |
| `tampa-tac` | Tampa terminal area chart | `Tampa TAC.tif` |
| `orlando-tac` | Orlando terminal area chart | `Orlando TAC.tif` |
| `miami-tac` | Miami terminal area chart | `Miami TAC.tif` |
| `anchorage-tac` | Anchorage terminal area chart | `Anchorage TAC.tif` |
| `fairbanks-tac` | Fairbanks terminal area chart | `Fairbanks TAC.tif` |
| `puerto-rico-vi-tac` | Puerto Rico-VI terminal area chart | `Puerto Rico-VI TAC.tif` |
| `denver-tac` | Denver terminal area chart | `Denver TAC.tif` |
| `colorado-springs-tac` | Colorado Springs terminal area chart | `Colorado Springs TAC.tif` |
| `salt-lake-city-tac` | Salt Lake City terminal area chart | `Salt Lake City TAC.tif` |
| `las-vegas-tac` | Las Vegas terminal area chart | `Las Vegas TAC.tif` |
| `phoenix-tac` | Phoenix terminal area chart | `Phoenix TAC.tif` |
| `los-angeles-tac` | Los Angeles terminal area chart | `Los Angeles TAC.tif` |
| `san-diego-tac` | San Diego terminal area chart | `San Diego TAC.tif` |
| `san-francisco-tac` | San Francisco terminal area chart | `San Francisco TAC.tif` |
| `seattle-tac` | Seattle terminal area chart | `Seattle TAC.tif` |
| `portland-tac` | Portland terminal area chart | `Portland TAC.tif` |
| `enr-l01` | IFR enroute low chart L-1 | `ENR_L01.tif` |
| `enr-l02` | IFR enroute low chart L-2 | `ENR_L02.tif` |
| `enr-l03` | IFR enroute low chart L-3 | `ENR_L03.tif` |
| `enr-l04` | IFR enroute low chart L-4 | `ENR_L04.tif` |
| `enr-l05` | IFR enroute low chart L-5 | `ENR_L05.tif` |
| `enr-l06n` | IFR enroute low chart L-6 North | `ENR_L06N.tif` |
| `enr-l06s` | IFR enroute low chart L-6 South | `ENR_L06S.tif` |
| `enr-l07` | IFR enroute low chart L-7 | `ENR_L07.tif` |
| `enr-l08` | IFR enroute low chart L-8 | `ENR_L08.tif` |
| `enr-l09` | IFR enroute low chart L-9 | `ENR_L09.tif` |
| `enr-l10` | IFR enroute low chart L-10 | `ENR_L10.tif` |
| `enr-l11` | IFR enroute low chart L-11 | `ENR_L11.tif` |
| `enr-l12` | IFR enroute low chart L-12 | `ENR_L12.tif` |
| `enr-l13` | IFR enroute low chart L-13 | `ENR_L13.tif` |
| `enr-l14` | IFR enroute low chart L-14 | `ENR_L14.tif` |
| `enr-l15` | IFR enroute low chart L-15 | `ENR_L15.tif` |
| `enr-l16` | IFR enroute low chart L-16 | `ENR_L16.tif` |
| `enr-l17` | IFR enroute low chart L-17 | `ENR_L17.tif` |
| `enr-l18` | IFR enroute low chart L-18 | `ENR_L18.tif` |
| `enr-l19` | IFR enroute low chart L-19 | `ENR_L19.tif` |
| `enr-l20` | IFR enroute low chart L-20 | `ENR_L20.tif` |
| `enr-l21` | IFR enroute low chart L-21 | `ENR_L21.tif` |
| `enr-l22` | IFR enroute low chart L-22 | `ENR_L22.tif` |
| `enr-l23` | IFR enroute low chart L-23 | `ENR_L23.tif` |
| `enr-l24` | IFR enroute low chart L-24 | `ENR_L24.tif` |
| `enr-l25` | IFR enroute low chart L-25 | `ENR_L25.tif` |
| `enr-l26` | IFR enroute low chart L-26 | `ENR_L26.tif` |
| `enr-l27` | IFR enroute low chart L-27 | `ENR_L27.tif` |
| `enr-l28` | IFR enroute low chart L-28 | `ENR_L28.tif` |
| `enr-l29` | IFR enroute low chart L-29 | `ENR_L29.tif` |
| `enr-l30` | IFR enroute low chart L-30 | `ENR_L30.tif` |
| `enr-l31` | IFR enroute low chart L-31 | `ENR_L31.tif` |
| `enr-l32` | IFR enroute low chart L-32 | `ENR_L32.tif` |
| `enr-l33` | IFR enroute low chart L-33 | `ENR_L33.tif` |
| `enr-l35` | IFR enroute low chart L-35 | `ENR_L35.tif` |
| `enr-l36` | IFR enroute low chart L-36 | `ENR_L36.tif` |

A chart's name in the cycle is the name of the FAA's zip file, in small
letters and with dashes, unless the `served` line has a third word: then
that word is the name. A zip file may hold more than one chart. The Western
Aleutian Islands zip file holds two, West and East, and the third word of
their `served` lines names each. The IFR enroute low chart L-6 has a zip file
of two, North and South, named the same way. No two charts have the same
name. A chart
without a boundary would be tiled whole, legend and all, so it stays out
until it has one. The FAA has 53 sectionals. The first six charts, which
were the sample set then, have four of them. The other 49 are the second
block of this milestone, and come in groups: the five from Charlotte to
Jacksonville are the first group, the nine after them the second, the ten
after them the third, the eleven after them the fourth, the thirteen Alaska
sectionals after them the fifth, and the Western Aleutian Islands sectional,
which is two charts, is the last. One of the two, East, has joined the
sample set since, which now has seven charts:
[sample-set.md](sample-set.md). [cropping.md](cropping.md) says how their
boundaries are measured.

The terminal area charts are a later milestone, M16. The FAA has 30
terminal area zip files, which hold 34 terminal area charts: four hold
two each. The Baltimore-Washington chart has been in the cycle since the
sample set. The other 33 get their boundaries in groups, measured on
edition 7, dated 12/24/2026. The six from Boston to Atlanta are the first
group, the nine from Cleveland to New Orleans the second, the five from
Dallas-Ft Worth to Miami the third, and the ten from Denver to Portland
the fourth. Anchorage, Fairbanks and Puerto Rico-VI are the fifth. Four
zip files hold two charts each: Tampa and Orlando, Anchorage and
Fairbanks, Denver and Colorado Springs, and Seattle and Portland. Each of
those eight charts has the third word on its `served` line. A group joins
the cycle on GitHub when it is pushed, and none is pushed yet. Each of
the thirty-three was tiled and compared with GDAL on the Mac, from its
file of edition 7, which was fetched with the other terminal area zip
files on 2026-12-22: [cropping.md](cropping.md) has the numbers. None has
gone through `cycle-chart.sh` or a run of the workflow.

The other IFR enroute low charts are a later milestone, M18. The FAA has 36
zip files of low charts, which hold 37 charts. L-34 has been in the cycle
since the sample set. The other 36 have boundaries, measured on edition 7,
dated 12/24/2026: [cropping.md](cropping.md) says how. The owner accepted
them on 2026-12-24, and none is pushed. Each of the 36 was tiled and compared
with GDAL on the Mac, from its file of edition 7: see "Tried here". None has
gone through `cycle-chart.sh` or a run of the workflow. `cycle-chart.sh`
fetches L-6's zip file once for each of its two charts, as it does the
Western Aleutian Islands zip file.

The two Western Aleutian Islands charts are fetched, tiled, compared and
published one by one, as any two charts are. `cycle-chart.sh` fetches the
zip file for each chart by itself, so this zip file is fetched once for
each of the two. East lies across the 180° meridian, and its tile file has
tiles at the first columns of each zoom and at the last. The header of a
PMTiles file has room for a box in order only, so for such a chart the
header, and the `bounds` of the chart's entry in the manifest, which are
read from the header, give -180 and 180 as the longitudes. The header's
center is the middle of the box that is covered. A chart that crosses the
meridian is not merged with others. [comparison.md](comparison.md) tells
how the comparison with GDAL takes it.

A chart that is new in the list is new to the cycle as well. The next run
on the schedule after it reaches GitHub tiles every chart and publishes a
whole set with it. A run started by hand may do so first, as it did on
2026-12-15: see "On GitHub".

## Asking the FAA

The FAA has a lookup service at `https://external-api.faa.gov/apra`. It
needs no credentials. Asked for a chart with `edition=current`, it answers
with the number and the date of the edition in effect, and with the address
of the chart's zip file on `aeronav.faa.gov`. The date is part of that
address, so every edition has an address of its own.

`cycle-look.sh` asks twice for each chart and writes
`out/current/editions.json`. The first question is for the edition in
effect. The second, which came with M17, is for the next edition: see below.
The cycle is named after the newest date among the editions in effect, as
year-month-day: `2026-10-29` now.

Since M17 the same file has the regions, as `regions`: for each region that
`vigeo regions` lists, its `name`, the top zoom of its overview file as
`overviewMaxZoom`, and its `charts`, the charts' names in the region's
order. That comes from the chart list, and not from the FAA. Every chart of
a region must have got its entry. If one has not, the script fails and
writes no `editions.json`.

`cycle-new.sh` holds the regions against the published set too. A region is
new when the published manifest does not have it with the same charts, in
the same order, and with the same top zoom of its overview. A manifest from
before M17 has no region, so the first run after M17 finds one that is new,
and makes and publishes a whole set.

Found while building:

- For a sectional, the service does not know which charts exist. Asked for
  a chart called "Nowhere", it answers with an edition and an address that
  leads to nothing. So an answer counts only once the chart has been
  fetched from its address.
- For a terminal area chart it does know: an unknown name gets no answer.
  It gives the zip file's name in capital letters, and the FAA's server
  gives the file under that name too.
- For the IFR enroute charts one question lists every zip file of a series,
  and the script picks the chart's by its name.
- For ten of the thirty terminal area zip files the service gave no
  address on 2026-12-23: Dallas-Ft Worth, Kansas City, Las Vegas,
  Minneapolis-St Paul, New Orleans, Puerto Rico-VI, Salt Lake City, San
  Diego, San Francisco and St Louis. It answered with the status 404, with
  the edition's number and date, and with an empty address, for the edition
  in effect and for the next one. All ten files were on the FAA's chart
  server. The cause is not known. Thirteen other spellings of six of the
  names got the same answer. So for a terminal area chart whose answer has
  an edition and no address, `cycle-look.sh` builds the address, from the
  edition's date and the zip file's name, in the form the service gives for
  the other twenty:
  `https://aeronav.faa.gov/visual/<month>-<day>-<year>/tac-files/<zip>.zip`.
  It names each such chart on its error stream. A built address counts as
  any other does, once the chart has been fetched from it. For that the
  chart list must give the zip file's name as the FAA's server has it. No
  address is built for another kind of chart. `scripts/cycle-look-test.sh`
  holds the script against answers of each form, and asks nobody. Held
  against the service's thirty saved answers for the edition of 12/24/2026,
  the script gave, for each of the thirty, the address its file had been
  fetched from, and built ten of them.
- On 2026-12-02 all six addresses it gave were there, and each file had the
  length of the copy kept on this repo.
- The script takes only addresses on `https://aeronav.faa.gov/`.

**The next edition.** The second question is the first with `edition=next` in
place of `edition=current`. Only the date of the next edition is used. The
script takes it for each chart like this:

- The answer's status must be 200 or 404. An edition that is not out yet may
  have no address, and only the date is needed.
- If an entry of the answer has an address that ends with the name of the
  chart's zip file, that entry is the chart's, as for the edition in effect,
  and its date is taken.
- Otherwise, if the answer has exactly one entry and that entry has no
  address, its date is taken.
- Otherwise there is no date, and the script fails.

The next edition's date must be later than the date of the edition in effect.
If it is not, the script fails in the same way. When the script fails, so
does the run: nothing is tiled and nothing is published. The owner decided on
2026-12-23 that a chart for which the FAA gives no next date fails the run.

For each chart `out/current/editions.json` holds `name`, `file`, `zip`,
`kind`, `editionNumber`, `editionDate`, `effectiveDate`, `expiryDate` and
`url`. "The manifest" says what `kind`, `effectiveDate` and `expiryDate` are.

On 2026-12-23, at 22:22 UTC, the service was asked four questions with
`edition=next`. The next edition was then the one of 12/24/2026, which was to
take effect the day after.

- For the Washington sectional it answered with the status 200, the number
  100, the date 12/24/2026 and an address with that date in it.
- For the Boston terminal area chart it answered with the status 200, the
  number 7, the date 12/24/2026 and an address.
- For the Dallas-Ft Worth terminal area chart, one of the ten that get no
  address, it answered with the status 404, the number 7, the date 12/24/2026
  and an empty address. That is the same form as for the edition in effect.
- For the IFR enroute low charts it answered with the status 200 and a list
  with every zip file of the series, each with the number 7 and the date
  12/24/2026.

The same day, at 22:29 UTC, the service was asked for the next edition of
all 89 charts, one question a chart. It gave the date 12/24/2026 for every
one of them:

| Charts | Status | Entries | Number | Address |
|---|---|---|---|---|
| The 54 sectionals | 200 | one | 100 | of the chart's zip file |
| 24 terminal area charts | 200 | one | 7 | of the chart's zip file |
| The other 10 terminal area charts | 404 | one | 7 | empty |
| The enroute chart | 200 | 36, the chart's own among them | 7 | one for each zip file |

The ten are the ten that get no address for the edition in effect. At 22:38
UTC `cycle-look.sh` itself ran, with both questions for each chart. It made
an entry for each of the 89, each with the `expiryDate` `2026-12-24`, and it
built the ten addresses. It took 52 seconds.

Not known: what the service answers for `edition=next` right after an edition
has changed, and whether it gives a date for every chart then. The edition
of 12/24/2026 was not in effect yet when this was written. If the service
gives no date for a chart, or names the edition in effect as the next one,
each run on the schedule fails, four times a day, until it gives one. Nothing
is published meanwhile.

## Between two editions

A chart is new when the set published last does not hold it in the edition
number and date that the FAA gives. There is one exception. Between 23:06 UTC
on 2026-12-23 and 02:38 UTC on 2026-12-24, the lookup service raised the
numbers of the 54 sectional charts by one and kept their dates, hours before
the new edition's date. A run on the schedule then published
`charts-2026-10-29-6` from the same FAA files as the set before. Its manifest
names the 54 as edition 100 of 10/29/2026. That number is the FAA's own
answer, and it does not fit those files.

So a chart is between two editions when the FAA gives a higher number with the
published date. While any chart is, nothing is new, and that holds for a
chart or a region that is new for another reason too: it waits with the rest.
`cycle-new.sh` prints a line for each chart between two editions, such as
"washington: the FAA gives edition 100 with the date of the published edition
99, 10/29/2026". Then it prints "the FAA's lookup is between two editions:
nothing is new until its dates change". A run on the schedule publishes
nothing, and its page shows a warning. A run by hand that asks to publish
still publishes. A number that went down with the same date is new, as it
was before.

This has one limit. If the FAA left a chart in that state, no run on the
schedule would publish a set until its date changed. Only the warning would
tell.

`scripts/cycle-new-test.sh` holds the rule, on made-up answers. The rule was
also tried on the Mac on the manifests of the two sets, with
`charts-2026-10-29-6` standing for what the FAA gave that night and
`charts-2026-10-29-5` as the set published last. The rule as it was names 54
charts as new and ends with `new=true`, as that run did. The rule as it is
names the 54 as between two editions and ends with `new=false`.

The workflow's step that runs `cycle-new.sh` now fails when the script
fails. Before, the pipe to `tee` hid a failure: with a manifest that is not
JSON, the step passed with no `new=` line, and the run ended as if nothing
were new. That was tried on the Mac too, with the step's own text and a
stand-in for `gh`.

## One chart

`cycle-chart.sh` does three things for a chart.

**It fetches the zip file** from the address the FAA named and unpacks it.
No checksum is known for a new edition beforehand. So the script takes the
SHA-256 of the zip file and of the chart file and writes them down, beside
the chart and later in the manifest. A chart that is there already, from
the same address and with the same checksum, is not fetched again.

**It tiles the chart and compares the tiles with GDAL's**, by running
`scripts/compare.sh` with `VIGEO_EDITION=current`. These are the checks of
[comparison.md](comparison.md), with the same thresholds:

| Check | In a cycle run |
|---|---|
| Positions agree with GDAL's | yes, with GDAL's positions made fresh |
| Both sides hold the same tiles | yes |
| Every pixel agrees with GDAL's, but for ties at full detail | yes |
| GDAL's lower zooms are viGeo's average of the zoom above | yes |
| No chart pixel lies outside the boundary | yes |
| The places measured on the sheet are cut away or kept | yes |
| The file is the sheet the boundary was measured on | yes |
| Memory stays within 256 MB, on 8 threads (16 before M15) | yes |
| One side moved by one pixel makes a check fail | yes |
| Snapshot of viGeo's earlier output | no: a new edition has none |
| Pictures in the docs | no: they belong to the pinned edition |
| Positions of the Hawaiian sheet's inset charts | no: their reference is saved for the pinned edition |

GDAL's side is made fresh in every run, from the same chart file, by GDAL
3.13.3 from its pinned container image.

**It leaves the tile file**, if every check passed, as
`out/current/tiles/<chart>.pmtiles`, with the chart's entry for the
manifest beside it. If a check fails, the script fails and leaves nothing
there.

## One region

`cycle-region.sh <region>` makes a region's overview file and holds it
against the charts' own tile files. [regions.md](regions.md) says what the
overview is, and what the check holds. The script has two parts,
`--overview` and `--check`, and does both when neither is named.

**It makes the overview.** Each chart of the region must be in
`testdata/current/`. One that is there already, from the address in
`editions.json` and with the checksum that was written down for it, is not
fetched again. Any other is fetched from the FAA and unpacked, as
`cycle-chart.sh` does it. Then `vigeo tile` merges the charts in the
region's order, with `--max-zoom` at the overview's top zoom. The tiler must
not have held more than 256 MB, by its own figure. The script writes down
the SHA-256 of each chart file that it merged, and of the overview file.

**It checks the overview** against each chart's tile file and entry in
`out/current/tiles/`, where `cycle-chart.sh` left them. In the workflow it
first takes them from the run's artifacts, one chart at a time. The overview
must still be the file that the first part made, of the charts and in the
order that `editions.json` has now. Each chart's two files are held against
`editions.json` with `cycle-manifest.sh --chart`. And each chart's entry
must name the very chart file that the overview was made from, by its
SHA-256: in the workflow the region's job fetches the charts a second time,
after the charts' jobs, and the FAA could have changed a file meanwhile.
Then the test `crates/cli/tests/region.rs` runs. It must pass, and each of
its checks must have printed its line: a run in which the test was passed
over succeeds too, and must not count.

**It leaves the overview**, if every check passed, as
`out/current/regions/<region>-overview.pmtiles`, with the region's entry for
the manifest beside it, as `<region>.json`. If something fails, the script
fails and leaves no entry, and without an entry the set is not complete.

The overview file carries three texts in its metadata, as a chart's tile
file does (see the next section):

- `name`: the names of the region's charts, with commas between them, in
  the region's order. The program names every merged file so, and has no
  option for another name.
- `description`: "The region lower-48: 37 FAA charts as one map, at the
  zooms up to 7. Each chart is cropped to its main body. The legend, the
  notes and scales in the margins, and any inset maps are left out. The
  zooms above 7 are in each chart's own tile file. The editions and the
  address of each of the FAA's full sheets are in the set's manifest. Not
  for navigation. Tiled by viGeo, (this repo's address)."
- `attribution`: "FAA charts. Not for navigation."

The description does not name each chart's edition and the address of its
full sheet, as a chart's own tile file does. It points to the manifest,
which has them for every chart. That is Claude's choice.

For the region `lower-48-enroute-low` the texts are the same, with that
name in the description. Its charts do not end at one zoom: their own tile
files go up to zoom 10, 11 or 12. "The zooms above 7 are in each chart's own
tile file" holds for it too, and each chart's entry in the manifest says
where its file ends.

## What the tiles say about themselves

The FAA has said that tailored versions of its charts are to keep all
notations and symbology of the originals. These tiles are cropped to the
chart's main body: the legend, the notes and scales in the margins, and any
inset maps are left out. The owner's answer to that, of 2026-12-02: the
tiles say so themselves, and say where the full sheet is.

Each tile file carries three texts in its metadata, which map viewers show:

- `name`: the chart, such as `Washington SEC`.
- `description`: "The FAA's chart Washington SEC, edition 99, dated
  10/29/2026, as map tiles. The chart is cropped to its main body. The
  legend, the notes and scales in the margins, and any inset maps are left
  out. The FAA's full sheet is at (the zip file's address). Not for
  navigation. Tiled by viGeo, (this repo's address)."
- `attribution`: "FAA chart. Not for navigation."

`vigeo tile` has two options for the last two, `--description` and
`--attribution`. The program itself knows nothing of editions or of the
FAA's addresses. The script makes the texts.

## The manifest

`cycle-manifest.sh` makes a set of the charts' tile files and the regions'
overview files. A set is complete when

- every chart of `editions.json` has its tile file and its entry, in the
  edition and from the address named there,
- every entry gives the chart's `kind`, `effectiveDate` and `expiryDate` as
  `editions.json` has them,
- every tile file has the length and the SHA-256 its entry gives,
- no tile file is there that belongs to no chart,
- every region of `editions.json` has its overview file and its entry, with
  the charts, their order and the top zoom named there, and the overview
  file has the length and the SHA-256 its entry gives,
- every chart of a region is a chart of the set,
- and no overview file is there that belongs to no region.

Anything less fails, and no manifest is written. A chart whose comparison
failed has left no tile file, and a region whose check failed has left no
entry. That is how one failed comparison or check blocks the whole set.

`cycle-manifest.sh` can be called in four ways:

- With no argument it does what is told above, for a set whose tile files
  are all in `out/current/tiles/` at once. That is how it is used on the
  Mac.
- With `--chart <chart>` it holds that chart's entry and tile file against
  the FAA's answer, with the same checks, and does no more. It writes and
  removes nothing.
- With `--region <region>` it does the same for one region's entry and
  overview file.
- With `--entries` it does what the first way does, but looks only at the
  entries, and not at the tile files. It is for a set whose tile files were
  taken one at a time and deleted after each was uploaded, as the publishing
  job does: see "Publishing". Each file was held with `--chart` or
  `--region` while it was there. An entry holds its file's length and
  SHA-256, so the manifest still says what each file was. A tile file that
  belongs to no chart or region still fails.

All four ways hold a chart entry's `kind`, `effectiveDate` and `expiryDate`
against `editions.json`. An entry that has other values, or none, fails, and
no manifest is written. All but `--chart` also need the list of regions in
`editions.json`, and stop without it.

`manifest.json` holds the cycle, a notice, the commit of viGeo that made
the tiles, an entry for each chart and, since M17, an entry for each region
(see below). A chart's entry:

```json
{
  "name": "hawaiian-islands",
  "chart": "Hawaiian Islands SEC",
  "editionNumber": 99,
  "editionDate": "10/29/2026",
  "source": {
    "url": "https://aeronav.faa.gov/visual/10-29-2026/sectional-files/Hawaiian_Islands.zip",
    "sha256": "919bc6a0…",
    "file": "Hawaiian Islands SEC.tif",
    "fileSha256": "480a89ea…"
  },
  "tiles": {
    "file": "hawaiian-islands.pmtiles",
    "bytes": 58540032,
    "sha256": "e459df15…",
    "format": "png",
    "tileSize": 256,
    "minZoom": 5,
    "maxZoom": 12,
    "count": 2863,
    "bounds": [-160.93671, 18.37697, -154.11538, 23.61729]
  },
  "leftOut": "The legend, the notes and scales in the margins, and any inset maps are left out.",
  "comparison": {
    "with": "GDAL 3.13.3",
    "passed": true,
    "positions": "the farthest from GDAL's is 1.514e-10 of a chart pixel, at -17425000 2250000",
    "structure": "2863 tiles on both sides, zoom 5 to 12",
    "pixels": "251576 of 187629568 differ from GDAL's, in 217 tiles; 0 of them have chart on one side only",
    "boundary": "0 of 126689078 chart pixels at the highest zoom lie outside it",
    "memory": "164.6 MB held at most on 16 threads, of a budget of 256 MB"
  }
}
```

`source` is the FAA's zip file and the chart file in it. `bounds` is the box
the tiles cover: west, south, east, north. The lines under `comparison` are
what the checks printed. The pixels that differ are all below full detail,
where GDAL takes some means that end in one half down: comparison.md has
that. Since 2026-12-04 the `pixels` line ends with the number of pixels at
full detail that are ties, which comparison.md tells too. The example above
has no such ending, and neither have the entries of tile files made before
that day.

The example is an entry of a set made before M15, with tiles of 256 pixels.
Since M15 the program makes tiles of 512 pixels, and an entry for the same
chart would have `tileSize` 512, the zooms 5 to 11, 789 tiles, and a memory
line that names 8 threads. Its file's size and SHA-256 are not known, because
no set has been made in the new form.

Since M17 an entry has three more fields, which the example does not have:

- `kind` is the kind of chart: `"sectional"`, `"terminal-area"` or
  `"enroute-low"`. It comes from the chart list, from the folder at the start
  of the chart's `served` line in `crates/faa-charts/charts.txt`:
  `vfr/sectional/`, `vfr/tac/`, or `enroute/` with `seriesType=low`.
  `vigeo charts` prints it as the fifth of the six parts of a chart's line.
  The sixth is the address that asks the lookup service for the next edition.
- `effectiveDate` is the edition's date, as year-month-day. It is the same
  day as `editionDate`, which stays in the FAA's form, such as `10/29/2026`.
- `expiryDate` is the date of the next edition, as year-month-day. The
  edition is in effect until the next one takes effect. The date comes from
  the lookup service: see "Asking the FAA".

For the example's chart and edition they would be `"kind": "sectional"`,
`"effectiveDate": "2026-10-29"` and `"expiryDate": "2026-12-24"`. `kind`
stands after `chart`, and the two dates stand after `editionDate`.
`cycle-chart.sh` copies the three from `editions.json` into the chart's
entry. If `editions.json` has none for the chart, the script stops before it
fetches anything.

Since M17 the manifest also has a list `regions`, after `charts`, with an
entry for each region in the order of their names:

```json
{
  "name": "lower-48",
  "charts": ["brownsville", "miami", "los-angeles", "…", "halifax"],
  "overview": {
    "file": "lower-48-overview.pmtiles",
    "bytes": 118054411,
    "sha256": "5563cf45…",
    "format": "png",
    "tileSize": 512,
    "minZoom": 2,
    "maxZoom": 7,
    "count": 326,
    "bounds": [-125, 24, -60.6214307, 49.1052504]
  }
}
```

`charts` has the `name` of each chart of the region, in the order in which a
reader draws them: the first at the bottom, and each later one over those
before it. Each is a chart of the same manifest. There are two regions,
`lower-48` and `lower-48-enroute-low`, with 37 charts each.
`overview` has the same fields as a chart's `tiles`. Its `maxZoom` is the
last zoom that a reader takes from the overview file: from the next zoom up
the charts' own files are drawn ([regions.md](regions.md)). The example is
from a dry run on the Mac, with the charts of edition 99: see "Tried here".
A region's entry has no `source` and no `comparison`: the charts' entries
have those. It also does not say at which zoom each of its charts ends. The
charts of `lower-48-enroute-low` end at three zooms, and each chart's own
entry has that zoom, as `tiles.maxZoom`.

No field that the manifest had before is renamed, removed or changed. A
reader that does not know the new fields, or the new list, can pass them
over. No set with them has been published.

## Publishing

A set is published as one GitHub release, named after the cycle:
`charts-2026-10-29`. The release holds one PMTiles file for each chart, since
M17 one overview file for each region, and `manifest.json`. A set that is made
again within a cycle, because a chart was added or viGeo changed, gets a
number after the date: `charts-2026-10-29-2`, and then `charts-2026-10-29-3`.

The release is made as a draft, which nobody else sees, and is published
only when every file is in it. A draft that could not be finished is
removed.

The draft is made first, with a note that says the set is not complete yet.
Then `scripts/cycle-publish.sh <tag>` fills it one chart at a time. For
each chart of `editions.json`, in that file's order, it

1. takes the chart's artifact, `tiles-<chart>`, from the run itself with
   `gh run download`. The artifact must hold `<chart>.pmtiles` and
   `<chart>.json` and nothing else.
2. checks them with `cycle-manifest.sh --chart <chart>`. The entry is held
   against the FAA's answer: the edition, its date and the address. Its
   comparison must have passed. And the tile file is held against the
   entry: its length and its SHA-256.
3. uploads the tile file into the draft, and deletes it. The entry stays.

Since M17 it then does the same for each region: it takes the region's
artifact, `region-<region>`, which must hold `<region>-overview.pmtiles` and
`<region>.json` and nothing else, checks them with
`cycle-manifest.sh --region <region>`, uploads the overview file into the
draft and deletes it.

When every file is in, `cycle-manifest.sh --entries` checks that every chart
and every region has its entry, and writes `manifest.json` and `notes.md`.
The manifest is uploaded last. The job then puts the notes on the release
and publishes it.

A step that fails stops everything after it. The draft then holds some
files, and the job's last step removes it. So nothing is published. What
changed in the order of the steps is that the check that the set is complete
now comes after the uploads into the draft, and not before the draft is
made.

A release takes up to 1000 files of up to 2 GiB each, with no limit on the
whole. The first six charts' files are 1.2 GB together, the thirty of the
second set are 8.13 GB, the forty-one of the third are 12.25 GB, the
fifty-four of the fourth, published on 2026-12-15, are 15.31 GB, and the
fifty-six of the fifth, published on 2026-12-18, are 15.39 GB. The largest
is 506 MB, in the third, fourth and fifth sets. GitHub's file server
answers requests for a part of a file, which is how a PMTiles file is
read. But it does not send the header a web page on another site needs to
read from it. So the files are for download, and for apps. A map page in a
browser needs another host, which is M14's question. "Copying a set to
another host", below, says how a set is copied.

These sets are in the form from before M15, with tiles of 256 pixels. M15
made the files smaller. Tiled again on the Mac in the new form, the 56 charts
come to 9.51 GB of tiles where these sets have 15.38 GB, and the largest
file, Great Falls', to about 331 MB where it is 506 MB. A set in the new form
has not been made. It is to come from a run of the cycle by hand, after CI
has passed on the pushed work and after a run by hand that does not publish
(the owner accepted this on 2026-12-22). The run that publishes is asked for
apart.

Until M17 there was no merged file: each chart had its own, and no rule
said which chart lies on top where two overlap. M17 gave the chart list that
rule, as a region's order, and the set an overview file for each region. A
merged file with every zoom is still not made: for the lower 48 states it
would be 6.45 GB, and a release file may be at most 2 GiB.

## Copying a set to another host

viGeo uploads a set to no host: the owner decided that on 2026-12-23. A set
is the GitHub release, and whoever serves the tiles copies a set to a host of
their own. viGeo has no script for that. This section says how a set is
found, copied and checked.

**What a set is.** A set is one release of the repo `AlexJVig/viGeo` whose
tag starts with `charts-`. The repo has other releases too: the sample charts,
with tags that start with `sample-chart-`, and it is to get the program's
own versions. Do not take the release that GitHub calls the latest: the
workflow publishes every set with `--latest=false`. On 2026-12-23 GitHub
called `sample-chart-washington-99` the latest release, and the newest set
was `charts-2026-10-29-5`.

**The newest set** is the newest published release whose tag starts with
`charts-`, by the time it was published. That is how the cycle's workflow
finds the set that was published last: the first command below is its own
line, with `--repo AlexJVig/viGeo` added. The README says it in other words:
the latest date, and for one date the highest number.

A release is made as a draft, and is published only when every file is in it.
So a published set is whole. The workflow does not change a set after
it has published it. A set that is made again is a new release with a new
tag.

**Copy every file of the release.** It holds `manifest.json`, one
`<name>.pmtiles` for each chart and, in a set made since M17, one
`<region>-overview.pmtiles` for each region.

**Check the copy.** The manifest tells whether a file came whole. For each
chart, `tiles.file` is the file's name, `tiles.bytes` its length and
`tiles.sha256` its SHA-256. For each region, `overview` has the same three
for its overview file. Check every tile file against them after the copy, at
the place it was copied to if that can be done. Do that before readers are
sent to the new set. The manifest holds no checksum of itself.

The three commands find the newest set, copy it into a folder named after its
tag, and check the SHA-256 of every tile file. On macOS,
`shasum -a 256 --check` takes the place of `sha256sum --check`. The check
prints a line for each file, and fails if one file is not the file that the
manifest describes.

Tried on the Mac on 2026-12-23: the first command, which gave
`charts-2026-10-29-5`, and the third, with `shasum`, on the 56 tile files and
the manifest that an earlier run of the cycle's scripts had left there. All
56 passed, in about a minute, and a file that was not whole failed. The
second command was not tried: it fetches a whole set, which is 15.39 GB for
the newest one. The workflow runs it with `--pattern manifest.json` in every
run, for the manifest alone.

```sh
tag="$(gh release list --repo AlexJVig/viGeo --limit 100 --exclude-drafts --json tagName,publishedAt \
  --jq '[.[] | select(.tagName | startswith("charts-"))] | sort_by(.publishedAt) | last | .tagName // empty')"
gh release download "${tag}" --repo AlexJVig/viGeo --dir "${tag}"
jq --raw-output '(.charts[].tiles, .regions[]?.overview) | "\(.sha256)  \(.file)"' "${tag}/manifest.json" |
  (cd "${tag}" && sha256sum --check)
```

The third command changed with M17, so that it checks the overview files
too. On a manifest from before M17, which has no `regions`, it prints the
same lines as the earlier form did. That was tried on the Mac on 2026-12-23,
on the manifest of 56 charts: the two forms' lines were the same. It was
also tried on a manifest with a region: see "A region in a set of
thirty-seven" under "Tried here".

## The workflow

`.github/workflows/cycle.yml` has four kinds of job. The third came with
M17, and has not run.

1. **Ask the FAA for the editions.** One job. It also fetches the manifest
   of the set published last and says which charts and regions are new.
2. **Tile and compare**, one job for each chart, side by side. Each fetches
   its chart from the FAA, runs `cycle-chart.sh`, and hands its tile file
   on. A job whose comparison fails hands on nothing.
3. **Merge and check**, one job for each region, and only if every chart's
   job passed. It runs `cycle-region.sh <region> --overview`, which fetches
   the region's charts from the FAA again and merges them. It removes the
   chart files, to free the disk. Then it runs `cycle-region.sh <region>
   --check`, which takes each chart's tiles from the run, and hands the
   overview file and the region's entry on. It may read the repo and the
   run's artifacts, and no more. Its limit is 120 minutes, which is
   Claude's choice: how long it takes on a runner is not known. It runs in a
   run by hand that does not publish too.
4. **Publish the set.** One job, and only if every chart's job and every
   region's job passed. It makes the release as a draft, fills it with
   `cycle-publish.sh`, one file at a time, and publishes it.

The job of the region `lower-48` needs room for the sectionals of the lower
48 states, which are 2.6 GB as unpacked files of edition 99, and after those
are removed for their tile files, which are 7.2 GB in the form since M15,
beside the checkout and the build. A runner guarantees 14 GB. The job of the
region `lower-48-enroute-low` needs far less: its chart files of edition 7
are 0.4 GB, and their tile files 0.8 GB. Each region's job has a runner of
its own, and the two fetch different charts.

Until 2026-12-05 the publishing job took the tile files of every chart at
once, in one step, and kept them on one disk. A GitHub runner guarantees 14
GB of disk. The set of thirty charts, 8.13 GB, went through that way on
2026-12-05: the job took the thirty files in 32 seconds and published them.
No step of the job printed how much disk the runner had, so how much room
was left is not known. The set of forty-one charts measures 12,254,374,815
bytes, as made on 2026-12-05, which is 12.25 GB, and fourteen sectionals
were still to come then. So the owner decided on 2026-12-05 that the
publishing job takes the tile files one at a time.

It makes the draft first. Then `cycle-publish.sh` takes each chart's
artifact from the run, holds the tile file against its entry, uploads it
into the draft and deletes it: see "Publishing". The script keeps one tile
file in its folder at a time. The largest of the forty-one is 506,262,009
bytes. How much more disk `gh` needs while it unpacks an artifact was not
measured. The manifest is written from the entries when every chart is in,
and goes into the draft last. The change was pushed on 2026-12-05, and the
job ran that day, for the set of forty-one: filling the draft took 13
minutes 37 seconds, and the whole job 13 minutes 47 seconds. It ran again
on 2026-12-15, for the set of fifty-four, which is 15.31 GB: filling the
draft took 17 minutes 47 seconds, and the whole job 18 minutes 3 seconds.
It ran a third time on 2026-12-18, on the schedule, for the set of
fifty-six, which is 15.39 GB: filling the draft took 13 minutes 24 seconds,
and the whole job 13 minutes 34 seconds. See "On GitHub".

Only the publishing job may write to the repo, and only to make releases.
It may also read the run's artifacts: it has `actions: read` beside
`contents: write`. A region's job may read the run's artifacts too, beside
`contents: read`. The other jobs can read the repo and no more. The
workflow uses no secret beside the token GitHub gives every run.

It was turned on in steps, by the owner's decision of 2026-12-02, each
step when the owner said so. All three were taken that day.

- **By hand only**, at first. The workflow starts from its "Run workflow"
  button on GitHub's Actions page. It tiles and compares, and publishes
  nothing unless "publish" is ticked. That stays as it is.
- **The first run that publishes**, by hand.
- **The schedule**: one run a day at first. On 2026-12-04 the owner made it
  four runs a day. A run on the schedule does nothing more when every
  chart is published in its edition in effect. When one is not, it tiles,
  compares and publishes all of them. One case waits: see "Between two
  editions".

An edition is published on the day the FAA's lookup service names it as the
one in effect, and not before. A run by hand has a second switch,
"fail-on-purpose", for the section after the next.

## The schedule

GitHub starts the scheduled runs by itself, on its own machines, from the
workflow as it stands on the main branch. Nobody's computer has to be on.

- **The hours are 04:17, 10:17, 16:17 and 22:17 UTC.** There was one run a
  day, at 10:17 UTC, until 2026-12-04. The owner decided on that day on
  four runs each day. The four hours lie six hours apart. 10:17 stays one
  of them, as it lies after the 09:01 UTC at which the FAA's editions are
  said to take effect on their date. That was looked
  for on the FAA's pages on 2026-12-02 and not found there, so it is not
  confirmed. At what hour the lookup service changes over is not known
  either. If it does so after 10:17 UTC and before 22:17 UTC, a later run
  of the same day is to find the new edition, where one run a day would
  have found it a day late.
- **GitHub does not promise the hour.** It may start a scheduled run late
  when it is busy, most of all at the full hour, and it may drop one. A
  dropped run now costs up to six hours, where it cost a day: the next one
  finds the same new edition. The first two runs, under the schedule of one
  a day, did not start at the set hour, and none started on 2026-12-03: see
  "On GitHub". That is why four runs a day were put to the owner. A run that
  finds nothing new takes about half a minute: 30 and 26 seconds were seen.
  The first run on the new schedule started at 13:19 UTC on 2026-12-05,
  which is 3 hours 2 minutes after the 10:17 UTC hour, and none started near
  04:17 UTC that day. The second started at 22:42 UTC that day, 25 minutes
  after the 22:17 UTC hour, and none started for the 16:17 UTC hour: see "On
  GitHub". Fourteen more runs started from 2026-12-06 to 2026-12-15:
  thirteen in the nine days to 2026-12-14, which is about one and a half a
  day, where four are asked for, and one at 07:40 UTC on 2026-12-15. None
  started after that one up to 20:50 UTC, when a run by hand was started.
  From 16:17 UTC on 2026-12-05 to that moment 41 runs were planned and 15
  started. The waits from one run to the next, from 13:19 UTC on 2026-12-05
  on, were 8.8 to 21.7 hours, 15.6 on average. That is longer than the six
  hours that the four hours lie apart, and a new edition can wait about a
  day before a run finds it. Seven more runs started from 2026-12-16 to
  2026-12-18, after waits of 21.1, 15.2, 6.5, 8.5, 9.6, 4.9 and 9.1 hours.
  The 4.9 is the shortest wait recorded. See "On GitHub". GitHub's record
  does not say which hour a run belongs to.
- **One run goes at a time.** The workflow's `concurrency` group lets one
  run go at once, so two runs cannot publish the same set.
- **A new chart is published like a new edition.** A chart that gets a
  `served` line in `charts.txt` is not in the published set. So the first
  scheduled run after it reaches the main branch tiles, compares and
  publishes a whole new set, with a number after the date. A run started
  by hand may do so first, as it did on 2026-12-15. A run on the schedule
  did so for the two Western Aleutian Islands charts, on 2026-12-18. A
  chart is to reach the main branch only when it is meant to be published.
- **A run that fails sends the owner a mail**, up to four times a day
  until the cause is dealt with. A run that finds nothing new tells
  nobody. It shows on the Actions page only.
- **GitHub may turn the schedule off** in a repo with no activity for 60
  days. See "Not checked yet".

## A failed comparison blocks publishing

With `VIGEO_FAIL_ON_PURPOSE=1`, the pixel check holds viGeo's tiles one
pixel east of where they are. That is the smallest mistake in position
there is, and the check must fail on it.

Tried on this Mac on 2026-12-02, with the Hawaiian chart:

```sh
VIGEO_FAIL_ON_PURPOSE=1 scripts/cycle-chart.sh hawaiian-islands
scripts/cycle-manifest.sh
```

The first command failed: 11.3 percent of the pixels at full detail
differed from GDAL's. It left no tile file for the chart, and took away the
one from the run before. The second then refused the set, with the other
five charts' files all there: "hawaiian-islands has no tiles: its
comparison failed or did not run". It wrote no manifest.

In the workflow the same happens across jobs: the chart's job fails, and
the publishing job does not start. That was tried on GitHub with
publishing asked for: the fourth run, under "On GitHub" below. On a
schedule, a chart that fails keeps failing on every run until the cause is
dealt with, and the set published before stays the newest one.

## Does a boundary hold from one edition to the next?

A boundary is measured on one edition of a chart. The cycle applies it to
every later one. To see whether that can work, edition 98 of the Washington
sectional, dated 09/03/2026, was tiled with the boundary that was measured
on edition 99:

```sh
VIGEO_EDITION=edition-98 scripts/compare.sh washington
```

- The two editions' files have the same size, 16708 by 12341 pixels, the
  same origin, pixel size and projection. They differ in their color table
  and in what is drawn.
- Every check passed. Both sides hold the same 6,866 tiles, and no pixel
  of zoom 12 differs from GDAL's. Positions agree within 2.6e-10 of a chart
  pixel.
- The boundary leaves the same 319,712,439 pixels of zoom 12 as on
  edition 99.
- Looked at in pictures, at zoom 12: the south-west corner lies on the two
  border lines, the cut-out covers the Norfolk inset with no trace of its
  frame at two opposite corners, and no blank paper shows at the
  north-east corner. All four places look as they do on edition 99.

So for this chart the boundary held over one change of edition. That is one
chart and one pair of editions.

**What the comparison cannot see.** Every comparison is between viGeo and
GDAL, and both are given the same boundary. If the FAA moved an inset on a
sheet, or redrew a sheet with another outline, both sides would cut in the
old place, agree with one another, and pass. The tiles would then show a
piece of legend or inset, or miss a piece of chart.

**The sheet check.** So one check holds the chart's file against the file
its boundary was measured on. It must have the same size in pixels, and its
four corners must lie in the same places, to about a meter. The chart list
has those numbers for each chart, in a `sheet` line. A chart whose file
differs fails, and with it the whole set, on every run, until somebody has
looked at the new sheet. Then either the new file's line goes into the
list, or the boundary is measured again. The failure names both files'
numbers and says so. [comparison.md](comparison.md) has the check. It was
built on 2026-12-02, when the owner said so, before a scheduled run could
publish an edition that nobody had looked at.

Edition 98 of the Washington sectional passes it: the file is 16708 by
12341 pixels with its corners where edition 99's are.

Since 2026-12-21 `vigeo tile` also measures the file it is given, the same
way and to the same 0.00001 degrees, and prints a notice on its error stream
when the file is not the sheet its chart's boundary was measured on. It tiles
all the same, with status 0, so it keeps nothing from being published: the
check above does. A file with an unknown name, and a chart with no `sheet`
line, get no notice. The words are in `crates/cli/src/sheet.rs`, and
[comparison.md](comparison.md) has them. `scripts/compare.sh` keeps only the
program's standard output, and `scripts/cycle-chart.sh` does not redirect
the error stream of `scripts/compare.sh`, so by the scripts' text the notice
would show in a run's log. That was not seen: the cycle has not run with
this program, which is not on `main`. None of the 66 chart files on the Mac
gave the notice.

**It is a sign and no proof.** A sheet of the same size and in the same
place can still have an inset in another place, or a legend that has
grown. Nothing in the cycle looks at what is drawn.

## Tried here

On 2026-12-02 the four scripts ran on this Mac for the six charts, in the
editions in effect, which were the sample set's then:

| Chart | Edition | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|---|
| Washington sectional | 99 | 6,866 | 244 MB | 2.6e-10 | 0 | 189 MB | 103 s |
| New York sectional | 99 | 8,531 | 393 MB | 2.5e-10 | 0 | 173 MB | 112 s |
| Point Barrow sectional | 99 | 9,650 | 326 MB | 1.9e-10 | 0 | 172 MB | 125 s |
| Hawaiian Islands sectional | 99 | 2,863 | 59 MB | 1.5e-10 | 0 | 165 MB | 70 s |
| Terminal area chart | 6 | 3,886 | 147 MB | 3.1e-10 | 0 | 157 MB | 54 s |
| IFR low L-34 | 6 | 4,661 | 59 MB | 1.0e-10 | 0 | 155 MB | 66 s |

The six files are 1.23 GB together. Each holds the sample set's tiles, byte
for byte, with the same directories: the two files of a chart differ in
their metadata only. The time is for the whole step: viGeo's tiling takes 5
to 15 seconds of it, and GDAL's side and the comparing take the rest.

The charts were on the disk already, from the sample set, and were not
fetched again for this. The fetching was tried by itself, from a zip file
on the disk: a chart is unpacked and stamped, a second run leaves it alone,
and a missing zip file or one without the chart in it fails.

### With the first five of the other sectionals

On 2026-12-02 the Charlotte, Cincinnati, Detroit, Atlanta and Jacksonville
sectionals got their boundaries, and the scripts ran on this Mac for
them, in edition 99. The lookup service was asked for all eleven charts.
The five chart files were on the disk from the survey of the other
sectionals, with their checksums written down, and were not fetched again.

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Charlotte sectional | 6,500 | 245 MB | 2.3e-10 | 0 | 204 MB | 113 s |
| Cincinnati sectional | 7,072 | 392 MB | 2.7e-10 | 0 | 179 MB | 120 s |
| Detroit sectional | 8,446 | 348 MB | 2.3e-10 | 0 | 182 MB | 118 s |
| Atlanta sectional | 6,604 | 384 MB | 1.6e-10 | 0 | 204 MB | 103 s |
| Jacksonville sectional | 5,277 | 189 MB | 1.3e-10 | 0 | 168 MB | 86 s |

Each passed every check, the places measured on its sheet among them. The
five files are 1.56 GB together. viGeo's tiling took 8 to 16 seconds of
each step. The numbers are of one run each, on a machine that was busy
with other work: an earlier run of the same five took up to 147 seconds a
chart and held up to 207 MB.

The manifest script then found the set complete, with the six tile files
that were there from before: eleven charts, 2.79 GB.

### With nine more of the other sectionals

On 2026-12-03 the Halifax, Montreal, Lake Huron, Green Bay, Chicago,
St. Louis, Memphis, New Orleans and Miami sectionals got their boundaries.
The scripts ran on this Mac for them, in edition 99: for Halifax on
2026-12-03, for the other eight on 2026-12-04. The lookup service was
asked on 2026-12-03, for all twenty charts, and not again on 2026-12-04.
The nine chart files were on the disk from the survey of the other
sectionals, with their checksums written down, and were not fetched again.

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Halifax sectional | 9,148 | 252 MB | 1.9e-10 | 0 | 156 MB | 197 s |
| Montreal sectional | 9,466 | 369 MB | 1.5e-10 | 0 | 171 MB | 124 s |
| Lake Huron sectional | 9,431 | 302 MB | 1.9e-10 | 0 | 155 MB | 192 s |
| Green Bay sectional | 9,740 | 292 MB | 1.9e-10 | 0 | 157 MB | 218 s |
| Chicago sectional | 8,461 | 353 MB | 8.9e-11 | 0 | 176 MB | 155 s |
| St. Louis sectional | 7,036 | 323 MB | 1.1e-10 | 0 | 178 MB | 112 s |
| Memphis sectional | 6,590 | 308 MB | 1.3e-10 | 0 | 193 MB | 140 s |
| New Orleans sectional | 5,510 | 204 MB | 1.7e-10 | 0 | 203 MB | 89 s |
| Miami sectional | 5,578 | 139 MB | 1.5e-10 | 0 | 177 MB | 93 s |

Each passed every check, the places measured on its sheet among them. The
nine files are 2.54 GB together. viGeo's tiling took 9 to 29 seconds of
each step. The numbers are of one run each, on a machine that was busy
with other work. For Montreal and Lake Huron the run is their second, as
told next.

Montreal and Lake Huron failed one check on their first run on
2026-12-04, the one that looks up the places measured on the sheet, and
passed the other 20. The script that measures the places had taken the
east edge's two places on row 15 of the sheet, in its north-east corner.
The north edge has blank paper there, 32 pixels deep on Montreal and 27 on
Lake Huron. So the place that was to be chart was blank paper, and the
cut-out takes it away, as it should. The places were wrong and the
boundaries were right. The script now takes no place in the corner where
the north and the east strip meet. It also tests every place against the
cut-outs before it writes them: a place that must be there may lie in no
cut-out, and a place on blank paper must lie in one. The two places of
each chart are now on row 86 (Montreal) and row 75 (Lake Huron).
Measuring all fourteen sheets of both groups again gave the same limits
and cut-outs, with no character changed, and the same places but for
those four lines. On their second run both charts passed all 21 checks,
and their tile files have the same sizes as on the first run.

The manifest script then found the set complete, with the eleven tile
files that were there from before: twenty charts, 5.33 GB. The largest of
the twenty files is New York's, 393 MB.

### With ten more of the other sectionals

On 2026-12-04 the Omaha, Kansas City, Wichita, Dallas-Ft Worth, Houston, San
Antonio, Brownsville, Cheyenne, Twin Cities and Billings sectionals got
their boundaries. The scripts ran on this Mac for them, in edition 99, on
2026-12-04. The lookup service was asked on 2026-12-04, for all thirty
charts. The ten chart files were on the disk from the survey of the other
sectionals, with their checksums written down, and were not fetched again.

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Omaha sectional | 9,167 | 341 MB | 9.3e-11 | 0 | 164 MB | 256 s |
| Kansas City sectional (failed, see below) | 7,019 | 284 MB | 2.7e-10 | 1 | 168 MB | 201 s |
| Wichita sectional | 7,127 | 240 MB | 7.0e-10 | 0 | 179 MB | 157 s |
| Dallas-Ft Worth sectional | 6,619 | 277 MB | 1.2e-10 | 0 | 175 MB | 149 s |
| Houston sectional | 5,709 | 217 MB | 1.4e-10 | 0 | 174 MB | 165 s |
| San Antonio sectional | 5,781 | 251 MB | 1.5e-10 | 0 | 187 MB | 121 s |
| Brownsville sectional | 5,412 | 203 MB | 1.2e-10 | 0 | 179 MB | 100 s |
| Cheyenne sectional | 9,184 | 375 MB | 9.8e-11 | 0 | 173 MB | 246 s |
| Twin Cities sectional | 10,314 | 323 MB | 1.1e-10 | 0 | 156 MB | 350 s |
| Billings sectional | 10,334 | 294 MB | 7.7e-11 | 0 | 158 MB | 312 s |

Nine of the ten passed every check, the places measured on their sheets
among them. The nine files that were kept are 2.52 GB together. viGeo's
tiling took 13 to 30 seconds of each step. The numbers are of one run each.
Kansas City's row is that of its run that failed: its tile file was not
kept.

Kansas City failed one check, `the_same_pixels_as_gdal`, and passed the
other 20. One pixel of 339,738,624 at full detail differs from GDAL's. It is
in tile 12/1026/1552, at column 99 and row 48 of the tile. viGeo's pixel is
184, 152, 152 and GDAL's is 168, 136, 136: two mauve tints, 16 apart in each
channel. The pixel's center falls on the sheet at column 16474.634489 and
row 884.999999999999, by PROJ's own program, run on the operation that
GDAL's reference is made with. That is 1.2e-12 of a pixel from the line
between sheet rows 884 and 885. viGeo's pixel has the color of sheet pixel
(16474, 884) and GDAL's has the color of (16474, 885). The four pixels
around it lie at least 0.026 of a pixel from such a line. At zoom 11, the
pixel that is averaged from it differs by 4, where 1 is allowed, and it is
the only pixel on that zoom that differs by more than 1. The check goes
through the zooms from 5 up and stops at the first that fails, which is why
its message names zoom 11. Zoom 12 fails too: one pixel differs there, by 16
at most, where none may.

The check on positions allows a millionth of a chart pixel. On the grid of
that check the two programs agree within 2.8e-10 of a chart pixel on this
chart. This center lies closer than that to the line between two pixels, so
the position check cannot say which side GDAL takes, and the two programs
may well fall on different sides of the line.

Why they fall on different sides was worked out afterwards, with arithmetic
of 70 digits done apart from both programs. GDAL was not run on this one
pixel. The rule that picks the chart pixel under a position is GDAL's,
ported in viGeo. It adds 1e-10 to the position before it drops the
fraction, so the row that decides here is 885 - 1e-10, not 885. viGeo reads
the projection's parameters from the chart file as doubles. With those, the
exact row is 884.9999999998828, which is 1.7e-11 under the deciding row:
row 884, which viGeo shows. GDAL's reference is made with the parameters to
15 figures. With those, the exact row is 884.999999999998, which is 9.8e-11
over the deciding row: row 885, which GDAL shows. So each program takes the
pixel that its own parameters give. The parameters differ beyond the 15th
figure, and that moves this center by about 1.2e-10 of a chart pixel.
[comparison.md](comparison.md) has the whole account, with what was not
looked at.

The check allowed no differing pixel at full detail, so it failed. Nothing
was changed for it on that run. What to do about such a pixel was for the
owner to decide, since the threshold is his. He decided on the same day:
see the next section. The third group was held back meanwhile, because a
chart that fails keeps the whole set from being published.

The manifest script then found the set incomplete and wrote no manifest:
Kansas City has no tiles, because the script keeps none for a chart that
fails. The twenty-nine tile files that are there, the twenty from before and
the nine of this group, are 7.85 GB together.

### After the owner's decisions on the third group

On 2026-12-04, after the run told of above, the owner made three decisions
that come with the third group.

- He accepted its ten boundaries.
- He decided that the pixel check lets a pixel at full detail differ when
  the test proves that it is a tie: a pixel whose center falls on the line
  between two chart pixels, where the two programs took different ones. At
  most 8 pixels of a chart may be ties. The owner did not choose that
  number. It was chosen when the rule was built. The pixels that are
  averaged from a tie are passed over at the lower zooms, and a merged set
  has no such allowance. [comparison.md](comparison.md) has the rule under
  "Ties". It is built in the test program, with 22 tests of its own that
  need no chart. The first line of the pixel check's output ends with the
  number of ties now, and the cycle puts that line into the manifest.
- He said to cut five places straight on the Montreal sectional (four) and
  the Lake Huron sectional (one), where a band of the chart lies over the
  tint's edge. Their boundaries changed. Montreal's cut-out got 316 corners,
  where it had 334, and Lake Huron's got 308, where it had 314. Both changed
  again on 2026-12-05: see the fourth group below. The places measured on
  their sheets did not change. [cropping.md](cropping.md) tells it.

The scripts ran again on this Mac on 2026-12-04, after all that, for the
three charts that the decisions touch: Kansas City because of the rule, and
Montreal and Lake Huron because their boundaries changed. The lookup service
was asked again, for all thirty charts, and named the same editions. The
three chart files were on the disk and were not fetched again.

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Kansas City sectional | 7,019 | 284 MB | 2.7e-10 | 1, a tie | 165 MB | 194 s |
| Montreal sectional | 9,466 | 369 MB | 1.5e-10 | 0 | 172 MB | 260 s |
| Lake Huron sectional | 9,431 | 302 MB | 1.9e-10 | 0 | 157 MB | 175 s |

Each passed every check. The test program reports 43 passed for each: the
21 checks and the 22 tests of the tie rule. The three files are 0.95 GB
together. viGeo's tiling took 15 to 33 seconds of each step. The numbers
are of one run each. Montreal and Lake Huron have as many tiles as on their
runs before. Their rows in the table of the nine charts above are of their
old boundaries, and stay as the record of that run.

Kansas City has one tie, the pixel of the run that failed: tile
12/1026/1552, column 99 and row 48. The check names the two chart pixels
that the colors come from, (16474, 884) and (16474, 885), and the center
lies 1.3e-10 of a chart pixel from the line between them. The other
339,738,623 pixels of zoom 12 agree with GDAL's. At the lower zooms, 7
pixels are passed over, one at each zoom from 11 down to 5. The rest of the
lower zooms are held to the thresholds as for any chart.

The manifest script then found the set complete: thirty charts, 8,133,615,762
bytes of tiles together, which is 8.13 GB. The largest of the thirty files
is New York's, 392,952,646 bytes. Twenty-seven of the thirty tile files are
those of the earlier runs, made before the tie rule. Each of those had no
differing pixel at full detail, and their lines in this manifest end
without the count of ties. The lines of the three new files end with it: 1
for Kansas City, 0 for Montreal and Lake Huron. A run on GitHub makes all
thirty files fresh.

The Washington sample, with `scripts/compare.sh`, passed with the changed
check and the thirty charts in the list: 43 tests passed, the snapshot is
unchanged at 6,866 tiles and 243,696,947 bytes, memory was 192.1 MB, and it
has no tie.

All of this was pushed on 2026-12-04, up to commit 58dc777, with the ten
charts. CI passed on it: run 47471855503, all eight jobs.

### With eleven more of the other sectionals

On 2026-12-05 the Great Falls, Seattle, Klamath Falls, San Francisco, Los
Angeles, Las Vegas, Salt Lake City, Denver, Albuquerque, Phoenix and El Paso
sectionals got their boundaries. The scripts ran on this Mac for them, in
edition 99, and for Twin Cities again, since one place of its boundary was
cut straight. The lookup service was asked on 2026-12-05, for all forty-one
charts. The eleven chart files were on the disk from the survey of the other
sectionals, with their checksums written down, and were not fetched again.

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Great Falls sectional | 10,284 | 506 MB | 1.7e-10 | 0 | 177 MB | 181 s |
| Seattle sectional | 10,308 | 483 MB | 1.1e-10 | 0 | 181 MB | 164 s |
| Klamath Falls sectional | 9,158 | 418 MB | 2.0e-10 | 0 | 186 MB | 113 s |
| San Francisco sectional | 7,120 | 336 MB | 7.3e-10 | 0 | 199 MB | 91 s |
| Los Angeles sectional | 5,845 | 274 MB | 7.0e-10 | 0 | 185 MB | 109 s |
| Las Vegas sectional | 7,351 | 370 MB | 2.2e-10 | 0 | 180 MB | 99 s |
| Salt Lake City sectional | 9,140 | 451 MB | 9.5e-11 | 0 | 174 MB | 98 s |
| Denver sectional | 7,290 | 375 MB | 1.2e-10 | 0 | 185 MB | 123 s |
| Albuquerque sectional | 6,637 | 276 MB | 1.1e-10 | 0 | 197 MB | 95 s |
| Phoenix sectional | 6,802 | 396 MB | 1.1e-10 | 0 | 197 MB | 121 s |
| El Paso sectional | 5,792 | 235 MB | 1.5e-10 | 0 | 194 MB | 74 s |
| Twin Cities sectional | 10,314 | 323 MB | 1.1e-10 | 0 | 154 MB | 137 s |

Each passed every check, the places measured on its sheet among them. The
test program reports 43 passed for each. The twelve files are 4.44 GB
together. viGeo's tiling took 10 to 23 seconds of each step. The numbers are
of one run each, on commit 8d335d6. No chart had a tie. Twin Cities' row is
of its boundary with the straight cut. Its row in the table of the ten
charts above is of the old boundary, and stays as the record of that run.

After that run the manifest script found the set complete: forty-one charts,
12,254,407,359 bytes of tiles together, which is 12.25 GB. The largest of
the forty-one files was Great Falls's, 506,269,375 bytes. Twenty-nine of the
forty-one tile files were those of earlier runs.

The Washington sample, with `scripts/compare.sh`, passed with the forty-one
charts in the list: 43 tests passed, the snapshot is unchanged at 6,866
tiles and 243,696,947 bytes, memory was 189.5 MB, and it has no tie.

**The boundaries changed after that run.** The same day, the boundaries of
twenty-four of the forty-one charts changed. Nine places on seven sheets
were cut straight, and the cut-outs of twenty-two charts were drawn again at
the ends of their sides. [cropping.md](cropping.md) tells both. The
twenty-four are Charlotte, Detroit, Halifax, Montreal, Lake Huron, Chicago,
Memphis, Omaha, Kansas City, Wichita, Dallas-Ft Worth, Houston, San Antonio,
Cheyenne, Twin Cities, Billings, Great Falls, Seattle, Klamath Falls, Los
Angeles, Denver, Albuquerque, Phoenix and El Paso. The scripts ran again on
this Mac for them.

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Charlotte sectional | 6,500 | 245 MB | 2.3e-10 | 0 | 204 MB | 73 s |
| Detroit sectional | 8,446 | 348 MB | 2.3e-10 | 0 | 183 MB | 112 s |
| Halifax sectional | 9,147 | 252 MB | 1.9e-10 | 0 | 152 MB | 107 s |
| Montreal sectional | 9,466 | 369 MB | 1.5e-10 | 0 | 175 MB | 153 s |
| Lake Huron sectional | 9,431 | 302 MB | 1.9e-10 | 0 | 157 MB | 109 s |
| Chicago sectional | 8,461 | 353 MB | 8.9e-11 | 0 | 172 MB | 109 s |
| Memphis sectional | 6,590 | 308 MB | 1.3e-10 | 0 | 198 MB | 87 s |
| Omaha sectional | 9,167 | 341 MB | 9.3e-11 | 0 | 167 MB | 121 s |
| Kansas City sectional | 7,019 | 284 MB | 2.7e-10 | 1, a tie | 168 MB | 85 s |
| Wichita sectional | 7,127 | 240 MB | 7.0e-10 | 0 | 182 MB | 89 s |
| Dallas-Ft Worth sectional | 6,619 | 277 MB | 1.2e-10 | 0 | 174 MB | 86 s |
| Houston sectional | 5,709 | 217 MB | 1.4e-10 | 0 | 177 MB | 72 s |
| San Antonio sectional | 5,781 | 251 MB | 1.5e-10 | 0 | 189 MB | 75 s |
| Cheyenne sectional | 9,184 | 375 MB | 9.8e-11 | 0 | 172 MB | 110 s |
| Twin Cities sectional | 10,314 | 323 MB | 1.1e-10 | 0 | 150 MB | 146 s |
| Billings sectional | 10,334 | 294 MB | 7.7e-11 | 0 | 151 MB | 135 s |
| Great Falls sectional | 10,284 | 506 MB | 1.7e-10 | 0 | 184 MB | 172 s |
| Seattle sectional | 10,308 | 483 MB | 1.1e-10 | 0 | 182 MB | 157 s |
| Klamath Falls sectional | 9,158 | 418 MB | 2.0e-10 | 0 | 185 MB | 111 s |
| Los Angeles sectional | 5,845 | 274 MB | 7.0e-10 | 0 | 187 MB | 111 s |
| Denver sectional | 7,290 | 375 MB | 1.2e-10 | 0 | 184 MB | 121 s |
| Albuquerque sectional | 6,637 | 276 MB | 1.1e-10 | 0 | 199 MB | 85 s |
| Phoenix sectional | 6,802 | 396 MB | 1.1e-10 | 0 | 194 MB | 114 s |
| El Paso sectional | 5,792 | 235 MB | 1.5e-10 | 0 | 200 MB | 78 s |

Each passed every check, the places measured on its sheet among them. The
test program reports 43 passed for each. The farthest position of any is
7.0e-10 of a chart pixel, where a millionth is allowed. The twenty-four
files are 7.74 GB together. A run took 72 to 172 seconds, and viGeo's tiling
9 to 21 seconds of that. Memory was 150 to 204 MB, under the budget of 256
MB. The numbers are of one run each, on 2026-12-05, on commit 892df8b.

Kansas City has one tie, the same pixel as before: tile 12/1026/1552, column
99 and row 48. The check names the two chart pixels that the colors come
from, (16474, 884) and (16474, 885), and the center lies 1.3e-10 of a chart
pixel from the line between them. It is the one pixel of zoom 12 that
differs. At the lower zooms, 7 pixels are passed over. No other chart has a
tie.

Halifax has 9,147 tiles, where it had 9,148 in the run before. The other
twenty-three have the tile counts of the run before. The tile that went is
12/1262/1419, at the sheet's north-west corner. It lies above the sheet but
for its lower right corner, and it held ten chart pixels, in its last row.
With the corners drawn again at the west end of the north side, the cut-out
takes those ten, and a tile with no chart is not written. The old cut-out
and the new one both lie within the pixel and a half of the measured cut
there. The straight cut on Halifax's north side changes pixels in four
tiles and takes none away. The tile file was read to check it: its header
counts 9,147 tiles, and that tile is not among them.

The manifest script then found the set complete again: forty-one charts,
12,254,374,815 bytes of tiles together, which is 12.25 GB. The largest of
the forty-one files is Great Falls's, 506,262,009 bytes. Seventeen of the
forty-one tile files are those of earlier runs, with the same bytes as in
the manifest after the first run. The twenty-four that were made again all
differ from the files of that manifest. See "The workflow" for what a set of
this size means for the publishing job.

The Washington sample, with `scripts/compare.sh`, passed again on the same
commit: 43 tests passed, the snapshot is unchanged at 6,866 tiles and
243,696,947 bytes, memory was 197.4 MB, and it has no tie.

The owner accepted the fourth group on 2026-12-05, and with it the nine
straight cuts and the new corners. It was pushed the same day, when the
owner said so, and put eleven charts into the cycle: see "On GitHub".

### Publishing one chart at a time

The publishing job was changed on 2026-12-05 to take the tile files one at
a time (commit 88fc7da): see "The workflow". It was tried on this Mac the
same day, with the forty-one tile files of that day and a stand-in for
`gh`. The stand-in is a small script. Where the real `gh` takes an artifact,
it copies from a folder. Where the real one uploads to a release, it copies
into a folder. At each call it writes down how many tile files lie in the
script's folder. The tests ran in copies of the scripts in scratch folders,
with bash 3.2.

| Test | Result |
|---|---|
| `cycle-manifest.sh` with no argument, the old script and the new, on the forty-one | The same bytes of `manifest.json` (63,403 bytes) and of `notes.md` (4,588 bytes). The same messages and exit on a set with seven faults. The new manifest is the Mac's manifest of the forty-one, but for the commit it names. |
| `--chart`, for each of the forty-one | Passed. |
| `--chart`, on a file with one byte changed and the same length, a file one byte shorter, an entry with another edition number, an entry whose comparison did not pass, a missing file, and a name that is no chart of the list | Failed each time. It wrote and removed nothing. |
| `--entries`, with the forty-one entries and no tile file | The same bytes of manifest and notes as with no argument. |
| `--entries`, with an entry missing, an entry of another edition, an entry that did not pass, and a tile file that belongs to no chart | Failed each time. |

`cycle-publish.sh` was tried with all forty-one charts. It made 41 takes and
42 uploads. At every take no tile file lay in the folder, and at every
upload of a tile file exactly one. The most there at one time was
506,262,009 bytes, against 12,254,374,815 for the set. The folder that stood
for the release held the forty-one tile files and the manifest. Each tile
file had the length and SHA-256 the manifest gives, and the manifest was
byte for byte the one that the way with no argument writes.

In that run each artifact was unpacked into the folder itself, which is
what `gh` 2.106.0's own help says of a single named artifact. With three
small charts (Hawaiian Islands, the terminal area chart and L-34) the script
was tried with the other way too, a folder named after the artifact, and it
worked. The three were then used for what must fail:

- With one byte changed in the second chart's file, it stopped there. The
  first chart's file was in the "release" and no more, no manifest was
  written or uploaded, and the third chart was never taken.
- It did the same with the second chart's artifact missing, and with a
  third file in the artifact, where the message names the artifact.
- Without a tag, or without the run's number, it stopped before any call.

The workflow file parses as YAML. `shellcheck` and `actionlint` are not
installed on the Mac and were not run. The tests above are of the Mac. The
job ran on GitHub the same day, on its good path only: see "On GitHub".

### The comparison with GDAL's other build

The comparison's numbers that differ between the Mac and GitHub (see "On
GitHub") were looked into on the Mac on 2026-12-05. GDAL's pinned image
holds a build for Arm, which the Mac runs, and a build for x86-64, which
GitHub runs. Two charts were run with each: the Baltimore-Washington
terminal area chart and the Washington sectional. The x86-64 build was
taken by its digest and run emulated on the Mac, with the owner's go for
the download of 40 MB. No file of the repo was changed: `scripts/compare.sh`
ran as it is. All four runs passed.

| Chart | GDAL's build | `pixels`: differ from GDAL's | `positions`: the farthest from GDAL's |
|---|---|---|---|
| Baltimore-Washington terminal area chart | Arm | 684,492 of 254,672,896, in 211 tiles | 3.080e-10 of a chart pixel, at -8520000 4664000 |
| Baltimore-Washington terminal area chart | x86-64 | 685,687 of 254,672,896, in 211 tiles | 2.836e-10, at -8488000 4792000 |
| Washington | Arm | 869,918 of 449,970,176, in 292 tiles | 2.601e-10, at -8180000 4320000 |
| Washington | x86-64 | 869,916 of 449,970,176, in 292 tiles | 2.473e-10, at -8040000 4320000 |

What it showed, in short:

- The `pixels` line goes with GDAL's build. The x86-64 build, run on the
  Mac, gives GitHub's count for both charts, and the Arm build gives the
  Mac's.
- GDAL's two builds differ only below the highest zoom, by 1, at means
  ending in one half that one build takes up and the other down.
- GDAL's reference positions differ between its two builds in their last
  digits. The largest difference seen is 1.0e-10 of a chart pixel.
- viGeo's own positions have other last bits on Linux than on macOS. The
  largest difference seen is 6.9e-11 of a chart pixel. (Since 2026-12-18,
  M13: a wider measurement found 1.346e-10, and since M13 viGeo's positions
  are the same bits on macOS, on Linux on Arm and in wasm, and the test of
  the bits passes on GitHub's x86-64 machine, in CI run 50408602332.)
- viGeo's tiles are the same bytes on macOS and on Linux for three charts,
  the Kansas City tie included. (Since 2026-12-18, M13: all 56 charts of the
  published set, tiled again with M13's code, are the same bytes as the
  published files, on the Mac and on Linux on Arm.)
- One line is not accounted for: Washington's `positions` line on GitHub,
  2.074e-10 at -8640000 4260000. None of the four combinations tried on the
  Mac gives it. (Since 2026-12-18, M13: part of it is known. The last part
  of this page, "Not checked yet", and [comparison.md](comparison.md) tell
  what.)

The detail is in [comparison.md](comparison.md), under "GDAL's two builds,
and viGeo on two platforms".

### With thirteen more of the other sectionals

The Cape Lisburne, Nome, Fairbanks, Dawson, Bethel, McGrath, Anchorage,
Seward, Juneau, Ketchikan, Kodiak, Cold Bay and Dutch Harbor sectionals, the
Alaska sectionals of the fifth group, got their boundaries. The scripts ran
on this Mac for them on 2026-12-15, in edition 99, and for Phoenix and El
Paso again, since their east sides were measured again that day: see
[cropping.md](cropping.md). The lookup service was asked on 2026-12-15, for
all fifty-four charts. The fifteen chart files were on the disk already,
with their checksums written down, and were not fetched again.

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Cape Lisburne sectional | 8,796 | 255 MB | 1.2e-10 | 0 | 174 MB | 136 s |
| Nome sectional | 6,582 | 276 MB | 9.8e-11 | 0 | 209 MB | 131 s |
| Fairbanks sectional | 6,549 | 355 MB | 1.3e-10 | 0 | 213 MB | 130 s |
| Dawson sectional | 6,541 | 265 MB | 1.0e-10 | 0 | 190 MB | 113 s |
| Bethel sectional | 5,450 | 194 MB | 9.6e-11 | 0 | 188 MB | 104 s |
| McGrath sectional | 4,804 | 231 MB | 4.4e-10 | 0 | 216 MB | 94 s |
| Anchorage sectional | 4,785 | 265 MB | 4.4e-10 | 0 | 199 MB | 89 s |
| Seward sectional | 2,664 | 145 MB | 5.1e-10 | 0 | 198 MB | 52 s |
| Juneau sectional | 13,300 | 395 MB | 9.1e-11 | 0 | 141 MB | 340 s |
| Ketchikan sectional | 11,557 | 174 MB | 1.7e-10 | 0 | 155 MB | 170 s |
| Kodiak sectional | 15,123 | 336 MB | 1.0e-10 | 0 | 139 MB | 223 s |
| Cold Bay sectional | 7,135 | 88 MB | 1.8e-10 | 0 | 133 MB | 88 s |
| Dutch Harbor sectional | 11,054 | 74 MB | 1.7e-10 | 0 | 127 MB | 197 s |
| Phoenix sectional, east side measured again | 6,799 | 396 MB | 1.1e-10 | 0 | 191 MB | 129 s |
| El Paso sectional, east side measured again | 5,792 | 235 MB | 1.5e-10 | 0 | 196 MB | 96 s |

Each passed every check, the places measured on its sheet among them. The
test program reports 43 passed for each. No pixel differs at the highest
zoom, and no chart had a tie. The farthest position of any is 5.1e-10 of a
chart pixel, where a millionth is allowed. The fifteen files are 3.68 GB
together. A run took 52 to 340 seconds, and viGeo's tiling 5 to 24 seconds
of that. Memory was 127 to 216 MB, under the budget of 256 MB, and the most
was McGrath's. The numbers are of one run each, on 2026-12-15, on commit
cc87717 with the changes of this group not committed. Zoom 11 is the highest
for Cape Lisburne, Nome, Fairbanks, Dawson, Bethel, McGrath, Anchorage and
Seward, and zoom 12 for the other five, and for Phoenix and El Paso.
Phoenix's row is of a second run, made after its east side was measured as
two stretches. Kodiak's is of a second run too, made while the size of its
working folder was read every second: the folder held 678,216 KB at most, as
`du -sk` counts.

Kodiak has 15,123 tiles, the most of any chart so far. The most of the
forty-one charts before this group was Billings's, 10,334, and Juneau,
Ketchikan, Kodiak and Dutch Harbor all have more. The fewest of the fifteen
is Seward's, 2,664.

After that run the manifest script found the set complete: fifty-four
charts, 15,306,233,702 bytes of tiles together, which is 15.31 GB, in
408,045 tiles. The thirteen new files are 3,052,067,084 bytes together,
which is 3.05 GB. The largest of the fifty-four files is still Great
Falls's, 506,262,009 bytes, and the smallest is Hawaiian Islands',
58,540,032 bytes. The forty-one of the third set on GitHub are 12.25 GB. The
fifty-four were published on 2026-12-15 as the fourth set, with the same
bytes: see "On GitHub".

The Washington sample, with `scripts/compare.sh`, passed with the fifty-four
charts in the list: 43 tests passed, the snapshot is unchanged at 6,866
tiles and 243,696,947 bytes, memory was 193.7 MB, and it has no tie.

**What a run on GitHub was to meet.** This is what was known before the run
of 2026-12-15, which "On GitHub" tells of. The longest chart job of the set
of forty-one took 361 seconds, Great Falls's, and the publishing job 827
seconds, in run 47578352917. A chart job and the publishing job may each
take 45 minutes. The publishing job's filling of the draft took about 20
seconds a chart, so fifty-four charts would take about 18 minutes at the
same rate, which is a count from one run and not a measurement. How long the
thirteen would take on GitHub's machines was not known: the longest on the
Mac was Juneau's, and Kodiak writes the most tiles. GitHub ran twenty chart
jobs at once in that run. A set of fifty-four, 15.31 GB, is more than the 14
GB of disk that a runner guarantees, and the publishing job takes one tile
file at a time, the largest 506 MB. Whether GitHub takes the artifacts of
fifty-four charts, 15.31 GB, had not been tried.

The owner accepted the group on 2026-12-15. When this was written it was not
pushed, and the cycle on GitHub had forty-one charts. It was pushed the same
day, at 16:45 UTC, when the owner said so. A run started by hand after that
tiled and compared all fifty-four and published a whole new set: see "On
GitHub".

### The fifty-four charts, byte for byte, with the new code

The code that lets viGeo tile a chart across the 180° meridian touches the
steps that tile every chart: the box of the outline, how the raster is cut
into layers for tiling, how the boundary is placed, and the header of the
PMTiles file. So on 2026-12-16 the charts of the cycle were tiled again,
to see that none of their bytes changed. The tiler was built twice, from
commit 9665c1b, which has none of the new code, and from commit 69f435b,
which has it and not yet the two new charts. Each build tiled all fifty-four
charts one after another, with `--threads 16` and with the description and
attribution texts that the chart's `edition.json` gives, as `compare.sh` has
it do for a chart of the cycle. The SHA-256 of each file was held against
the one in the chart's entry from the run of 2026-12-15, in
`out/current/tiles/`, which is the set that was published as the fourth
set.

| Build | Files the same as the published ones | Time |
|---|---|---|
| Commit 9665c1b | 54 of 54 | 1,355 s |
| Commit 69f435b | 54 of 54 | 1,539 s |

The lists of SHA-256 of the two runs are the same but for the line with the
time. The two builds also gave the same `vigeo charts`, 54 lines, and the
same `vigeo info` for each of the 54 charts, with the polygons of its
boundary. The times are of one run each. The difference between them was
not looked into, and the proof does not depend on it. A chart that is
published does not change with the new code. The comparison with GDAL was
not run again for the fifty-four. It was run for the Washington sectional
and for L-34, with the scripts and the test file as they were and as they
are: see "A chart that crosses the 180° meridian" in
[comparison.md](comparison.md), which also tells how the scripts that make
GDAL's side were shown to give the same numbers for the other charts.

### The two Western Aleutian Islands charts, in a set of fifty-six

On 2026-12-16 the four scripts ran on this Mac for the two charts of the
Western Aleutian Islands sectional, in edition 99, with the fifty-four that
were there. Nothing was fetched. The stamp of each chart, which
`cycle-chart.sh` writes after a fetch, was written from the recorded
checksums of the zip file, which were written down on 2026-12-02, and of the
chart file, so the script found both charts as fetched and downloaded
nothing. The record of the fourth set's local run, its `editions.json`, its
54 entries and its manifest, was copied before the run, to hold the new
ones against it.

`cycle-look.sh` listed fifty-six charts. It named edition 99, dated
10/29/2026, for the two new ones, at the address of their one zip file.
`cycle-chart.sh` then passed both:

| Chart | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|
| Western Aleutian Islands West sectional | 5,978 | 37 MB | 1.7e-10 | 0 | 122 MB | 106 s |
| Western Aleutian Islands East sectional | 6,125 | 42 MB | 1.7e-10 | 0 | 134 MB | 92 s |

Each passed every check, the places measured on its sheet among them. The
test program reports 52 passed for each. No pixel differs at the highest
zoom, and neither chart has a tie. The two files are 37,206,435 and
42,493,174 bytes, which is 79,699,609 together. viGeo's tiling took 8.1 and
6.4 seconds of each step. The numbers are of one run each. East's file is
258 bytes longer than the one in its snapshot, 42,492,916 bytes, and holds
the same directories and the same tiles: the metadata of the cycle's file
has the description and attribution texts of `edition.json`.

The manifest script then found the set complete: "The set of cycle
2026-10-29 is complete: 56 charts." The 54 entries of the charts that were
in the fourth set are the entries of the fourth set, byte for byte. The
fifty-six files are 15,385,933,311 bytes of tiles together, which is 15.39
GB, in 420,148 tiles, 80 MB more than the fifty-four. The largest is still
Great Falls's, and the smallest is now West's. East's entry gives its
`bounds` as -180, 51, 180 and 53.28732, the header's box for a chart that
crosses the meridian, as "The charts" tells, and West's gives 168.1677929,
51, 178.6530588 and 53.2590046. A set of fifty-six is more than the 14 GB
of disk that a runner guarantees, as the fifty-four were, and the
publishing job takes one tile file at a time. That was not tried on GitHub
then. It was tried there on 2026-12-18: see "On GitHub".

### The kind and the two dates in the manifest

On 2026-12-23, for the first block of M17. Nothing ran on GitHub, and no
chart was fetched.

**The lookup.** `scripts/cycle-look-test.sh` makes 33 checks on saved
answers, and all pass. To see that it can fail, the script was broken in
nine ways, one at a time, each on a copy: no check of the order of the two
dates, a next date that may be the same day, a next answer of any status, a
next answer with the status 404 not taken, the first entry of a next answer
whatever its address, no date from a next answer without an address, the
dates compared as the FAA writes them, no `expiryDate` written, and any
kind taken. The test failed each time. The part of the script that asks the
service was run with a stand-in for `curl`: a missing next date, a next date
that is not later, a missing edition in effect and a question with no answer
each stopped it, and it showed the answer or the answers concerned.

Then the script itself ran, at 22:38 UTC: see "Asking the FAA". With `kind`,
`effectiveDate` and `expiryDate` taken away, its `editions.json` was the one
that the script had written before the change, earlier that day, for all 89
charts. `cycle-new.sh` read the new file, and named the 33 new terminal area
charts as not published, against the Mac's manifest of 56 charts.

**A chart's entry.** `cycle-chart.sh` was not run, because it fetches a
chart. Its last command, which writes the entry, was taken out of the
script's own text and run by itself, with the values of the entry and the
tile file that an earlier run had left on the Mac, for each of the 56 charts
that have them. With the three fields taken away, each new entry was the
saved one. The lines that read `editions.json` were run in the same way: an
entry of `editions.json` without one of the three fields stopped them, at a
line of the script that stands before the one that removes old tiles and
before the fetch.

**The manifest.** In a scratch tree, with a copy of `cycle-manifest.sh`:
the 56 saved entries, each with the three fields of the real
`editions.json`, and that file cut down to those 56 charts. `--entries`
wrote a manifest of 56 charts: 54 with the kind `sectional`, one
`terminal-area` and one `enroute-low`, each with `effectiveDate`
`2026-10-29` and `expiryDate` `2026-12-24`. With the three fields taken
away, its 56 charts were those of the manifest that an earlier run had left
on the Mac, written on 2026-12-17 at 04:08 UTC, and the cycle, the notice
and the repository were the same. An
entry without the fields, one with another `expiryDate`, one with another
`effectiveDate`, one with another `kind`, an `editions.json` without a
chart's `expiryDate` and a missing entry each made `--entries` fail and
leave no manifest, with an error that named the chart. `--chart` passed for
a good entry with its tile file, and failed for one with another
`expiryDate`. The 33 new terminal area charts were not in this: the Mac has
no entry of the cycle for them.

**The tiles.** The Washington sectional, tiled by the program as built
before the change and after it, gave the same file both times, with the
SHA-256 that the README gives. The first four parts of each of the 89 lines
of `vigeo charts` were as before.

### A region in a set of thirty-seven

On 2026-12-23, for the second block of M17. Nothing ran on GitHub, and no
chart was fetched. The scripts ran in a scratch tree: a copy of `scripts/`,
with `editions.json` as the Mac has it for edition 99, with the list of
regions added by the lookup's own code, and the 37 sectionals of the lower
48 states, each tiled alone in the form since M15, as the charts' tile
files. Their entries were made up from the entries of an earlier run, with
the checksums of the chart files that are on the Mac. In place of `curl`
stood a program that fails and writes down that it was called, and in place
of `gh` one that serves artifacts from a folder and takes uploads into
another.

**The lookup.** `scripts/cycle-look-test.sh` makes 41 checks, eight of them
new, and all pass: a list of two regions with the charts in each region's
order, no region at all, a region with a chart that has no entry, and lines
that are not a name, a zoom and charts. The script's asking form was not
run. Its new last lines were run by themselves on saved entries: the
charts' entries came out as before, and a region that names a chart with no
entry stopped it before `editions.json` was written.

**New or not.** `cycle-new.sh`, with a manifest that has the region as
`editions.json` has it, said `new=false`. With a manifest without `regions`,
with two charts of the region in another order, with another top zoom, with
another name or with one chart fewer, it said `new=true` each time, and
named the region. Its lines for the charts were as before.

**The region.** `scripts/cycle-region.sh lower-48` ran twice, the second
time by Claude's hand, at load averages of 14 to 55. Each time the stand-in
for `curl` was not called, because every chart was there already. The tiler
printed, in the second run:

```
zooms 2 to 7, 512-pixel tiles: 326 written, 0 empty and skipped, 118.0 MB, 245.7 s on 8 threads, 210.2 MB of memory at most
```

and the test printed the four lines that [regions.md](regions.md) shows,
in 28.7 seconds. In the first run the tiler took 236.5 seconds and held
201.4 MB, and the test took 13.4 seconds. The whole script took 262 and 288
seconds. Both runs made the same overview file: 118,054,411 bytes, with the
SHA-256 `5563cf45…a4a5`. Its 326 tiles are, byte for byte, those of an
overview made without a description, which differs in its metadata only.

It failed, and wrote no entry, in each of these cases: a chart's tile file
with one byte more, a chart's entry that names another chart file than the
one the overview was made from, an overview that is not the file that the
first part made, the same with the written checksum changed to fit (the test
then fails: on an overview in another order, on one with one pixel changed,
and on one with a byte of a tile changed), a region that is not in
`editions.json`, a region whose order changed between the two parts, a
stand-in test that passes and prints no line of a check, and a stand-in
tiler that says 256.1 MB. A tiler that says 256.0 MB passes.

The fetch was tried with another stand-in for `curl`, one that serves a zip
file made on the Mac from the Washington chart, in a tree with a `testdata/`
of its own: a fetch that fails and a zip file without the chart each stopped
the script and left no folder behind, a good zip file was unpacked and its
checksums written down, a second run fetched nothing, and a changed chart
file was fetched again.

**The manifest.** `cycle-manifest.sh`, with no argument and with
`--entries`, wrote the same `manifest.json` and `notes.md` for the 37 charts
and the region. Without the key `regions` the manifest is, byte for byte,
the one that the script from before the change writes from the same
entries. `--region lower-48` passed. Each of these failed and left no
manifest: the region's entry missing, two charts in another order, another
top zoom, another file name, another name, the overview file changed by one
byte or missing, a `.pmtiles` file in `out/current/regions/` that is no
region's overview, a chart of the region that is not in the set, a chart
named `lower-48-overview`, and an `editions.json` without `regions`.

**Publishing.** `cycle-publish.sh` took the 37 charts' artifacts and then
the region's, and made 39 uploads: the 37 tile files in the order of
`editions.json`, the overview file, and the manifest last. Each of the 38
tile files in the stand-in release had the length and the SHA-256 that the
manifest gives, and no tile file was left behind. With the region's artifact
missing, or with a third file in it, the script stopped after the 37 charts,
and uploaded no manifest.

**The region's check as the workflow runs it.** With `GITHUB_RUN_ID` set
and no tile file there, `cycle-region.sh lower-48 --check` took the 37
artifacts one at a time and passed. With one chart's artifact missing it
failed and wrote no entry.

**The copy check** of "Copying a set to another host", in its form since
M17, on the 37 tile files, the overview file and that manifest: 38 lines,
all OK. With one byte of the overview file changed, the overview's line
failed.

**The workflow** is valid YAML, by Ruby's reader. It has not run.

A helper built this part and ran each proof. Claude read the whole change
and ran every proof again, and saw the Mac's own `out/current/` and
`testdata/` with the same files after as before.

### With the thirty-six IFR enroute low charts

On 2026-12-23, on the Mac, for the other thirty-six IFR enroute low charts,
from the files of edition 7, dated 12/24/2026. Nothing was pushed, and nothing
ran on GitHub. Each chart was tiled from its file and compared with GDAL by
`VIGEO_EDITION=enr-edition-7 scripts/compare.sh <chart>`, two charts at a
time. For the folder of another edition there is no saved reference, so the
snapshot, the pictures and the check of the two tile sizes are passed over.
The time in the table is that of the whole comparison, GDAL's side and the
tests included.

| Chart | Full detail, zoom | Tiles | File | Farthest position, in chart pixels | Pixels at full detail that differ | Memory | Time |
|---|---|---|---|---|---|---|---|
| L-1 | 11 | 1,602 | 18.5 MB | 1.0e-10 | 0 | 168 MB | 115 s |
| L-2 | 11 | 1,236 | 17.0 MB | 1.1e-10 | 0 | 186 MB | 92 s |
| L-3 | 11 | 1,262 | 25.8 MB | 1.3e-10 | 0 | 209 MB | 109 s |
| L-4 | 12 | 3,012 | 35.9 MB | 1.0e-10 | 0 | 204 MB | 204 s |
| L-5 | 11 | 1,382 | 15.5 MB | 8.5e-11 | 0 | 178 MB | 122 s |
| L-6 North | 11 | 1,232 | 15.2 MB | 7.6e-11 | 0 | 170 MB | 65 s |
| L-6 South | 11 | 644 | 3.6 MB | 6.0e-11 | 0 | 164 MB | 54 s |
| L-7 | 11 | 941 | 14.6 MB | 1.1e-10 | 0 | 198 MB | 72 s |
| L-8 | 11 | 1,681 | 17.1 MB | 1.2e-10 | 0 | 183 MB | 99 s |
| L-9 | 10 | 1,028 | 21.3 MB | 7.5e-11 | 0 | 208 MB | 75 s |
| L-10 | 11 | 2,596 | 34.2 MB | 7.2e-11 | 0 | 191 MB | 157 s |
| L-11 | 10 | 1,109 | 20.7 MB | 5.6e-11 | 0 | 186 MB | 72 s |
| L-12 | 10 | 1,059 | 19.2 MB | 6.8e-11 | 0 | 189 MB | 71 s |
| L-13 | 10 | 1,657 | 31.7 MB | 6.8e-11 | 0 | 188 MB | 122 s |
| L-14 | 10 | 1,153 | 21.1 MB | 6.9e-11 | 0 | 193 MB | 56 s |
| L-15 | 11 | 1,887 | 21.8 MB | 9.5e-11 | 0 | 174 MB | 88 s |
| L-16 | 11 | 1,717 | 21.0 MB | 8.6e-11 | 0 | 179 MB | 84 s |
| L-17 | 11 | 1,566 | 20.2 MB | 7.9e-11 | 0 | 177 MB | 84 s |
| L-18 | 11 | 1,748 | 29.5 MB | 8.1e-11 | 0 | 176 MB | 75 s |
| L-19 | 11 | 1,605 | 21.9 MB | 8.7e-11 | 0 | 174 MB | 84 s |
| L-20 | 11 | 1,354 | 13.3 MB | 8.1e-11 | 0 | 181 MB | 68 s |
| L-21 | 10 | 1,605 | 29.7 MB | 6.6e-11 | 0 | 185 MB | 84 s |
| L-22 | 11 | 1,795 | 29.1 MB | 8.1e-11 | 0 | 185 MB | 90 s |
| L-23 | 11 | 1,249 | 23.2 MB | 9.1e-11 | 0 | 190 MB | 71 s |
| L-24 | 11 | 1,504 | 33.1 MB | 9.8e-11 | 0 | 179 MB | 116 s |
| L-25 | 11 | 858 | 12.4 MB | 1.1e-10 | 0 | 200 MB | 54 s |
| L-26 | 11 | 1,010 | 13.4 MB | 1.5e-10 | 0 | 192 MB | 78 s |
| L-27 | 11 | 2,050 | 30.9 MB | 9.1e-11 | 0 | 182 MB | 124 s |
| L-28 | 11 | 2,006 | 27.0 MB | 7.3e-11 | 0 | 171 MB | 150 s |
| L-29 | 11 | 1,053 | 17.9 MB | 1.1e-10 | 0 | 199 MB | 87 s |
| L-30 | 11 | 1,125 | 13.1 MB | 1.1e-10 | 0 | 191 MB | 92 s |
| L-31 | 11 | 3,094 | 29.1 MB | 7.0e-11 | 0 | 177 MB | 271 s |
| L-32 | 10 | 1,219 | 19.7 MB | 8.5e-11 | 0 | 191 MB | 93 s |
| L-33 | 11 | 905 | 22.6 MB | 1.1e-10 | 0 | 196 MB | 78 s |
| L-35 | 11 | 782 | 13.5 MB | 1.4e-10 | 0 | 193 MB | 83 s |
| L-36 | 11 | 1,102 | 23.9 MB | 1.4e-10 | 0 | 207 MB | 109 s |

All 36 passed every check, and the test program reports 54 passed for each:
the places measured on each sheet are as they should be, no chart has a tie,
and no pixel differs at full detail. The most memory held was 209 MB, for L-3,
under the budget of 256 MB. The 36 tile files are about 778 MB together.

L-34's file of edition 7 followed on 2026-12-24, when the owner allowed its
download. Its sheet is the one that the boundary was measured on, by size and
by corners, and the frame's black line lies where it lay on edition 6:
[cropping.md](cropping.md) has that check. It was tiled and compared in the
same way, and passed every check, with 54 passed: full detail at zoom 11,
1,265 tiles, a file of 36.7 MB, the farthest position 1.4e-10 of a chart
pixel from GDAL's, no pixel that differs at full detail, no tie, 189 MB held,
106 s. So all 37 IFR enroute low charts are compared on edition 7.

`scripts/cycle-look.sh` was run on the Mac on 2026-12-24 at 04:14 UTC, from
the branch with 125 charts in the list. It asks the lookup service only, and
fetches no chart. It gave an edition for each of the 125 charts: edition 6 of
10/29/2026 for the 37 IFR enroute low charts and for the 34 terminal area
charts, and edition 100 of 10/29/2026 for the 54 sectionals. The FAA has
given that number with that date since the night of 2026-12-23: see "Between
two editions". For each chart it gave 12/24/2026 as the date of the next
edition. The two charts of L-6 got the address of their one zip file. For ten
terminal area charts the service gave no address, and the script built one,
as it did before.

### A second region

On 2026-12-24, on the Mac, for the second block of M19: the region
`lower-48-enroute-low`, the 37 IFR enroute low charts. Nothing ran on
GitHub, nobody was asked, and no chart was fetched.

**The scripts did not change.** `cycle-look.sh`, `cycle-new.sh`,
`cycle-region.sh`, `cycle-manifest.sh` and `cycle-publish.sh` take any number
of regions, and a region's files are named after it, so two regions do not
meet. In the workflow, the regions' jobs come from `editions.json`, one for
each region, and only a comment changed there. `cycle-new-test.sh` got three
cases with two regions: of two regions one is published and one is not, both
are published with the manifest's regions in another order, and a region is
new while one of its charts is between two editions. It makes 33 checks,
where it made 27. Two broken copies of `cycle-new.sh`, one that reads only
the first region of the lookup and one that reads only the first region of
the manifest, passed the test as it was, and fail it now.
`cycle-look-test.sh` had cases with two regions already, and still makes 41
checks.

**The dry run** was made in a scratch tree: a copy of the work tree's files,
built there, with the 37 chart files of edition 7 as copies and M18's 37
tile files. In front of `curl`, `wget` and `gh` stood programs that fail and
write down that they were called. None was called.

What was real in it: the FAA's saved answer for the edition of 12/24/2026,
with its numbers, date and addresses, the chart files and their checksums,
the tile files, and each chart's tiler line and comparison lines, from the
logs that M18's comparisons left. What was made up: the answer for the
edition after that one, so the `expiryDate` of the entries, 2027-02-18, is
not the FAA's. The FAA's saved answer was its answer for the next edition,
and the dry run read it as the edition in effect. The charts' entries were
written by the last step of `cycle-chart.sh`, taken out and run by itself.
That step writes that the comparison passed, and the saved logs are what
that rests on. `cycle-chart.sh` as a whole did not run.

- `cycle-look.sh --regions` gave the region with its 37 charts in order and
  `overviewMaxZoom` 7. Both charts of L-6 got the address of their one zip
  file.
- `cycle-region.sh lower-48-enroute-low --overview` passed, with every chart
  "already in". The tiler's last line:

  ```
  zooms 2 to 7, 512-pixel tiles: 317 written, 0 empty and skipped, 41.0 MB, 348.6 s on 8 threads, 220.4 MB of memory at most
  ```

  The Mac was very busy, with load averages from 36 to 190. The overview
  file is 41,054,652 bytes. Its 317 tiles are, byte for byte, those of an
  overview that Claude made with the program alone, in 119.1 seconds.
- `cycle-region.sh lower-48-enroute-low --check` passed, three times: twice
  by the helper's hand and once by Claude's, in 49 to 150 seconds. The test
  printed the four lines that [regions.md](regions.md) shows for this
  region.
- `cycle-manifest.sh` wrote the manifest of the 37 charts and the region.
  `--region lower-48-enroute-low` passed, and `--chart` passed for both
  charts of L-6.
- A set with both regions was put together from this tree and from the
  tree of M17's dry run: 74 charts and two entries in `regions`, in the
  order of their names. `--entries` wrote the same bytes. The release's
  notes have a paragraph for each region. That set shows the manifest's
  form with two regions, and no more: its sectionals are of edition 99 and
  its low charts of edition 7, which no real set would hold together.
- `cycle-new.sh` on that manifest said `new=false`. With the low charts'
  region taken out of the manifest it named that region only, and with both
  taken out it named both, with `new=true` each time.

The region's entry in the manifest:

```json
{
  "name": "lower-48-enroute-low",
  "charts": ["enr-l21", "enr-l13", "enr-l09", "…", "enr-l36"],
  "overview": {
    "file": "lower-48-enroute-low-overview.pmtiles",
    "bytes": 41054652,
    "sha256": "93121ac6…",
    "format": "png",
    "tileSize": 512,
    "minZoom": 2,
    "maxZoom": 7,
    "count": 317,
    "bounds": [-124.98481, 23.58451, -62.61852, 49.32771]
  }
}
```

The Mac's own `out/current/` and `testdata/current/`, the folders of edition
7 and M17's files were the same after as before, by a list of every file's
name, size and times.

Not tried: the two region jobs on GitHub, with their time and their disk,
the taking of the charts' tiles from a run's artifacts for this region,
`cycle-publish.sh` with two overview files, the publishing job with 125
charts, whose limit is 45 minutes, and the fetch of a chart by the region's
script. The lookup's test has no case for two charts in one zip file.

A helper built this part and ran each proof. Claude read the whole change,
ran both test scripts and the region's check in the scratch tree again, and
compared the two overview files tile for tile.

## On GitHub

The runs by hand below had the first six charts, and so had the two runs on
the schedule of one a day. The fourteen charts of the first two groups were
pushed on 2026-12-04, as commit 7f37ac2, with the schedule of four runs a
day, and CI passed on it: run 47443003238. The ten charts of the third group
followed on 2026-12-04, up to commit 58dc777, with the tie rule and the new
boundaries of Montreal and Lake Huron, and CI passed on that too: run
47471855503. Both pushes came after those runs. The run of 13:19 UTC on
2026-12-05 was the first made on the thirty charts. The eleven charts of
the fourth group followed on 2026-12-05, at 19:32 UTC, when the owner said
so. That push was eleven commits, 58dc777..cd1d8de: the fourth group's
eleven charts, the ten places cut straight (one on Twin Cities, nine on
seven other sheets), the cut-outs' corners drawn again, the publishing job
that takes one chart at a time, and the docs. CI passed on it: run
47560153686, on commit cd1d8de, in 8 minutes 27 seconds. All eight jobs
passed: fmt, clippy and the tests, and the GDAL comparison of the
Washington, New York, Point Barrow and Hawaiian Islands sectionals, the
terminal area chart, L-34, and the merged pair `washington+new-york`. So
GitHub had forty-one charts then. The run of 22:42 UTC the same day was the
first made on them. The runs of 2026-12-05 are told of after those of
2026-12-02 and 2026-12-04. The thirteen charts of the fifth group followed
on 2026-12-15, and a run started by hand published a fourth set. The two
Western Aleutian Islands charts followed on 2026-12-18, and a run on the
schedule published a fifth set. Both are told of at the end of this
section.

On 2026-12-02 the workflow ran seven times on GitHub, started by hand. The
fifth run published a set. The first two runs were on commit a5fc909, the
next four on a306405, and the seventh on bd52eab.

**The first run** took 4 minutes 36 seconds. The first job named the same
six editions, found no set published, and called all six new. Each chart's
job fetched its chart from the FAA, at the address the lookup service had
given, and each chart file had the checksum that the sample set pins. All
six charts passed every check.

| Chart | The job took | of which viGeo's tiling | Memory |
|---|---|---|---|
| Washington sectional | 3 min 19 s | 32 s | 203 MB |
| New York sectional | 3 min 54 s | 47 s | 183 MB |
| Point Barrow sectional | 3 min 09 s | 34 s | 172 MB |
| Hawaiian Islands sectional | 2 min 18 s | 17 s | 170 MB |
| Terminal area chart | 1 min 57 s | 18 s | 168 MB |
| IFR low L-34 | 2 min 43 s | 36 s | 158 MB |

Five jobs handed on their tile files. The sixth, the terminal area
chart's, failed after its checks had passed, on a mistake in
`cycle-chart.sh`. The script copies five of the checks' lines into the
manifest, and it looked for each at the start of a line. The checks run
side by side, and the test program had written the start of a line of its
own in front of one of them. The script now finds a line wherever it
stands, which was tried on that job's own output. With one job failed, the
publishing job did not start.

**The second run** was made to fail on purpose and took 5 minutes 16
seconds. All six chart jobs failed at the pixel check, with their other 17
checks passing. None handed on a tile file, and the publishing job did not
start.

**The third run** was on commit a306405, with the corrected script, and
took 5 minutes 3 seconds. All six chart jobs passed and handed on their
tile files, 1.23 GB together. The slowest, Point Barrow's, took 4 minutes
35 seconds. The most memory was Washington's again, 204 MB.

Publishing was off in these three runs, so the publishing job would not
have started in any case. What they show is that a chart's job fails when
its comparison fails or its tile file cannot be made.

**The fourth run**, on commit a306405 too, was asked to publish and made to
fail on purpose, both at once. It took 4 minutes 35 seconds. All six chart
jobs failed at the pixel check, with their other 17 checks passing, and
none handed on a tile file. The publishing job was skipped. After the run
the repo had the same six releases and the same six tags as before it, and
no draft of a release. The one file the run kept was the FAA's answers.

Two things about that run:

- GitHub's record of a run does not say what was ticked when it was
  started. That this run was asked to publish is known from the command
  that started it, `gh workflow run cycle.yml -f publish=true -f
  fail-on-purpose=true`. That it was made to fail is in each chart job's
  own output.
- The switch fails every chart. A run that is asked to publish with one
  chart failing and the others passing is not tried on GitHub. The
  workflow's condition asks for every chart's job to have passed, and
  behind it the manifest script refuses a set with a chart missing, which
  was tried on the Mac.

**The fifth run published.** It was started with "publish" ticked, when
the owner said so, and took 5 minutes 23 seconds. All six chart jobs
passed. Then the publishing job ran for the first time, for 28 seconds. It
collected the six tile files, the manifest script found the set complete,
and the release was made as a draft, filled, and published as
[`charts-2026-10-29`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29).

Checked afterwards, from what GitHub says about each file of a release,
which is its length and its SHA-256. The tile files were not fetched for
it.

- The release holds seven files: six tile files and `manifest.json`. Each
  tile file has the length and the SHA-256 the manifest gives for it. The
  six are 1,227,130,404 bytes together.
- The manifest names viGeo's commit a306405, and gives every chart's
  comparison as passed. The release's tag stands on that commit.
- The release is not the one GitHub calls the latest.
- The six tile files are the same bytes as the six made on the Mac
  earlier that day, by their SHA-256. The Mac is an Arm machine with
  macOS, and GitHub's machines are x86-64 with Linux.

**The sixth run** had nothing ticked and took 3 minutes 48 seconds. Its
first job found the published set, read its manifest, and said that
nothing is new: every chart is published in its edition in effect. That is
the answer at which a run on the schedule would stop. A run by hand tiles
and compares in any case, and all six charts passed again. Nothing more
was published.

**The seventh run** was the first with the sheet check, and had nothing
ticked. It took 4 minutes 9 seconds. All six charts passed, each with 20
checks now. The sheet check gave the numbers it gives on the Mac: each
file has its listed size, and no corner lies farther than 4.6e-7 of a
degree from its listed place. Nothing was published.

**The first runs on the schedule.** The schedule, then one run a day,
reached GitHub on 2026-12-02, set to 10:17 UTC. No run started on
2026-12-03. Two runs started on 2026-12-04, at 07:10 UTC (run 47287056717)
and at 19:11 UTC (run 47405748871), both on commit bd52eab. Each took
about half a minute: 30 and 26 seconds. In each, the first job found the
published set ("The set published last is charts-2026-10-29.") and said
that nothing is new (`new=false`). The tiling jobs and the publishing job
were skipped, and nothing was published. Neither run started at the set
hour. GitHub's record does not say which due time each run belongs to, so
how late each was is not known. This was read with `gh` on 2026-12-04.

**The schedule of four a day** reached GitHub on 2026-12-04, with commit
7f37ac2. Its first two hours after that were 04:17 UTC and 10:17 UTC on
2026-12-05. No run had started by 10:41 UTC that day, when the list of runs
was read with `gh run list --workflow cycle.yml --event schedule --limit 3`:
it held two runs, and the latest is the one at 19:11 UTC on 2026-12-04, of
the schedule of one a day.

**The first run on the schedule that published.** It was run 47524386872,
started by the schedule on commit 58dc777 at 13:19 UTC on 2026-12-05, and
it took 11 minutes 15 seconds. All 32 jobs passed: the first job, thirty
chart jobs and the publishing job. It is the first run on the schedule of
four a day, and the first run on any schedule that found something new. It
started 3 hours 2 minutes after the 10:17 UTC hour, and no run started near
the 04:17 UTC hour of that day. GitHub's record does not say which due time
a run belongs to. The list of runs on the schedule holds three now: this
one and the two of 2026-12-04 (47287056717 at 07:10 UTC and 47405748871 at
19:11 UTC). This was read with `gh` on 2026-12-05, at about 13:34 UTC.

The first job took 25 seconds. It said "cycle 2026-10-29, 30 charts" and
"The set published last is charts-2026-10-29.", named twenty-four charts as
not published, in lines like "charlotte: edition 99 of 10/29/2026 is not
published", and ended with `new=true`.

GitHub ran twenty of the thirty chart jobs at once. Twenty started at
13:20 UTC, six at 13:22 and four at 13:23, as earlier ones ended. The
shortest job was the terminal area chart's, 2 minutes 8 seconds, and the
longest was Twin Cities', 4 minutes 29 seconds. The last one ended at 13:27
UTC. All thirty charts passed every check. Memory, by the program's own
count, was between 150.5 MB (Twin Cities) and 206.9 MB (Atlanta), under the
budget of 256 MB.

One chart has a tie: Kansas City. It is the same pixel as on the Mac: tile
12/1026/1552, column 99 and row 48. Seven pixels averaged from it were
passed over at the lower zooms. The other twenty-nine charts have no tie. So
the tie rule has run on GitHub too.

The publishing job took 3 minutes 16 seconds. It took the thirty tile files
in 32 seconds, all at once. The manifest script took 6 seconds and said
"The set of cycle 2026-10-29 is complete: 30 charts." The release was named
`charts-2026-10-29-2`, because `charts-2026-10-29` exists. This is the first
second set within one cycle, and the number after the date worked. Making
the draft, filling it and publishing it took 2 minutes 32 seconds. The step
that removes a draft that was not finished was skipped, as nothing failed,
so that step has still never run. No step of the job prints how much disk
the runner had, so how much room was left is not known. What is known is
that 8.13 GB taken at once fitted. The job was changed later that day to
take the files one at a time: see "The workflow", and the run of 22:42 UTC
below.

The release is
[`charts-2026-10-29-2`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-2),
published at 13:30 UTC. Checked afterwards, from what GitHub says about each
file of a release, which is its length and its SHA-256. The tile files were
not fetched for it. The manifest was.

- The release holds 31 files: thirty tile files and `manifest.json`. Each
  tile file has the length and the SHA-256 the manifest gives for it. The
  thirty are 8,133,615,762 bytes together, which is 8.13 GB. The largest is
  New York's, 392,952,646 bytes, and the smallest is Hawaiian Islands',
  58,540,032 bytes. The thirty hold 217,982 tiles together.
- The manifest names viGeo's commit 58dc777, and gives every chart's
  comparison as passed. The release's tag stands on that commit.
- The release is not a draft, and is not the one GitHub calls the latest.
- The six charts of the first set have the same bytes in both releases, by
  SHA-256. The first set was made on commit a306405.
- Twenty-nine of the thirty tile files are the same bytes as the files made
  on the Mac from the same boundaries, by SHA-256. The Mac is an Arm machine
  with macOS, and GitHub's machines are x86-64 with Linux. The thirtieth,
  Twin Cities', could not be held against a file from the Mac: the Mac's
  record of it was made after one place of its boundary was cut straight
  (commit d596596, which was not pushed then).
- The first release, `charts-2026-10-29`, with six charts, is still there
  beside the new one.

**The first run with one chart at a time.** It was run 47578352917, started
by the schedule on commit cd1d8de at 22:42 UTC on 2026-12-05, and it took 23
minutes 49 seconds. All 43 jobs passed: the first job, forty-one chart jobs
and the publishing job. It is the second run on the schedule of four a day.
It started 25 minutes after the 22:17 UTC hour, and no run started for the
16:17 UTC hour of that day. GitHub's record does not say which hour a run
belongs to. The list of runs on the schedule holds four now: 47287056717
and 47405748871 of 2026-12-04, 47524386872 at 13:19 UTC, and this one. This
was read with `gh` on 2026-12-05, at about 23:10 UTC.

The first job took 27 seconds. It said "The set published last is
charts-2026-10-29-2.", named eleven charts as not published, and ended with
`new=true`.

At most twenty of the forty-one chart jobs ran at one moment. Twenty started
at 22:42 UTC and the others between 22:44 and 22:47, as earlier ones ended.
The shortest job was Houston's, 2 minutes 5 seconds, and the longest was
Great Falls', 6 minutes 1 second. The last one ended at 22:52 UTC. All
forty-one charts passed every check. Memory, by the program's own count, was
between 152.1 MB (Billings) and 213.2 MB (Phoenix), under the budget of 256
MB. One chart has a tie, Kansas City's, and it is the same pixel again: tile
12/1026/1552, column 99, row 48, with seven pixels passed over at the lower
zooms. The other forty charts have none.

The publishing job took 13 minutes 47 seconds, the first time in its new
form. It named the release `charts-2026-10-29-3` and made the draft. Filling
the draft one chart at a time took 13 minutes 37 seconds for the forty-one
charts, which is about 20 seconds a chart. For each it took the artifact
from the run, checked it, uploaded the tile file and deleted it. So taking a
run's own artifacts with `gh run download` from inside the run works, with
`actions: read`. The manifest script then said "The set of cycle 2026-10-29
is complete: 41 charts.", and the manifest went in last. Publishing took a
second, and the release has the real notes, and not the draft's first note.
The step that removes a draft was skipped, as nothing failed, so that step
has still never run.

The old way took thirty files, 8.13 GB, in 32 seconds on the same day, and
uploaded them in 2 minutes 32 seconds. The new way is slower, and stays far
inside the job's limit of 45 minutes. No step prints the runner's disk, so
how much room there was is still not known, and `gh`'s own disk use while it
unpacks was not measured. It was enough.

The release is
[`charts-2026-10-29-3`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-3),
published at 23:05 UTC. Checked afterwards, from what GitHub says about each
file of a release, which is its length and its SHA-256. The tile files were
not fetched for it. The manifest was.

- The release holds 42 files: forty-one tile files and `manifest.json`. Each
  tile file has the length and the SHA-256 the manifest gives for it. The
  forty-one are 12,254,374,815 bytes together, which is 12.25 GB, and the
  number the Mac's set has. The forty-one hold 303,708 tiles together. The
  largest is Great Falls', 506,262,009 bytes, and the smallest is Hawaiian
  Islands', 58,540,032 bytes.
- The manifest names viGeo's commit cd1d8de, and gives every chart's
  comparison as passed. The release's tag stands on that commit. The release
  is not a draft, and is not the one GitHub calls the latest.
- All forty-one tile files are the same bytes as the files made on the Mac,
  by SHA-256. The Mac's manifest names commit c416422, which has the same
  chart list. That includes Twin Cities', which could not be held against a
  file from the Mac in the morning. The Mac is an Arm machine with macOS,
  and GitHub's machines are x86-64 with Linux.
- Fourteen of the second set's thirty charts have the same bytes in the
  third. The other sixteen differ, and they are the sixteen whose boundaries
  changed: Billings, Charlotte, Cheyenne, Chicago, Dallas-Ft Worth, Detroit,
  Halifax, Houston, Kansas City, Lake Huron, Memphis, Montreal, Omaha, San
  Antonio, Twin Cities and Wichita. Halifax has 9,147 tiles, as on the Mac.
- The three sets of the cycle are all there: `charts-2026-10-29` with six
  charts, `charts-2026-10-29-2` with thirty and `charts-2026-10-29-3` with
  forty-one.

**The comparison's numbers on the two machines.** viGeo's tile files are
the same bytes on GitHub and on the Mac. But the comparison's own numbers
in the manifest are not the same. For the Washington sample's `pixels` line
this has been known since M7: see [comparison.md](comparison.md). Here it
showed for 39 of the 41 charts, and for the `positions` line too.

- The `pixels` line, which counts the pixels below full detail that differ
  from GDAL's, differs for 39 of the 41 charts. The difference is from 2
  pixels (Atlanta: 1,757,819 on GitHub, 1,757,821 on the Mac) to 7,006
  (Seattle), out of hundreds of millions. Together it is 48,119,510 on
  GitHub and 48,123,003 on the Mac. The number of tiles that hold such
  pixels is the same on both for every chart.
- The `positions` line, which gives the farthest distance from GDAL's,
  differs for 39 of the 41 too. The largest is 7.256e-10 of a chart pixel on
  GitHub and 7.318e-10 on the Mac, both far inside the threshold of a
  millionth of a chart pixel.
- The `structure` and `boundary` lines are the same for all forty-one.
- On GitHub itself the numbers repeat: the fourteen charts that did not
  change have the same `pixels` and `positions` lines in the second set and
  in the third.

The tile files are the same bytes on both machines, so the difference lies
on GDAL's side or in the comparing. It was looked into on the Mac on the
same day: see "The comparison with GDAL's other build" under "Tried here".
Every chart passes on both.

**The runs on the schedule since 2026-12-06.** Fourteen runs started on the
schedule from 2026-12-06 to 2026-12-15, all on commit cc87717, and all of
them passed. The list was read with `gh run list --workflow cycle.yml
--event schedule` on 2026-12-15, at about 21:30 UTC. They started at these
hours, in UTC: 13:29 and 22:46 on 2026-12-06, 15:19 on 2026-12-07, 05:01 and
21:56 on 2026-12-08, 06:45 on 2026-12-09, 00:54 and 19:41 on 2026-12-10,
11:34 on 2026-12-11, 08:13 on 2026-12-12, 02:00 and 19:04 on 2026-12-13,
09:59 on 2026-12-14, and 07:40 on 2026-12-15. The thirteen to 2026-12-14 are
about one and a half a day, where the schedule asks for four, and no day
has more than two. GitHub's record does not say which hour a run belongs
to.

The jobs of all fourteen were looked at on 2026-12-15, at about 21:30 UTC:
the first job, which asks the FAA for the editions, passed and ended with
`new=false`, after "The set published last is charts-2026-10-29-3.", and
the tiling jobs and the publishing job were skipped, as they are when
nothing is new. So fourteen runs on the schedule have found nothing new,
with the forty-one charts of the third set published. None made a release.
The newest release stayed `charts-2026-10-29-3`, published at 23:05 UTC on
2026-12-05 by run 47578352917, which started at 22:42 UTC, until the run
told of below.

**The fifth group's push.** The Alaska sectionals of the fifth group went to
GitHub on 2026-12-15, at 16:45 UTC, when the owner said so: six commits,
cc87717..6067c8a, with the thirteen boundaries, the new east sides of
Phoenix and El Paso, and the docs. CI passed on it: run 49593488938, on
commit 6067c8a, which started at 16:45:55 UTC. All eight jobs passed, from
16:45:57 to 16:54:24 UTC, which is 8 minutes 27 seconds: fmt, clippy and the
tests, and the GDAL comparison of the Washington, New York, Point Barrow and
Hawaiian Islands sectionals, the terminal area chart, L-34, and the merged
pair `washington+new-york`. So GitHub had fifty-four charts.

**No run on the schedule came after it.** The last run on the schedule
before the push, run 49490014106 at 07:40 UTC, had found nothing new. After
it none started up to 20:50 UTC, when a run by hand was started, and none up
to 21:30 UTC, when the list was read again. At 20:38 UTC GitHub's status
page showed all systems operational, and the workflow was active, with the
schedule as it stands on the main branch.

From 16:17 UTC on 2026-12-05, the first planned hour after the run of 13:19
UTC, to 20:50 UTC on 2026-12-15, 41 runs were planned and 15 started. From
that run of 13:19 UTC on, the waits from one run to the next were 8.8 to
21.7 hours, 15.6 on average. So four planned runs a day are one or two in
fact, and a new edition can wait about a day before a run finds it. Why
GitHub starts fewer runs than the schedule asks for is not known.

**The run of fifty-four charts** was run 49644210199. It was started by hand
on commit 6067c8a at 20:50:14 UTC on 2026-12-15, when the owner said so, 13
hours after the last run on the schedule. GitHub's record does not say that
"publish" was ticked, and that the run published shows it. The run took 32
minutes 57 seconds, to 21:23:11 UTC. All 56 jobs passed: the first job,
fifty-four chart jobs and the publishing job.

The first job took 34 seconds. It said "cycle 2026-10-29, 54 charts" and
"The set published last is charts-2026-10-29-3.", named the thirteen charts
of the fifth group as not published, and ended with `new=true`.

At most twenty of the fifty-four chart jobs ran at one moment. Twenty
started at 20:50 UTC, and the others between 20:52 and 20:58, as earlier
ones ended. The shortest job was Seward's, 1 minute 31 seconds. The longest
was Juneau's, 9 minutes 36 seconds, then Great Falls', 6 minutes 16 seconds,
and Billings', 5 minutes 8 seconds. Juneau's was the last to end, at
21:05:05 UTC. A chart job may take 45 minutes. All fifty-four charts passed
every check, with 43 tests each. Memory, by the program's own count, was
between 125.3 MB (Dutch Harbor) and 218.6 MB (McGrath), under the budget of
256 MB. One chart has a tie, Kansas City's, and it is the same pixel again:
tile 12/1026/1552, column 99, row 48, with seven pixels passed over at the
lower zooms. The other fifty-three have none.

Juneau's job took twice as long as Kodiak's, 576 seconds against 284, though
Kodiak writes more tiles. Juneau's was the longest of the fifty-four in
every part of the work, in viGeo's tiling as in GDAL's. A part of the
difference is that GDAL makes one crop pass for each polygon of a boundary:
Juneau has five, the most of all, and Kodiak three. Why each part took
longer as well is not known: the log does not say.

The publishing job took 18 minutes 3 seconds, and may take 45. It named the
release `charts-2026-10-29-4` and made the draft. Filling the draft one
chart at a time took 17 minutes 47 seconds for the fifty-four charts, about
20 seconds a chart, as for the forty-one. The manifest script then said "The
set of cycle 2026-10-29 is complete: 54 charts.", and the manifest went in
last. Publishing took 2 seconds. The step that removes a draft was skipped,
as nothing failed, and has still never run. The set is more than the 14 GB
of disk that a runner guarantees, and the job got through: the run's 55
artifacts, the fifty-four of tile files and the FAA's answers, are
15,306,325,580 bytes together, and the job took them one at a time. No step
prints the runner's disk, so how much room there was is still not known.

The release is
[`charts-2026-10-29-4`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-4),
published at 21:23 UTC. Checked afterwards, from what GitHub says about each
file of a release, which is its length and its SHA-256. The tile files were
not fetched for it. The manifest was.

- The release holds 55 files: fifty-four tile files and `manifest.json`.
  Each tile file has the length and the SHA-256 the manifest gives for it.
  The fifty-four are 15,306,233,702 bytes together, which is 15.31 GB, and
  hold 408,045 tiles. The largest is Great Falls', 506,262,009 bytes, and
  the smallest is Hawaiian Islands', 58,540,032 bytes.
- The manifest names viGeo's commit 6067c8a, and gives every chart's
  comparison as passed. The release's tag stands on that commit. The release
  is not a draft, and is not the one GitHub calls the latest.
- All fifty-four tile files are the same bytes as the files made on the Mac,
  by SHA-256. The files on the Mac's disk were hashed again for this. The
  Mac's manifest names commit cc87717, with the changes of the group not
  committed. The Mac is an Arm machine with macOS, and GitHub's machines are
  x86-64 with Linux.
- Thirty-nine of the third set's forty-one charts have the same bytes in the
  fourth. The other two are Phoenix and El Paso, whose east sides were
  measured again. Phoenix has 6,799 tiles, where it had 6,802, and El Paso
  has 5,792 as before. The thirteen new files are 3,052,067,084 bytes
  together.
- The four sets of the cycle are all there: `charts-2026-10-29` with six
  charts, `charts-2026-10-29-2` with thirty, `charts-2026-10-29-3` with
  forty-one and `charts-2026-10-29-4` with fifty-four.

**The comparison's numbers on the two machines, for the fifty-four.** The
tile files are the same bytes on both, and the comparison's own numbers in
the manifest differ as they did for the forty-one. The Mac's entries of 14
charts have no ending about ties, so for the `pixels` line the counts are
held against each other.

- The count of pixels below full detail that differ from GDAL's differs for
  52 of the 54 charts. The same on both are Hawaiian Islands and L-34. The
  difference is from 1 pixel (Dutch Harbor: 358,002 on GitHub, 358,003 on
  the Mac) to 7,006 (Seattle), out of hundreds of millions. Together it is
  59,959,566 on GitHub and 59,961,881 on the Mac. The number of tiles that
  hold such pixels is the same on both for every chart. For the thirteen new
  charts the difference is 1 to 2,073 pixels (Cold Bay: 329,556 on GitHub,
  327,483 on the Mac).
- The `positions` line differs for 47 of the 54. The same on both are
  Montreal, New York, Anchorage, Bethel, Fairbanks, Juneau and McGrath. The
  largest is San Francisco's, 7.256e-10 of a chart pixel on GitHub and
  7.318e-10 on the Mac, as for the forty-one. Of the thirteen new charts the
  largest is Seward's, 5.048e-10 on GitHub and 5.075e-10 on the Mac. All lie
  far inside the threshold of a millionth of a chart pixel.
- The `structure` and `boundary` lines are the same for all fifty-four.
- On GitHub itself the numbers repeat: the 39 charts whose files did not
  change have the same `pixels`, `positions`, `structure` and `boundary`
  lines in the third set and in the fourth. Their `memory` line differs for
  all 39, by up to 17.6 MB (Houston: 191.6 MB in the third set, 174.0 MB in
  the fourth).

**Runs on the schedule with fifty-four charts published.** Three runs
started on the schedule after the fourth set was published, all on commit
9665c1b. All passed, and all found nothing new, which publishes nothing.
They were read with `gh run view` and `gh run list --workflow cycle.yml` on
2026-12-16 and 2026-12-17.

Run 49720700996 started at 04:44:48 UTC on 2026-12-16, 7.4 hours after the
set of fifty-four was published. Its first job, which asks the FAA for the
editions, ran from 04:44:52 to 04:45:27 UTC. It printed "The set published
last is charts-2026-10-29-4." and `new=false`. The tiling jobs and the
publishing job were skipped. The run took 39 seconds.

Run 49890352964 started at 19:55:13 UTC on 2026-12-16. Its first job ran
from 19:55:16 to 19:55:52 UTC and printed the same two lines. The other jobs
were skipped.

Run 49959013625 started at 02:24:30 UTC on 2026-12-17. Its first job ran
from 02:24:33 to 02:25:10 UTC and printed the same two lines, and the other
jobs were skipped. The run took 41 seconds. It lies between the planned
hours of 22:17 and 04:17 UTC, and GitHub's record does not say which of the
two it belongs to.

None made a release. The newest release stayed `charts-2026-10-29-4`, as
`gh release list` showed on 2026-12-17. The run before them on the schedule
was run 49490014106, at 07:40 UTC on 2026-12-15. The run by hand that
published the fourth set, run 49644210199, came between that one and these
three. The waits from one run on the schedule to the next were 21.1 hours
(07:40 UTC on 2026-12-15 to 04:44 UTC on 2026-12-16), 15.2 hours (04:44 to
19:55 UTC on 2026-12-16) and 6.5 hours (19:55 UTC on 2026-12-16 to 02:24 UTC
on 2026-12-17). The last is a shorter wait than any recorded before it: the
shortest was 8.8 hours.

**Three more runs on the schedule found nothing new.** Three more runs
started on the schedule, all on commit 2b1f2d5, which came before the code
for the two Western Aleutian Islands charts. All passed, and all found
nothing new, which publishes nothing. They were read with `gh run view` and
`gh run list --workflow cycle.yml` on 2026-12-18.

Run 50036768420 started at 10:57:22 UTC on 2026-12-17. Its first job, which
asks the FAA for the editions, ran from 10:57:25 to 10:58:00 UTC. It
printed "The set published last is charts-2026-10-29-4." and `new=false`.
The tiling jobs and the publishing job were skipped. The run took 39
seconds.

Run 50151374263 started at 20:33:49 UTC on 2026-12-17. Its first job ran
from 20:33:55 to 20:34:21 UTC and printed the same two lines. The other jobs
were skipped. The run took 33 seconds.

Run 50201504317 started at 01:29:13 UTC on 2026-12-18. Its first job ran
from 01:29:15 to 01:29:54 UTC and printed the same two lines, and the other
jobs were skipped. The run took 42 seconds. It lies between the planned
hours of 22:17 and 04:17 UTC, and GitHub's record does not say which of the
two it belongs to.

None made a release. The waits from one run on the schedule to the next
were 8.5 hours (02:24 to 10:57 UTC on 2026-12-17), 9.6 hours (10:57 to
20:33 UTC) and 4.9 hours (20:33 UTC on 2026-12-17 to 01:29 UTC on
2026-12-18). The last is a shorter wait than any recorded before it: the
shortest was 6.5 hours. 2026-12-17 had three runs, at 02:24, 10:57 and
20:33 UTC, the first day with more than two.

**The push of the two Western Aleutian Islands charts.** The code that lets
the program tile a chart across the 180° meridian had gone to GitHub
earlier on 2026-12-18, and CI had passed on it: run 50218458042. The rest
followed at 03:49 UTC, when the owner said so: eleven commits,
b65ef28..dab6715, with the two charts and their boundaries, East's place in
the sample set, and the docs. The FAA's zip file had been uploaded just
before, at 03:48 UTC, as the release file
`sample-chart-western-aleutian-islands-99`. CI passed on the push: run
50220074884, on commit dab6715, which started at 03:49:44 UTC. All nine
jobs passed, from 03:49:44 to 03:59:51 UTC, which is 10 minutes 7 seconds:
fmt, clippy and the tests, and the GDAL comparison of the seven charts of
the sample set and of the merged pair `washington+new-york`, with their
snapshots unchanged. East's job was the first run of East on GitHub, and it
fetched the chart from the FAA. Positions were within 1.655e-10 of a chart
pixel, 0 chart pixels lay outside the boundary, the header gave -180 to 180
with its center at 177.175221 west, and the program held 134.9 MB. So
GitHub had fifty-six charts.

**The run of fifty-six charts** was run 50276909534. It was started by the
schedule on commit dab6715 at 10:32:29 UTC on 2026-12-18, 15 minutes after
the 10:17 UTC hour, and took 29 minutes 28 seconds, to 11:01:57 UTC.
GitHub's record does not say which hour a run belongs to. All 58 jobs
passed: the first job, fifty-six chart jobs and the publishing job. It is
the third run on the schedule that published a set, after the two of
2026-12-05.

The first job took 29 seconds. It said "cycle 2026-10-29, 56 charts" and
"The set published last is charts-2026-10-29-4.", named the two Western
Aleutian Islands charts as not published ("western-aleutian-islands-west:
edition 99 of 10/29/2026 is not published", and the same for East), and
ended with `new=true`.

At most twenty of the fifty-six chart jobs ran at one moment. They ran from
10:33:07 to 10:48:16 UTC. The shortest job was Hawaiian Islands', 1 minute
58 seconds, then West's, 2 minutes 1 second, and Seward's, 2 minutes 8
seconds. East's took 2 minutes 17 seconds. The longest was Juneau's, 7
minutes 45 seconds, then Kodiak's, 6 minutes 19 seconds, Dutch Harbor's, 6
minutes 4 seconds, and Great Falls', 6 minutes. A chart job may take 45
minutes. All fifty-six charts passed every check. Memory, by the program's
own count, was between 120.5 MB (West) and 219.9 MB (McGrath), under the
budget of 256 MB, on 16 threads. One chart has a tie, Kansas City's, one
pixel at the highest zoom. The other fifty-five have none.

The publishing job took 13 minutes 34 seconds, from 10:48:22 to 11:01:56
UTC, and may take 45. It named the release `charts-2026-10-29-5` and made
the draft. Filling the draft one chart at a time took 13 minutes 24
seconds for the fifty-six charts, about 14 seconds a chart, where the
fifty-four took about 20. Why it went quicker is not known. The manifest
script then said "The set of cycle 2026-10-29 is complete: 56 charts.", and
the manifest went in last. Publishing took 2 seconds. The step that removes
a draft was skipped, as nothing failed, and has still never run. The set
is more than the 14 GB of disk that a runner guarantees, and the job got
through, taking the tile files one at a time. No step prints the runner's
disk, so how much room there was is still not known.

The release is
[`charts-2026-10-29-5`](https://github.com/AlexJVig/viGeo/releases/tag/charts-2026-10-29-5),
published at 11:01 UTC. Checked afterwards on the Mac, from what GitHub
says about each file of a release, which is its length and its SHA-256, and
from the manifests. The tile files were not fetched for it.

- The release holds 57 files: fifty-six tile files and `manifest.json`,
  which is 87,694 bytes. Each tile file has the length and the SHA-256 the
  manifest gives for it. The fifty-six are 15,385,933,311 bytes together,
  which is 15.39 GB, and hold 420,148 tiles. The largest is Great Falls',
  506,262,009 bytes, and the smallest is West's, 37,206,435 bytes.
- The manifest names viGeo's commit dab6715, and gives every chart's
  comparison as passed. The release's tag stands on that commit. The release
  is not a draft, and is not the one GitHub calls the latest, as the
  workflow has it.
- All fifty-six tile files are the same bytes as the files that the Mac made
  on 2026-12-16 in its run of the cycle's scripts, by length and SHA-256.
  The Mac's manifest names commit 0c664c0, with changes not committed. The
  Mac is an Arm machine with macOS, and GitHub's machines are x86-64 with
  Linux.
- The fifty-four charts of the fourth set have the same tile files in the
  fifth, byte for byte. In their manifest entries the only line that
  differs from the fourth set's is `memory`, for all 54. The `positions`,
  `structure`, `pixels` and `boundary` lines are the same, so the
  comparison with GDAL gave the same numbers with the scripts of commit
  dab6715 as with those of commit 6067c8a.
- The five sets of the cycle are all there: `charts-2026-10-29` with six
  charts, `charts-2026-10-29-2` with thirty, `charts-2026-10-29-3` with
  forty-one, `charts-2026-10-29-4` with fifty-four and `charts-2026-10-29-5`
  with fifty-six.

**The comparison's numbers for the two new charts, on the two machines.**
The two charts' lines in the manifest differ from those of the Mac's run of
2026-12-16 as the other charts' do. GitHub's comparison uses GDAL's x86-64
build, so the two charts are now compared with that build too. The Mac used
the Arm build.

- The `positions` line: West 1.684e-10 of a chart pixel on both machines.
  East 1.655e-10 on GitHub and 1.664e-10 on the Mac.
- The `pixels` line, the pixels below full detail that differ from GDAL's:
  West 252,726 on GitHub and 252,729 on the Mac. East 187,247 on GitHub and
  187,263 on the Mac. No pixel at zoom 12 differs on either machine, for
  either chart.
- The `structure` and `boundary` lines are the same on both machines for
  both charts.
- Memory on GitHub: West 120.5 MB, East 133.7 MB.

[comparison.md](comparison.md) tells of the difference between the two
machines, under "GDAL's two builds, and viGeo on two platforms".

## Not checked yet

- **The schedule of four runs a day.** It reached GitHub on 2026-12-04.
  Twenty-three runs have started on it: two on 2026-12-05, thirteen from
  2026-12-06 to 2026-12-14, one on 2026-12-15, two on 2026-12-16, three on
  2026-12-17 and two on 2026-12-18. From 16:17 UTC on 2026-12-05 to 20:50
  UTC on 2026-12-15, 41 runs were planned and 15 started, and the waits
  from one run to the next were 8.8 to 21.7 hours. The waits after that,
  with the run by hand left out, were 21.1, 15.2, 6.5, 8.5, 9.6, 4.9 and 9.1
  hours. The 4.9 hours, from 20:33 UTC on 2026-12-17 to 01:29 UTC on
  2026-12-18, are shorter than any wait before it: the shortest was 6.5.
  2026-12-17 had three runs, the first day with more than two. GitHub's
  record does not say which hour a run belongs to. Why fewer runs start than
  the schedule asks for is not known.
- **How a map viewer shows a tile file whose box is -180 to 180**, as East's
  is. This was not tried.
- **A run on the schedule that finds a new edition.** So far only new charts
  have made a run publish. Four runs that found something new have
  happened: three on the schedule, with twenty-four, eleven and two new
  charts, and one by hand, with thirteen. A new edition of a chart has not
  made a run publish. On 2026-12-24 a fifth run published, on the schedule,
  because the FAA's numbers went up while its dates stayed: see "Between
  two editions". An edition with a new date has still not made a run
  publish.
- **The rule for a chart between two editions, on GitHub.** It ran on the
  Mac only. The warning on a run's page, the step that now fails with the
  script, and the test's step in CI have not run on GitHub.
- **Publishing with one chart failing** and the others passing. See the
  fourth run above.
- **The step that removes a draft** that could not be finished. Four sets
  within one cycle have been made, and got their numbers after the date.
  Nothing failed in any of the runs, so the step was skipped each time, and
  it has never run. The draft is made first now, so a step that fails leaves
  a draft with some files in it, and this step is to remove it.
- **A failing step of the publishing job that takes one chart at a time.**
  Only the good path has run on GitHub, for forty-one, fifty-four and
  fifty-six charts. The failing paths ran on the Mac with the stand-in for
  `gh`: see "Tried here". How much disk the runner had is not known,
  because no step prints it, and `gh`'s disk use while it unpacks an
  artifact was not measured. The disk was enough for fifty-six charts, 15.39
  GB, taken one at a time, where a runner guarantees 14 GB.
- **Ties.** The rule has run on the Mac and on GitHub for fifty-six charts.
  Both found one tie, Kansas City's, the same pixel, and no other. How often
  a chart has one is not known. Not looked at: the arithmetic inside GDAL.
  Not tried: whether GDAL's reference can be given the projection's
  parameters to all their digits.
- **The comparison's numbers on the two machines.** Washington's
  `positions` line on GitHub is not accounted for: GDAL's x86-64 build on a
  real x86-64 processor may print another last digit than it does emulated,
  or viGeo's positions may have other bits on x86-64 Linux. A run on
  GitHub's own machines would tell the two apart. (Since 2026-12-18, M13:
  the test `same_bits.rs` ran on GitHub's x86-64 machine, in the `check` job
  of CI run 50408602332, and passes. In CI, where the reference positions
  are the repo's saved files, Washington's `positions` line was not the same
  on GitHub and on the Mac before M13, and since M13 it is, for seven
  charts. So before M13 viGeo's positions had other bits on x86-64 Linux
  than on the Mac. That line of the cycle's manifest, 2.074e-10 at -8640000
  4260000, was made against a reference that GDAL made fresh. It was not
  made again since M13, because no run of the cycle has made a manifest, so
  whether GDAL's x86-64 build on a real processor also prints other last
  digits is not known.
  [comparison.md](comparison.md) has the lines.) Not looked at: the other 52
  charts with GDAL's x86-64 build, and a real x86-64 machine other than
  GitHub's.
- **When "the edition in effect" changes.** Edition 100 is dated
  12/24/2026. On 2026-12-02 the lookup service named it as the next one and
  its files were not on the server yet. Whether the service changes over on
  that date, and at what hour, is to be seen then.
- **`edition=next` right after an edition has changed.** What the service
  answers then is not known, nor whether it gives a date for every chart. If
  it gives none for a chart, the run fails, and nothing is published. It was
  asked on 2026-12-23 only, the day before the edition of 12/24/2026 took
  effect. It is to be asked again once that edition is in effect.
- **The kind and the two dates in the manifest.** Not checked:
  `cycle-chart.sh` as a whole with them, any run of the cycle on GitHub
  with them, the scripts on Linux and with a newer bash, and a published set
  with them. The look job asks 178 questions where it asked 89. It took 52
  seconds on the Mac, and its limit on GitHub is 15 minutes. How long it
  takes there is not known.
- **The region.** Nothing of it has run on GitHub: the job of the workflow,
  `gh` itself with a region's artifact, and the scripts on Linux and with a
  newer bash. Not known: how long the region's job takes on a runner, where
  it fetches 37 charts, merges them and then takes 37 tile files, and
  whether the runner's disk is enough for it. `cycle-region.sh` never
  fetched a chart from the FAA: its fetch ran against a stand-in only. The
  first run after M17 reaches `main` makes a whole new set, because the
  region is new: see "Asking the FAA". The 37 charts' entries in the dry run
  were made up from older ones. A set of 89 charts with a region was not
  made, only one of 37. A set with two regions, or with none, was not tried
  beyond the manifest script: with no region the workflow's list of region
  jobs would be empty, and what GitHub does with that was not tried.
- **The second region** (M19). Nothing of it has run on GitHub either: two
  region jobs side by side, each taking its own artifact by name, and the
  publishing job with two overview files. The push that puts the region on
  `main` makes the first run after it publish a whole new set, because a
  region that is not in the published manifest counts as new. The dry run's
  set of two regions held 74 charts of two editions, to show the manifest's
  form: see "A second region". A set of 125 charts with both regions was not
  made.
- **The other thirty-six IFR enroute low charts** (M18). Nothing of them has
  run on GitHub. `cycle-chart.sh` did not run for them, because it fetches a
  chart. The cycle's workflow has not run with 125 charts, and neither has
  its publishing job, which took 13 minutes 34 seconds for 56 charts and may
  take 45. With 125 charts the look job asks 250 questions, not the 178 of
  the bullet on the two dates. The manifest script did not run with a set of
  125, and no release of that size was made.
- **Whether a boundary holds on edition 100**, for every chart of the
  cycle. The sheet check will say whether each file has the size and the
  place of the edition its boundary was measured on, and no more than
  that.
- **GitHub's rule on idle repos.** GitHub turns a scheduled workflow off in
  a public repo that has had no activity for 60 days, and sends a notice
  first. Its documentation does not say what counts as activity. A cycle is
  56 days, so a quiet repo could lose its schedule between two editions.

## Not in this milestone

- One merged file for a region, and the rule for which chart lies on top.
  (M17 took this up, after this milestone: the chart list has a region with
  its charts' order, and a set gets the region's overview file. A merged
  file with every zoom is not made.)
- The tile format and the tile size. The files are large because averaged
  tiles compress poorly as PNG. (M15 took this up, after this milestone: the
  tile size and the PNG writer changed, and the files are smaller.)
- A host that a web page can read the tiles from, and the map page (M14).
- Terminal area charts, helicopter charts and IFR charts beyond the two
  that have a boundary.
