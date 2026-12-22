// The worker that runs the program "vigeo" for a page.
//
// Start it as a module worker, so that it can import host.js:
//
//     const worker = new Worker("worker.js", { type: "module" });
//     worker.postMessage({ chart, name, options });
//
//   chart    The chart, as a Blob: the File that the user picked.
//   name     The chart's file name. The program finds a chart's boundary by
//            its file's name, so it must be the real one.
//   options  More arguments for "vigeo tile", as an array of strings, such
//            as ["--description", "some text"].
//
// The worker runs "vigeo tile /<name> /output.pmtiles <options...>", and
// tells the page with these messages:
//
//     { type: "line", text, error }   A line that the program printed, as
//                                     it comes. `error` is true for its
//                                     error stream.
//     { type: "done", code, size, sha256, seconds, memory }
//                                     The end, and the last message. `code`
//                                     is the program's exit code, `size`
//                                     the output's size in bytes, `sha256`
//                                     its SHA-256 as 64 hex digits, `seconds`
//                                     the time the program ran, and
//                                     `memory` the size in bytes that the
//                                     program's memory grew to. When the run
//                                     failed, there is no output: `size` is
//                                     0 and `sha256` is null.
//
// The program needs wasm bytes in browser/vigeo.wasm. scripts/browser.sh
// builds that file.
//
// The files. No file is held in memory, but for small parts. The chart is
// read a piece at a time with FileReaderSync, and what is held of it is one
// window of 1 MB for each open chart file, that the next reads are served
// from. The output and the scratch file that the program keeps beside it
// are in the page's private storage (OPFS), and the program reads and
// writes them at an offset through a synchronous handle. Such a handle
// comes from an asynchronous call, and the program's calls are not
// asynchronous, so both handles are opened before the program starts, under
// fixed names, and the program is shown a file only when it makes one. The
// output's SHA-256 is made from pieces of 1 MB that are read from it.
//
// The output stays in the private storage when the run is a success, as
// "output.pmtiles", for the page to save. The next run takes it away first.
// One worker makes one run at a time.

import { run } from "./host.js";

const OUTPUT = "output.pmtiles";
const SCRATCH = "output.pmtiles.scratch";

// How much of the output is read for each step of its SHA-256.
const HASH_PIECE = 1 << 20;

// How much of the chart one read of FileReaderSync fetches. The program reads
// the chart in tens of thousands of pieces of a few KB, and each call of
// FileReaderSync costs far more than the copy of a few KB does. So a read
// that the last fetch does not hold fetches the next 1 MB from where it
// starts, and the reads after it are served from that. This is bounded: one
// such window is held for each open chart file, and no more.
const READ_AHEAD = 1 << 20;

// SHA-256, a piece at a time. The browser's own crypto.subtle.digest takes a
// whole file in memory, and an output may be hundreds of MB.
//
//     const sha = new Sha256();
//     sha.update(bytes);   // as often as there are bytes
//     sha.digest();        // 64 hex digits
const K = new Uint32Array([
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]);

// Works one block of 64 bytes, from `data` at `at`, into the state `h`.
// `w` is room to work in.
function compress(h, w, data, at) {
  for (let i = 0; i < 16; i++, at += 4) {
    w[i] = (data[at] << 24) | (data[at + 1] << 16) | (data[at + 2] << 8) | data[at + 3];
  }
  for (let i = 16; i < 64; i++) {
    const a = w[i - 15];
    const b = w[i - 2];
    const s0 = ((a >>> 7) | (a << 25)) ^ ((a >>> 18) | (a << 14)) ^ (a >>> 3);
    const s1 = ((b >>> 17) | (b << 15)) ^ ((b >>> 19) | (b << 13)) ^ (b >>> 10);
    w[i] = w[i - 16] + s0 + w[i - 7] + s1;
  }
  let a = h[0];
  let b = h[1];
  let c = h[2];
  let d = h[3];
  let e = h[4];
  let f = h[5];
  let g = h[6];
  let hh = h[7];
  for (let i = 0; i < 64; i++) {
    const s1 = ((e >>> 6) | (e << 26)) ^ ((e >>> 11) | (e << 21)) ^ ((e >>> 25) | (e << 7));
    const choice = (e & f) ^ (~e & g);
    const t1 = (hh + s1 + choice + K[i] + w[i]) | 0;
    const s0 = ((a >>> 2) | (a << 30)) ^ ((a >>> 13) | (a << 19)) ^ ((a >>> 22) | (a << 10));
    const majority = (a & b) ^ (a & c) ^ (b & c);
    const t2 = (s0 + majority) | 0;
    hh = g;
    g = f;
    f = e;
    e = (d + t1) | 0;
    d = c;
    c = b;
    b = a;
    a = (t1 + t2) | 0;
  }
  h[0] += a;
  h[1] += b;
  h[2] += c;
  h[3] += d;
  h[4] += e;
  h[5] += f;
  h[6] += g;
  h[7] += hh;
}

export class Sha256 {
  constructor() {
    this.h = new Uint32Array([
      0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ]);
    this.w = new Uint32Array(64);
    // The bytes of a block that is not yet whole.
    this.block = new Uint8Array(64);
    this.filled = 0;
    // How many bytes there have been in all.
    this.length = 0;
  }

  update(data) {
    this.length += data.length;
    let at = 0;
    if (this.filled > 0) {
      const take = Math.min(64 - this.filled, data.length);
      this.block.set(data.subarray(0, take), this.filled);
      this.filled += take;
      at = take;
      if (this.filled < 64) {
        return;
      }
      compress(this.h, this.w, this.block, 0);
      this.filled = 0;
    }
    for (; at + 64 <= data.length; at += 64) {
      compress(this.h, this.w, data, at);
    }
    if (at < data.length) {
      this.block.set(data.subarray(at), 0);
      this.filled = data.length - at;
    }
  }

  digest() {
    // The length in bits, as two 32-bit halves.
    const high = Math.floor(this.length / 0x20000000);
    const low = (this.length % 0x20000000) * 8;
    // A 1 bit, zeros, and the length, to fill the last block.
    const padding = new Uint8Array((this.filled < 56 ? 64 : 128) - this.filled);
    padding[0] = 0x80;
    const end = new DataView(padding.buffer);
    end.setUint32(padding.length - 8, high);
    end.setUint32(padding.length - 4, low);
    this.update(padding);
    return Array.from(this.h, (word) => word.toString(16).padStart(8, "0")).join("");
  }
}

// An error as a file system gives it, with a code for the host.
function coded(code, message) {
  const error = new Error(message);
  error.code = code;
  return error;
}

// Removes a file of the private storage. No such file is no error.
async function removeEntry(directory, name) {
  try {
    await directory.removeEntry(name);
  } catch (e) {
    if (e.name !== "NotFoundError") {
      throw e;
    }
  }
}

// A file of the page's private storage that the program can make and
// remove. Its handle is open from the start. `made` tells whether the
// program has made it, and until it has, the program sees no such file.
async function slot(directory, name) {
  await removeEntry(directory, name);
  const entry = await directory.getFileHandle(name, { create: true });
  return { name, handle: await entry.createSyncAccessHandle(), made: false };
}

// An open file of such a slot. Closing it keeps the handle open: the worker
// needs the handle again after the program is over.
function slotFile({ handle }) {
  return {
    read: (bytes, at) => handle.read(bytes, { at }),
    write: (bytes, at) => handle.write(bytes, { at }),
    size: () => handle.getSize(),
    close: () => handle.flush(),
  };
}

// An open file of the chart, which is read and never written. It holds the
// last window that was fetched, as READ_AHEAD says.
function chartFile(chart) {
  const reader = new FileReaderSync();
  const fetchFrom = (at, length) => new Uint8Array(reader.readAsArrayBuffer(chart.slice(at, at + length)));
  let start = 0;
  let held = new Uint8Array(0);
  return {
    read(bytes, at) {
      // A read as large as a window goes straight through.
      if (bytes.length >= READ_AHEAD) {
        const got = fetchFrom(at, bytes.length);
        bytes.set(got);
        return got.length;
      }
      if (at < start || at + bytes.length > start + held.length) {
        start = at;
        held = fetchFrom(at, READ_AHEAD);
      }
      // Less than asked for, only at the end of the chart.
      const count = Math.min(bytes.length, Math.max(0, start + held.length - at));
      bytes.set(held.subarray(at - start, at - start + count));
      return count;
    },
    write() {
      throw coded("EACCES", "the chart is read only");
    },
    size: () => chart.size,
    close() {},
  };
}

// The files that the program sees: the chart, the output and the scratch
// file. Nothing else.
function filesOf(chart, name, output, scratch) {
  const slots = new Map([
    [output.name, output],
    [scratch.name, scratch],
  ]);
  return {
    stat(path) {
      if (path === name) {
        return { size: chart.size, directory: false };
      }
      const found = slots.get(path);
      return found?.made ? { size: found.handle.getSize(), directory: false } : null;
    },

    open(path, how) {
      if (path === name) {
        if (how.write || how.truncate || how.create) {
          throw coded(how.exclusive ? "EEXIST" : "EACCES", "the chart is read only");
        }
        return chartFile(chart);
      }
      const found = slots.get(path);
      if (found === undefined) {
        throw coded(how.create ? "EACCES" : "ENOENT", "the program may not make this file");
      }
      if (!found.made) {
        if (!how.create) {
          throw coded("ENOENT", "no such file");
        }
        found.made = true;
      } else if (how.create && how.exclusive) {
        throw coded("EEXIST", "the file exists");
      } else if (how.truncate) {
        found.handle.truncate(0);
      }
      return slotFile(found);
    },

    // The file is emptied, and it is gone for the program.
    unlink(path) {
      const found = slots.get(path);
      if (found === undefined) {
        throw coded(path === name ? "EACCES" : "ENOENT", "the program may not remove this file");
      }
      if (!found.made) {
        throw coded("ENOENT", "no such file");
      }
      found.handle.truncate(0);
      found.made = false;
    },
  };
}

// The SHA-256 of a file, read in pieces.
function hashOf(handle) {
  const sha = new Sha256();
  const piece = new Uint8Array(HASH_PIECE);
  const size = handle.getSize();
  for (let at = 0; at < size; ) {
    const got = handle.read(piece, { at });
    if (got === 0) {
      throw new Error("the output could not be read to the end");
    }
    sha.update(piece.subarray(0, got));
    at += got;
  }
  return sha.digest();
}

let busy = false;

async function start({ chart, name, options }) {
  const line = (text, error) => self.postMessage({ type: "line", text, error });
  let code = 1;
  let size = 0;
  let sha256 = null;
  let seconds = 0;
  let memory = 0;
  let directory = null;
  let output = null;
  let scratch = null;
  try {
    if (name === OUTPUT || name === SCRATCH) {
      throw new Error(`a chart cannot be named ${name}: that name is for the output`);
    }
    // The wasm bytes come first, so that a missing file is told at once.
    const response = await fetch(new URL("./vigeo.wasm", import.meta.url));
    if (!response.ok) {
      throw new Error(`vigeo.wasm could not be fetched (${response.status}): run scripts/browser.sh`);
    }
    const module = await WebAssembly.compile(await response.arrayBuffer());

    directory = await navigator.storage.getDirectory();
    output = await slot(directory, OUTPUT);
    scratch = await slot(directory, SCRATCH);

    const files = filesOf(chart, name, output, scratch);
    const started = performance.now();
    ({ code, memory } = await run(module, ["tile", `/${name}`, `/${OUTPUT}`, ...options], files, line));
    seconds = (performance.now() - started) / 1000;

    if (code === 0 && output.made) {
      size = output.handle.getSize();
      sha256 = hashOf(output.handle);
    }
  } catch (e) {
    line(`${e?.message ?? e}`, true);
    code = 1;
    size = 0;
    sha256 = null;
  } finally {
    // The handles are closed, the scratch file is removed, and so is an
    // output that is of no use.
    for (const made of [output, scratch]) {
      try {
        made?.handle.close();
      } catch (e) {
        line(`a file of the private storage could not be closed: ${e?.message ?? e}`, true);
      }
    }
    try {
      if (scratch !== null) {
        await removeEntry(directory, SCRATCH);
      }
      if (output !== null && code !== 0) {
        await removeEntry(directory, OUTPUT);
      }
    } catch (e) {
      line(`the private storage could not be cleaned: ${e?.message ?? e}`, true);
    }
  }
  self.postMessage({ type: "done", code, size, sha256, seconds, memory });
}

// Only a worker answers. Where this file is imported for its Sha256 alone,
// nothing starts.
if (typeof WorkerGlobalScope !== "undefined" && self instanceof WorkerGlobalScope) {
  self.onmessage = (event) => {
    if (busy) {
      self.postMessage({ type: "line", text: "this worker is running already: start a new one", error: true });
      return;
    }
    busy = true;
    start(event.data).finally(() => {
      busy = false;
    });
  };
}
