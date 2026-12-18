// Runs the program "vigeo", built for the browser, in Node.
//
// Usage: node browser/run.mjs <the program's arguments>
//        node browser/run.mjs tile chart.tif tiles.pmtiles
//        node browser/run.mjs <a .wasm file> <that program's arguments>
//
// When the first argument names a file that ends in .wasm, that file is the
// program, and it gets the arguments after it. This is the shape that cargo
// wants of a runner for tests: with
//     CARGO_TARGET_WASM32_WASIP1_RUNNER="node /path/to/browser/run.mjs"
// cargo test --target wasm32-wasip1 calls it with each test program's .wasm
// file, and then the test's own arguments. This script reads that file
// itself, with node:fs. The program does not. The first argument of vigeo is
// a command word, never a .wasm file.
//
// This is the same host as the browser's worker uses (host.js), with real
// files in place of the browser's. So a run here checks our host, and not
// Node's own WASI, which Node calls experimental.
//
// The program sees the folder that Node runs in as its root. It names its
// files by paths from that folder, such as "chart.tif" or "out/tiles.pmtiles".
// A path with ".." is refused, and a path that starts with "/" is taken from
// that folder too.
//
// With no .wasm file named, the program is browser/vigeo.wasm, beside this
// file. scripts/browser.sh builds it. The lines that the program prints go
// to stdout and stderr, and Node exits with the program's own code.
//
// Needs Node, and nothing else. Node 24 ran it on GitHub. An older Node was
// not tried.

import { constants, closeSync, fstatSync, openSync, readFileSync, readSync, statSync, unlinkSync, writeSync } from "node:fs";

import { run } from "./host.js";

// Files of the folder that Node runs in, as host.js asks for them.
const files = {
  stat(path) {
    const found = statSync(path, { throwIfNoEntry: false });
    return found === undefined ? null : { size: found.size, directory: found.isDirectory() };
  },

  open(path, how) {
    let flags = how.write ? constants.O_RDWR : constants.O_RDONLY;
    if (how.create) {
      flags |= constants.O_CREAT;
    }
    if (how.exclusive) {
      flags |= constants.O_EXCL;
    }
    if (how.truncate) {
      flags |= constants.O_TRUNC;
    }
    const fd = openSync(path, flags, 0o644);
    return {
      read: (bytes, at) => readSync(fd, bytes, 0, bytes.length, at),
      write: (bytes, at) => writeSync(fd, bytes, 0, bytes.length, at),
      size: () => fstatSync(fd).size,
      close: () => closeSync(fd),
    };
  },

  unlink(path) {
    unlinkSync(path);
  },
};

// A reader that goes away early, as "head" does, is no error of ours.
process.stdout.on("error", () => {});
process.stderr.on("error", () => {});
function print(text, isError) {
  try {
    (isError ? process.stderr : process.stdout).write(`${text}\n`);
  } catch {
    // A closed pipe.
  }
}

try {
  let args = process.argv.slice(2);
  let program = new URL("./vigeo.wasm", import.meta.url);
  if (args[0]?.endsWith(".wasm")) {
    [program, ...args] = args;
  }
  const module = await WebAssembly.compile(readFileSync(program));
  const { code } = await run(module, args, files, print);
  process.exitCode = code;
} catch (e) {
  print(`run.mjs: ${e?.message ?? e}`, true);
  process.exitCode = 1;
}
