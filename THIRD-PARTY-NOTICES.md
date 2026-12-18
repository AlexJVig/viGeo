# Third-party notices

viGeo is ported in part from GDAL and PROJ, and its math functions are copied
from the `libm` crate. This file lists every project that code was ported
from, with that project's full license text.

Each ported file in this repo starts with an origin header: the project, its
version, the path of the original file, and the original file's copyright
notice copied word for word. When a file is ported, this file is updated in
the same commit.

## GDAL 3.13.3

Source: <https://github.com/OSGeo/gdal>, tag `v3.13.3`.

Files ported from, with the copyright lines of each:

- `frmts/gtiff/gtiffdataset_read.cpp`, ported in `crates/format-geotiff/src/geotransform.rs`
  - Copyright (c) 1998, 2002, Frank Warmerdam <warmerdam@pobox.com>
  - Copyright (c) 2007-2015, Even Rouault <even dot rouault at spatialys dot com>
- `frmts/gtiff/gt_wkt_srs.cpp`, ported in `crates/format-geotiff/src/srs.rs`
  - Copyright (c) 1999, Frank Warmerdam
  - Copyright (c) 2008-2014, Even Rouault <even dot rouault at spatialys.com>
- `gcore/tiff_common.cpp`, ported in `crates/format-geotiff/src/color.rs`
  - Copyright (c) 2024, Even Rouault <even dot rouault at spatialys.com>
- `ogr/ogrspatialreference.cpp`, ported in `crates/format-geotiff/src/srs.rs`
  - Copyright (c) 1999,  Les Technologies SoftMap Inc.
  - Copyright (c) 2008-2018, Even Rouault <even.rouault at spatialys.com>
- `apps/gdalinfo_lib.cpp`, ported in `crates/cli/src/corner.rs`
  - Copyright (c) 1998, Frank Warmerdam
  - Copyright (c) 2007-2015, Even Rouault <even.rouault at spatialys.com>
  - Copyright (c) 2015, Faza Mahamood
- `port/cpl_conv.cpp`, ported in `crates/cli/src/corner.rs`
  - Copyright (c) 1998, Frank Warmerdam
  - Copyright (c) 2007-2014, Even Rouault <even dot rouault at spatialys.com>
- `gcore/tilematrixset.cpp`, ported in `crates/tiles/src/grid.rs`
  - Copyright (c) 2020, Even Rouault <even dot rouault at spatialys.com>
- `apps/gdalalg_raster_tile.cpp`, ported in `crates/tiles/src/grid.rs`
  - Copyright (c) 2025, Even Rouault <even dot rouault at spatialys.com>
- `alg/gdaltransformer.cpp`, ported in `crates/core/src/geo_transform.rs`
  - Copyright (c) 2002, i3 - information integration and imaging Fort Collin, CO
  - Copyright (c) 2008-2013, Even Rouault <even dot rouault at spatialys.com>
  - Copyright (c) 2021, CLS
- `alg/gdalwarpkernel.cpp`, ported in `crates/warp/src/near.rs`
  - Copyright (c) 2003, Frank Warmerdam <warmerdam@pobox.com>
  - Copyright (c) 2008-2013, Even Rouault <even dot rouault at spatialys.com>
- `gcore/overview.cpp`, ported in `crates/warp/src/average.rs`
  - Copyright (c) 2000, Frank Warmerdam
  - Copyright (c) 2007-2010, Even Rouault <even dot rouault at spatialys.com>
- `gcore/rasterio.cpp`, ported in `crates/warp/src/average.rs`
  - Copyright (c) 1998, Frank Warmerdam
  - Copyright (c) 2007-2014, Even Rouault <even dot rouault at spatialys.com>

Each of these files is marked `SPDX-License-Identifier: MIT`. The license
text below is the "GDAL/OGR General" section of GDAL's `LICENSE.TXT`, word
for word.

```text
GDAL/OGR General
----------------

In general GDAL/OGR is licensed under an MIT style license with the
following terms:

Permission is hereby granted, free of charge, to any person obtaining a
copy of this software and associated documentation files (the "Software"),
to deal in the Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, sublicense,
and/or sell copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included
in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

## libgeotiff, as bundled in GDAL 3.13.3

Source: the copy of libgeotiff inside GDAL's source tree, tag `v3.13.3`,
folder `frmts/gtiff/libgeotiff`. libgeotiff's own home is
<https://github.com/OSGeo/libgeotiff>.

File ported from, with its copyright lines:

- `frmts/gtiff/libgeotiff/geo_normalize.c`, ported in `crates/format-geotiff/src/srs.rs`
  - Copyright (c) 1999, Frank Warmerdam
  - Copyright (c) 2018, Even Rouault <even.rouault at spatialys.com>

That file is marked `SPDX-License-Identifier: MIT`. The text below is the
libgeotiff project's `LICENSE` file, word for word, as fetched from its
repository on 2026-11-28. Its section on code by Frank Warmerdam is the one
that applies to the file above.

```text
        libgeotiff Licensing
        ====================

All the source code in this toolkit are either in the public domain, or under
the MIT License.  In any event it is all considered to be free to use
for any purpose (including commercial software).  No credit is required
though some of the code requires that the specific source code modules
retain their existing copyright statements.  In
particular, no part of this code is "copyleft", nor does it imply any
requirement for users to disclose this or their own source code.

All components not carrying their own copyright message, but distributed
with libgeotiff should be considered to be under the same license as
Niles' code.

---------

Code by Frank Warmerdam has this copyright notice (directly copied from
X Consortium licence):

 * Copyright (c) 1999, Frank Warmerdam
 *
 * Permission is hereby granted, free of charge, to any person obtaining a
 * copy of this software and associated documentation files (the "Software"),
 * to deal in the Software without restriction, including without limitation
 * the rights to use, copy, modify, merge, publish, distribute, sublicense,
 * and/or sell copies of the Software, and to permit persons to whom the
 * Software is furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included
 * in all copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
 * OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
 * THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
 * FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
 * DEALINGS IN THE SOFTWARE.

-----------

Code by Niles Ritter is under this licence:

 *    Written By: Niles D. Ritter.
 *
 *  copyright (c) 1995   Niles D. Ritter
 *
 *  Permission granted to use this software, so long as this copyright
 *  notice accompanies any products derived therefrom.

----------

The cmake/*.cmake macros are under the following BSD license.  This does
not affect produced binaries or the library.

--

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.
3. The name of the author may not be used to endorse or promote products
   derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR ``AS IS'' AND ANY EXPRESS OR
IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES
OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED.
IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT
NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF
THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## PROJ 9.8.1

Source: <https://github.com/OSGeo/PROJ>, tag `9.8.1`.

Files ported from:

- `src/projections/lcc.cpp`, ported in `crates/proj/src/lcc.rs`
- `src/projections/merc.cpp`, ported in `crates/proj/src/merc.rs`
- `src/ell_set.cpp`, `src/tsfn.cpp`, `src/msfn.cpp`, `src/phi2.cpp` and
  `src/adjlon.cpp`, ported in `crates/proj/src/pj.rs`
- `src/fwd.cpp` and `src/inv.cpp`, ported in `crates/proj/src/pj.rs`
  - Copyright (c) 2000, Frank Warmerdam
  - Copyright (c) 2018, Thomas Knudsen / SDFE

Only `fwd.cpp` and `inv.cpp` carry a copyright and permission notice of their
own. The other files carry none, and PROJ's `COPYING` file covers them. Its
text follows, word for word. The permission notice in `fwd.cpp` and `inv.cpp`
has the same wording.

```text
All source, data files and other contents of the PROJ package are
available under the following terms.  Note that the PROJ 4.3 and earlier
was "public domain" as is common with US government work, but apparently
this is not a well defined legal term in many countries. Frank Warmerdam placed
everything under the following MIT style license because he believed it is
effectively the same as public domain, allowing anyone to use the code as
they wish, including making proprietary derivatives.

Initial PROJ 4.3 public domain code was put as Frank Warmerdam as copyright
holder, but he didn't mean to imply he did the work. Essentially all work was
done by Gerald Evenden.

Copyright information can be found in source files.

 --------------

 Permission is hereby granted, free of charge, to any person obtaining a
 copy of this software and associated documentation files (the "Software"),
 to deal in the Software without restriction, including without limitation
 the rights to use, copy, modify, merge, publish, distribute, sublicense,
 and/or sell copies of the Software, and to permit persons to whom the
 Software is furnished to do so, subject to the following conditions:

 The above copyright notice and this permission notice shall be included
 in all copies or substantial portions of the Software.

 THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
 OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL
 THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
 FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
 DEALINGS IN THE SOFTWARE.
```

## libm 0.2.16

Source: the `libm` crate, version 0.2.16, from crates.io. Its repository is
<https://github.com/rust-lang/compiler-builtins>. The SHA-256 of the crate
file is `b6d2cec3eae94f9f509c767b45932f1ada8350c4bdb85af2fcab4a3c14807981`.

Files ported from, with the copyright lines of each:

- `src/math/sin.rs`, ported in `crates/proj/src/math/sin.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunPro, a Sun Microsystems, Inc. business.
- `src/math/cos.rs`, ported in `crates/proj/src/math/cos.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunPro, a Sun Microsystems, Inc. business.
- `src/math/tan.rs`, ported in `crates/proj/src/math/tan.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunPro, a Sun Microsystems, Inc. business.
- `src/math/k_sin.rs`, ported in `crates/proj/src/math/k_sin.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunSoft, a Sun Microsystems, Inc. business.
- `src/math/k_cos.rs`, ported in `crates/proj/src/math/k_cos.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunSoft, a Sun Microsystems, Inc. business.
- `src/math/k_tan.rs`, ported in `crates/proj/src/math/k_tan.rs`
  - Copyright 2004 Sun Microsystems, Inc.  All Rights Reserved.
- `src/math/rem_pio2.rs`, ported in `crates/proj/src/math/rem_pio2.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunPro, a Sun Microsystems, Inc. business.
  - Optimized by Bruce D. Evans.
- `src/math/atan.rs`, ported in `crates/proj/src/math/atan.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunPro, a Sun Microsystems, Inc. business.
- `src/math/atan2.rs`, ported in `crates/proj/src/math/atan2.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunSoft, a Sun Microsystems, Inc. business.
- `src/math/expm1.rs`, ported in `crates/proj/src/math/expm1.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunPro, a Sun Microsystems, Inc. business.
- `src/math/exp.rs`, ported in `crates/proj/src/math/exp.rs`
  - Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
- `src/math/log.rs`, ported in `crates/proj/src/math/log.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunSoft, a Sun Microsystems, Inc. business.
- `src/math/log1p.rs`, ported in `crates/proj/src/math/log1p.rs`
  - Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
  - Developed at SunPro, a Sun Microsystems, Inc. business.
- `src/math/pow.rs`, ported in `crates/proj/src/math/pow.rs`
  - Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
- `src/math/asinh.rs`, ported in `crates/proj/src/math/asinh.rs`
  - No notice of its own
- `src/math/atanh.rs`, ported in `crates/proj/src/math/atanh.rs`
  - No notice of its own
- `src/math/sinh.rs`, ported in `crates/proj/src/math/sinh.rs`
  - No notice of its own
- `src/math/expo2.rs`, ported in `crates/proj/src/math/expo2.rs`
  - No notice of its own
- `src/math/hypot.rs`, ported in `crates/proj/src/math/hypot.rs`
  - No notice of its own
- `src/math/generic/scalbn.rs`, ported in `crates/proj/src/math/scalbn.rs`
  - No notice of its own
- `src/math/mod.rs` (the word helpers only), ported in `crates/proj/src/math/mod.rs`
  - No notice of its own

Fourteen of these files carry a permission notice of their own, in one of four
wordings. Each wording follows, word for word, with the files that carry it.
All four are Sun Microsystems' notice from the FreeBSD math library, which is
the origin that each of these files names. `rem_pio2.rs` adds the line
"Optimized by Bruce D. Evans." after its notice.

`sin.rs`, `cos.rs`, `tan.rs`, `rem_pio2.rs`, `atan.rs`, `expm1.rs` and
`log1p.rs`:

```text
====================================================
Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.

Developed at SunPro, a Sun Microsystems, Inc. business.
Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
====================================================
```

`k_sin.rs`, `k_cos.rs`, `atan2.rs` and `log.rs`:

```text
====================================================
Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.

Developed at SunSoft, a Sun Microsystems, Inc. business.
Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
====================================================
```

`exp.rs` and `pow.rs`:

```text
====================================================
Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.

Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
====================================================
```

`k_tan.rs`:

```text
====================================================
Copyright 2004 Sun Microsystems, Inc.  All Rights Reserved.

Permission to use, copy, modify, and distribute this
software is freely granted, provided that this notice
is preserved.
====================================================
```

The other files carry no notice of their own: `asinh.rs`, `atanh.rs`,
`sinh.rs`, `expo2.rs`, `hypot.rs`, `scalbn.rs` and the word helpers in
`mod.rs`. The crate's `LICENSE.txt` covers them. Its MIT license and its
copyright statements follow, word for word. `LICENSE.txt` also holds the
Apache License 2.0, as the other license under which the crate's contributors
agree to license their code. viGeo takes the code under the MIT license, so
that text is not repeated here.

```text
rust-lang/libm as a whole is available for use under the MIT license:

------------------------------------------------------------------------------
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

This Rust library contains the following copyrights:

    Copyright (c) 2018 Jorge Aparicio

Portions of this software are derived from third-party works licensed under
terms compatible with the above MIT license:

* musl libc https://www.musl-libc.org/. This library contains the following
  copyright:

      Copyright © 2005-2020 Rich Felker, et al.

* The CORE-MATH project https://core-math.gitlabpages.inria.fr/. CORE-MATH
  routines are available under the MIT license on a per-file basis.

The musl libc COPYRIGHT file also includes the following notice relevant to
math portions of the library:

------------------------------------------------------------------------------
Much of the math library code (src/math/* and src/complex/*) is
Copyright © 1993,2004 Sun Microsystems or
Copyright © 2003-2011 David Schultz or
Copyright © 2003-2009 Steven G. Kargl or
Copyright © 2003-2009 Bruce D. Evans or
Copyright © 2008 Stephen L. Moshier or
Copyright © 2017-2018 Arm Limited
and labelled as such in comments in the individual source files. All
have been licensed under extremely permissive terms.
------------------------------------------------------------------------------

Copyright notices are retained in src/* files where relevant.
```
