// The host of the program "vigeo", built for the Rust target wasm32-wasip1.
//
// A wasm program cannot open a file, read the clock or print by itself. It
// asks its host, through a fixed set of calls: WASI preview 1. This file is
// the host, and nothing else. It is plain JavaScript with no library. It
// imports nothing from Node and uses nothing that only a browser has, so a
// browser's worker and Node both load it.
//
// The program asks for 18 calls, and this host has those 18. Rust's test
// programs ask for three more: random_get, fd_filestat_get and sched_yield.
// The host has them too, so that the tests of the crates can run in wasm
// under it. If a program is built so that it asks for any other call, `run`
// stops before the start and names it.
//
// Use:
//
//     import { run } from "./host.js";
//     const { code, memory } = await run(module, args, files, onLine);
//
//   module  The compiled program: a WebAssembly.Module.
//   args    The arguments of the program after its name, as strings.
//   files   The place's way to reach files. See below.
//   onLine  Gets each line the program prints: onLine(text, isError). The
//           flag is true for the program's error stream. The text has no
//           line ending.
//
// `run` gives back the exit code of the program, and the size in bytes that
// its memory had grown to. A trap, which is how a Rust panic ends, is told
// as a line to onLine, and the code is then 134.
//
// The files. The program sees one folder, which is named "/". All its files
// are in it, or in folders below it. The host does not look into those
// folders: it hands the path on, as text with "/" between the parts, with no
// "/" at the start, and with no "." part, no ".." part and no empty part. A
// path with a ".." part is refused before it gets to `files`. The folder
// itself is the host's own, and `files` is never asked about it.
//
//     files.stat(path)       Gives { size, directory } for what is at the
//                            path, or null when there is nothing.
//     files.open(path, how)  Gives an open file. `how` is { write, create,
//                            exclusive, truncate }, four true or false.
//                            "exclusive" means that the file must not exist
//                            yet. The file is written only when "write" is
//                            true.
//     files.unlink(path)     Removes a file.
//
// An open file:
//
//     file.read(bytes, at)   Reads into `bytes`, from the file's position
//                            `at`. Gives how many bytes it read, which is 0
//                            at the end of the file. `bytes` is a view on
//                            the program's memory: fill it, and do not keep
//                            it.
//     file.write(bytes, at)  Writes `bytes` at the position `at`. Gives how
//                            many bytes it wrote. Do not keep `bytes`.
//     file.size()            Gives the size of the file.
//     file.close()
//
// A call of `files` that fails throws an error with a `code` as Node gives
// it: "ENOENT", "EEXIST", "EISDIR", "ENOTDIR", "EACCES" or "EPERM". Any
// other error is told as a line to onLine, and the program gets an I/O
// error.
//
// No file is held in memory. The bytes go between the program's memory and
// the open file, a piece at a time. The memory of the program is replaced
// when it grows, so each call makes its views on it anew and keeps none.

// The numbers that WASI preview 1 uses.
const ERRNO = {
  acces: 2,
  badf: 8,
  exist: 20,
  inval: 28,
  io: 29,
  isdir: 31,
  noent: 44,
  notdir: 54,
  notsup: 58,
  spipe: 70,
  notcapable: 76,
};

// What the codes of a failed call of `files` mean.
const ERRNO_OF_CODE = {
  ENOENT: ERRNO.noent,
  EEXIST: ERRNO.exist,
  EISDIR: ERRNO.isdir,
  ENOTDIR: ERRNO.notdir,
  EACCES: ERRNO.acces,
  EPERM: ERRNO.acces,
};

const FILETYPE = { characterDevice: 2, directory: 3, regularFile: 4 };
const OFLAGS = { creat: 1, directory: 2, excl: 4, trunc: 8 };
const WHENCE = { set: 0, cur: 1, end: 2 };

// The right to write, among the rights that a program asks for when it
// opens a file.
const RIGHT_FD_WRITE = 1n << 6n;
const ALL_RIGHTS = 0xffffffffffffffffn;

// 0, 1 and 2 are the program's input, output and error stream. 3 is the
// folder. The files that the program opens get the numbers after it.
const STDIN = 0;
const STDOUT = 1;
const STDERR = 2;
const ROOT = 3;

const MOST_SAFE = BigInt(Number.MAX_SAFE_INTEGER);

// How the program leaves, when it calls proc_exit. It is thrown out of the
// program's own calls, and `run` catches it.
class ProgramExit {
  constructor(code) {
    this.code = code;
  }
}

// A call that ends with a number for the program. It is thrown inside a
// call, and `answer` turns it into the number.
class Refused {
  constructor(errno) {
    this.errno = errno;
  }
}

// Cuts what the program prints into lines. Rust's error stream gives one
// line in several pieces, so a piece with no line end waits for the rest.
function lineCutter(onLine, isError) {
  const decoder = new TextDecoder();
  let waiting = "";
  return {
    add(bytes) {
      waiting += decoder.decode(bytes, { stream: true });
      let start = 0;
      for (let end = waiting.indexOf("\n"); end !== -1; end = waiting.indexOf("\n", start)) {
        onLine(waiting.slice(start, end), isError);
        start = end + 1;
      }
      waiting = waiting.slice(start);
    },
    // What is left when the program is over.
    finish() {
      waiting += decoder.decode();
      if (waiting !== "") {
        onLine(waiting, isError);
      }
      waiting = "";
    },
  };
}

// The path that the program gave, as `files` gets it: the parts that count,
// joined with "/". The folder itself is "". A path with a ".." part is
// refused.
function cleanPath(text) {
  const parts = [];
  for (const part of text.split("/")) {
    if (part === "..") {
      throw new Refused(ERRNO.notcapable);
    }
    if (part !== "" && part !== ".") {
      parts.push(part);
    }
  }
  return parts.join("/");
}

export async function run(module, args, files, onLine) {
  // The program's memory, once it exists. Its views are made anew at each
  // use: when the memory grows, its buffer is replaced, and an old view is
  // of no use.
  let memory = null;
  const view = () => new DataView(memory.buffer);
  const bytes = (at, length) => new Uint8Array(memory.buffer, at, length);

  // A number from the program is signed, so an address of 2 GB or more is
  // negative. This makes it a plain 32-bit number again.
  const u32 = (number) => number >>> 0;
  const put32 = (at, value) => view().setUint32(u32(at), value, true);
  const put64 = (at, value) => view().setBigUint64(u32(at), value, true);

  // The files the program has open. The first is 4.
  const open = new Map();
  let nextFd = 4;

  const stdout = lineCutter(onLine, false);
  const stderr = lineCutter(onLine, true);
  const pathDecoder = new TextDecoder("utf-8", { fatal: true });
  // The first argument is the program's own name, which it skips.
  const argv = ["vigeo", ...args].map((arg) => new TextEncoder().encode(`${arg}\0`));

  // A position is a number, and what is not a safe integer is refused.
  function offsetOf(big) {
    if (big > MOST_SAFE || big < -MOST_SAFE) {
      throw new Refused(ERRNO.inval);
    }
    return Number(big);
  }
  function checked(at) {
    if (!Number.isSafeInteger(at) || at < 0) {
      throw new Refused(ERRNO.inval);
    }
    return at;
  }

  // The path of a call that has a folder and a path. Only the folder at 3
  // exists.
  function pathOf(fd, at, length) {
    if (fd !== ROOT) {
      throw new Refused(ERRNO.notdir);
    }
    let text;
    try {
      text = pathDecoder.decode(bytes(u32(at), u32(length)));
    } catch {
      throw new Refused(ERRNO.inval);
    }
    return cleanPath(text);
  }

  // The open file of a call. The folder is not a file.
  function fileOf(fd) {
    const entry = open.get(fd);
    if (entry === undefined) {
      throw new Refused(fd === ROOT ? ERRNO.isdir : ERRNO.badf);
    }
    return entry;
  }

  // The pieces of memory that a call reads from or writes into.
  function pieces(at, count) {
    const dv = view();
    const list = [];
    for (let i = 0; i < u32(count); i++) {
      const piece = u32(at) + 8 * i;
      list.push([dv.getUint32(piece, true), dv.getUint32(piece + 4, true)]);
    }
    return list;
  }

  // The 64 bytes that tell about a file, a folder or a stream.
  function putFilestat(at, filetype, size) {
    const dv = view();
    const base = u32(at);
    dv.setBigUint64(base, 0n, true); // The device.
    dv.setBigUint64(base + 8, 0n, true); // The inode.
    dv.setUint8(base + 16, filetype);
    dv.setBigUint64(base + 24, 1n, true); // One link.
    dv.setBigUint64(base + 32, BigInt(size), true);
    // The times are not kept. The program does not ask for them.
    dv.setBigUint64(base + 40, 0n, true);
    dv.setBigUint64(base + 48, 0n, true);
    dv.setBigUint64(base + 56, 0n, true);
  }

  // Every call answers with a number: 0, or what went wrong.
  function answer(call) {
    try {
      call();
      return 0;
    } catch (e) {
      if (e instanceof Refused) {
        return e.errno;
      }
      if (Object.hasOwn(ERRNO_OF_CODE, e?.code)) {
        return ERRNO_OF_CODE[e.code];
      }
      onLine(`the host: ${e?.name ?? "Error"}: ${e?.message ?? e}`, true);
      return ERRNO.io;
    }
  }

  // The calls: the program's 18, and the three more of Rust's test programs.
  // This is all that a program may ask for.
  const calls = {
    args_sizes_get: (countAt, sizeAt) =>
      answer(() => {
        put32(countAt, argv.length);
        put32(sizeAt, argv.reduce((sum, arg) => sum + arg.length, 0));
      }),

    args_get: (pointersAt, textAt) =>
      answer(() => {
        let at = u32(textAt);
        argv.forEach((arg, i) => {
          put32(u32(pointersAt) + 4 * i, at);
          bytes(at, arg.length).set(arg);
          at += arg.length;
        });
      }),

    // The program gets no variables.
    environ_sizes_get: (countAt, sizeAt) =>
      answer(() => {
        put32(countAt, 0);
        put32(sizeAt, 0);
      }),

    environ_get: () => 0,

    // Id 0 is the clock of the day, and id 1 is the one for timing. Both
    // give nanoseconds.
    clock_time_get: (id, _precision, timeAt) =>
      answer(() => {
        if (id === 0) {
          put64(timeAt, BigInt(Date.now()) * 1_000_000n);
        } else if (id === 1) {
          put64(timeAt, BigInt(Math.round(performance.now() * 1e6)));
        } else {
          throw new Refused(ERRNO.inval);
        }
      }),

    fd_close: (fd) =>
      answer(() => {
        if (fd >= STDIN && fd <= ROOT) {
          return; // The program's streams and folder stay.
        }
        const entry = fileOf(fd);
        open.delete(fd);
        entry.file.close();
      }),

    fd_fdstat_get: (fd, at) =>
      answer(() => {
        let filetype = FILETYPE.regularFile;
        if (fd >= STDIN && fd <= STDERR) {
          filetype = FILETYPE.characterDevice;
        } else if (fd === ROOT) {
          filetype = FILETYPE.directory;
        } else {
          fileOf(fd);
        }
        const dv = view();
        const base = u32(at);
        dv.setUint8(base, filetype);
        dv.setUint8(base + 1, 0);
        dv.setUint16(base + 2, 0, true); // No flags.
        dv.setUint32(base + 4, 0, true);
        dv.setBigUint64(base + 8, ALL_RIGHTS, true);
        dv.setBigUint64(base + 16, ALL_RIGHTS, true);
      }),

    // About the same as path_filestat_get, for a stream, the folder or an
    // open file. Rust's test programs ask for it.
    fd_filestat_get: (fd, at) =>
      answer(() => {
        if (fd >= STDIN && fd <= STDERR) {
          putFilestat(at, FILETYPE.characterDevice, 0);
        } else if (fd === ROOT) {
          putFilestat(at, FILETYPE.directory, 0);
        } else {
          putFilestat(at, FILETYPE.regularFile, fileOf(fd).file.size());
        }
      }),

    // The one folder is "/", and there is no other. The program asks for
    // 3, 4, 5 and so on until it is told "no such number".
    fd_prestat_get: (fd, at) =>
      answer(() => {
        if (fd !== ROOT) {
          throw new Refused(ERRNO.badf);
        }
        const dv = view();
        dv.setUint8(u32(at), 0); // A folder.
        dv.setUint32(u32(at) + 4, 1, true); // Its name has one byte.
      }),

    fd_prestat_dir_name: (fd, at, length) =>
      answer(() => {
        if (fd !== ROOT) {
          throw new Refused(ERRNO.badf);
        }
        if (u32(length) < 1) {
          throw new Refused(ERRNO.inval);
        }
        bytes(u32(at), 1)[0] = "/".charCodeAt(0);
      }),

    fd_read: (fd, piecesAt, piecesCount, doneAt) =>
      answer(() => {
        let total = 0;
        if (fd !== STDIN) {
          const entry = fileOf(fd);
          reading: for (const [at, length] of pieces(piecesAt, piecesCount)) {
            for (let filled = 0; filled < length; ) {
              const got = entry.file.read(bytes(at + filled, length - filled), entry.at);
              if (got === 0) {
                break reading;
              }
              filled += got;
              total += got;
              entry.at = checked(entry.at + got);
            }
          }
        }
        put32(doneAt, total);
      }),

    // This and path_create_directory are asked for by the output as a
    // folder of tiles only. This host has no folders, so it does not
    // offer that output: "tile" is to be given a name that ends in
    // .pmtiles.
    fd_readdir: () => ERRNO.notsup,

    fd_seek: (fd, offset, whence, newAt) =>
      answer(() => {
        if (fd >= STDIN && fd <= STDERR) {
          throw new Refused(ERRNO.spipe); // A stream cannot be searched.
        }
        const entry = fileOf(fd);
        let from;
        if (whence === WHENCE.set) {
          from = 0;
        } else if (whence === WHENCE.cur) {
          from = entry.at;
        } else if (whence === WHENCE.end) {
          from = entry.file.size();
        } else {
          throw new Refused(ERRNO.inval);
        }
        entry.at = checked(from + offsetOf(offset));
        put64(newAt, BigInt(entry.at));
      }),

    fd_write: (fd, piecesAt, piecesCount, doneAt) =>
      answer(() => {
        let total = 0;
        if (fd === STDOUT || fd === STDERR) {
          const lines = fd === STDOUT ? stdout : stderr;
          for (const [at, length] of pieces(piecesAt, piecesCount)) {
            lines.add(bytes(at, length));
            total += length;
          }
        } else {
          const entry = fileOf(fd);
          if (!entry.write) {
            throw new Refused(ERRNO.badf);
          }
          for (const [at, length] of pieces(piecesAt, piecesCount)) {
            for (let written = 0; written < length; ) {
              const put = entry.file.write(bytes(at + written, length - written), entry.at);
              if (!(put > 0)) {
                throw new Error("a write put no bytes");
              }
              written += put;
              total += put;
              entry.at = checked(entry.at + put);
            }
          }
        }
        put32(doneAt, total);
      }),

    // As fd_readdir.
    path_create_directory: () => ERRNO.notsup,

    path_filestat_get: (fd, _flags, at, length, resultAt) =>
      answer(() => {
        const path = pathOf(fd, at, length);
        const found = path === "" ? { size: 0, directory: true } : files.stat(path);
        if (found === null) {
          throw new Refused(ERRNO.noent);
        }
        putFilestat(resultAt, found.directory ? FILETYPE.directory : FILETYPE.regularFile, found.size);
      }),

    path_open: (fd, _dirflags, at, length, oflags, rights, _inheriting, fdflags, newAt) =>
      answer(() => {
        const path = pathOf(fd, at, length);
        if (fdflags !== 0) {
          throw new Refused(ERRNO.notsup); // Append, sync and the like.
        }
        // Only regular files are opened.
        const directory = (oflags & OFLAGS.directory) !== 0;
        if (path === "") {
          throw new Refused(directory ? ERRNO.notsup : ERRNO.isdir);
        }
        if (directory) {
          const found = files.stat(path);
          if (found === null) {
            throw new Refused(ERRNO.noent);
          }
          throw new Refused(found.directory ? ERRNO.notsup : ERRNO.notdir);
        }
        const how = {
          write: (rights & RIGHT_FD_WRITE) !== 0n,
          create: (oflags & OFLAGS.creat) !== 0,
          exclusive: (oflags & OFLAGS.excl) !== 0,
          truncate: (oflags & OFLAGS.trunc) !== 0,
        };
        const file = files.open(path, how);
        open.set(nextFd, { file, at: 0, write: how.write });
        put32(newAt, nextFd++);
      }),

    path_unlink_file: (fd, at, length) =>
      answer(() => {
        const path = pathOf(fd, at, length);
        if (path === "") {
          throw new Refused(ERRNO.isdir);
        }
        files.unlink(path);
      }),

    proc_exit: (code) => {
      throw new ProgramExit(u32(code));
    },

    // The two that are left are for Rust's test programs. A call of
    // crypto.getRandomValues gives 65,536 bytes at most.
    random_get: (at, length) =>
      answer(() => {
        for (let done = 0; done < u32(length); done += 65536) {
          crypto.getRandomValues(bytes(u32(at) + done, Math.min(65536, u32(length) - done)));
        }
      }),

    // There is one thread, so there is no one to yield to.
    sched_yield: () => 0,
  };

  // Stop before the start, and say which call is missing.
  for (const { module: from, name, kind } of WebAssembly.Module.imports(module)) {
    if (from !== "wasi_snapshot_preview1" || kind !== "function" || !Object.hasOwn(calls, name)) {
      throw new Error(`the program asks its host for ${from}.${name}, which this host does not have`);
    }
  }
  const instance = await WebAssembly.instantiate(module, { wasi_snapshot_preview1: calls });
  memory = instance.exports.memory;
  if (!(memory instanceof WebAssembly.Memory) || typeof instance.exports._start !== "function") {
    throw new Error("the program has no memory, or no _start to call");
  }

  let code = 0;
  try {
    instance.exports._start();
  } catch (e) {
    if (e instanceof ProgramExit) {
      code = e.code;
    } else {
      onLine(`the program stopped on a trap: ${e?.name ?? "Error"}: ${e?.message ?? e}`, true);
      code = 134;
    }
  } finally {
    // What the program left open is closed here, so that no file stays held.
    for (const entry of open.values()) {
      try {
        entry.file.close();
      } catch (e) {
        onLine(`the host: a file could not be closed: ${e?.message ?? e}`, true);
      }
    }
    open.clear();
    stdout.finish();
    stderr.finish();
  }
  return { code, memory: memory.buffer.byteLength };
}
