# Speed and memory

viGeo tiles a sectional on all the machine's cores and stays under a fixed
amount of memory. This page says how, what the budget is, and how viGeo
compares with GDAL on the same chart and the same machine.

## How the work is shared out

The top zoom is made in blocks of 8 by 8 tiles: the tiles that lie under
one tile three zooms out.

- **A thread makes a whole block.** It reads the block's part of the chart
  once, cuts the block's tiles from that, crops them, and averages the three
  zooms below them, down to the block's own tile. For a sectional those are
  zooms 12 to 9.
- **One thread takes the blocks in order.** It writes their tiles, and makes
  the last zooms from the blocks' own tiles: zooms 8 to 5, which are 52
  tiles for a sectional.
- **The order does not depend on the threads.** Blocks are taken in tile
  order whichever thread finished first, so the file is the same bytes with
  one thread or with sixteen. Tests check that, on small charts in every
  test run and on the real chart against the snapshot.
- **No thread runs far ahead.** A thread does not start a block that is more
  than two blocks per thread beyond the last one taken. That bounds what
  waits its turn when one block is slow.

The threads are the standard library's, and they live in the program. The
crates know nothing of them.

`vigeo tile` takes one thread for every core, and no more than 16 by itself.
`--threads <number>` sets any other number.

## One read for a block

An FAA chart is stored one whole row to a strip, and a row is compressed, so
it has to be decoded from its start to get at any part of it. Before this
milestone every tile read its own part of the chart, and each row was
decoded about 80 times in a run. That was a third of the whole time.

Now a block's part of the chart is read once and held in memory, and its 64
tiles are cut from that. A row is decoded about twelve times. The held part
is about 1,500 by 1,500 pixels of one byte each, a little over 2 MB.

Reads that fall outside the held part go to the file as before, so holding
changes how fast a tile is made and never what is in it.

A block's part can be much larger than that. The IFR chart of the sample
set is in full color, at three bytes a pixel, and lies turned in its file,
so a block that is square on the web map needs a box of the file nearly
twice its own size. Its part would be about 19 MB, and on 8 threads the
program held 327 MB. So a part of more than 4 MB is not held whole: it is
held a quarter of the block at a time, or a sixteenth. With that the same
run holds 92 MB. The four VFR charts of the sample set come out as before,
to the byte.

When several charts are merged, a thread holds a part of each chart that
reaches its block. The charts that reach a block share the 4 MB, and a
chart that does not reach it holds nothing meanwhile. Two sectionals
merged hold 204 to 217 MB on 16 threads: [neighbors.md](neighbors.md).

## Memory

The budget is **256 MB** for a sectional, by the program's own count, on any
machine. The owner set it on 2026-12-01, from these measurements on the
cropped Washington sectional:

| Threads | Held at most, by viGeo's count | By the system |
|---|---|---|
| 1 | 20 MB | 24 MB |
| 2 | 32 MB | 44 MB |
| 4 | 54 MB | 74 MB |
| 8 | 105 MB | 120 MB |
| 16 | 195 MB | 210 MB |

CI's Linux machine, with four cores, held 194 MB on 16 threads. The count
does not depend on the number of cores, only on the number of threads.

That is about 8 MB, and 12 MB more for each thread. A thread's 12 MB are the
held part of the chart, the pixels of a few tiles on their way down the
zooms, and the block's finished tiles until they are taken. None of it
grows with the size of the chart.

The budget is why the program takes no more than 16 threads by itself.

**How it is counted.** Every request the program makes for memory passes
through a counter on its way to the system, and the last line the program
prints gives the most it held. The count is the same on every system. It
leaves out what the program does not ask for: its own code, the threads'
stacks, and what the system keeps in hand. The system's figure for the
process is 4 to 20 MB more.

**The ceiling test.** `scripts/compare.sh` has viGeo make its file on 16
threads, whatever the machine has, because that is where it holds the most.
A test then requires that run to have stayed under the budget. It runs with
the comparison, on every change.

## Compared with GDAL

```sh
scripts/benchmark.sh
```

This times both programs on the Washington sectional. Both run inside
GDAL's container, so they share the machine, its cores and its files. viGeo
is built for Linux for that, which needs Rust's Linux target and no C
toolchain. The chart and the tiles are on the container's own file system.
Every run is made three times, and the fastest is kept.

| Program | Work | Threads | Time | Memory, by the system | Memory, by viGeo's count |
|---|---|---|---|---|---|
| viGeo, in the container | whole sheet, one PMTiles file | 8 | 16.35 s | 98 MB | 104.5 MB |
| viGeo, in the container | whole sheet, one PMTiles file | 1 | 88.08 s | 19 MB | 19.6 MB |
| viGeo, in the container | whole sheet, a folder of tiles | 8 | 14.27 s | 99 MB | 105.5 MB |
| viGeo, in the container | whole sheet, a folder of tiles | 1 | 67.69 s | 18 MB | 19.3 MB |
| GDAL, in the container | whole sheet, a folder of tiles | 8 | 13.89 s | 151 MB | |
| GDAL, in the container | whole sheet, a folder of tiles | 1 | 49.56 s | 460 MB | |
| viGeo, in the container | cropped chart, one PMTiles file | 8 | 15.45 s | 96 MB | 101.1 MB |
| viGeo, in the container | cropped chart, one PMTiles file | 1 | 65.26 s | 18 MB | 19.6 MB |
| viGeo, on this machine | whole sheet, one PMTiles file | 8 | 11.6 s | | 104.0 MB |
| viGeo, on this machine | whole sheet, one PMTiles file | 1 | 58.2 s | | 19.7 MB |
| viGeo, on this machine | cropped chart, one PMTiles file | 8 | 14.0 s | | 103.1 MB |
| viGeo, on this machine | cropped chart, one PMTiles file | 1 | 52.9 s | | 19.6 MB |

This is the script's output of 2026-12-01, on a Mac with eight cores, four
fast and four slow, with GDAL 3.13.3. Other programs were using the Mac at
the time, which shows: the cropped chart is less work than the whole sheet
and still came out slower in one line, and the two one-thread lines for the
whole sheet in the container are 20 seconds apart. Take the numbers as
rough.

What they say, for the same work, the whole sheet into a folder of tiles:

- **With all cores the two take about the same time**: 14.3 seconds for
  viGeo and 13.9 for GDAL.
- **On one thread GDAL is faster**: 50 seconds against 68.
- **viGeo holds less memory**: 99 MB against 151 MB on eight threads, and
  18 MB against 460 MB on one.

The two do not do quite the same work. GDAL projects some positions and
fills in the rest, within an eighth of a pixel, and viGeo projects every
one. GDAL's tiles here are not the ones the comparison checks viGeo
against: those are made with exact positions, in several passes, and take
longer.

Before this milestone viGeo took 90 seconds for the whole sheet, on one
thread. On this Mac it now takes 12 seconds on eight cores, and 58 on one.

## Where the time goes now

A ten-second sample of the program on one thread, before and after this
milestone:

| Work | Before | After |
|---|---|---|
| PNG encoding | 17 % | 44 % |
| Projection math | 29 % | 42 % |
| Decoding the chart's rows | 35 % | 7 % |
| File reads and writes, copying bytes | 12 % | 3 % |
| Clearing outside the crop boundary | 4 % | 0 % |
| The rest | 2 % | 4 % |

The shares on the right are of a smaller whole: one thread's work went from
70 seconds of processor time to 53.

Two kinds of work are left, and both were left on purpose.

- **Projection math.** viGeo projects every pixel. GDAL projects some and
  fills in the rest, within an eighth of a pixel. Doing the same would cost
  the pixel-for-pixel match with GDAL that the comparison rests on.
- **PNG encoding.** It belongs with the choice of tile format, which is
  still open.

## Not covered yet

- Timings on a phone, a Raspberry Pi and in the browser (M13). With one
  thread the program starts no thread at all, which is what a system
  without threads needs.
- A smaller tile format.
