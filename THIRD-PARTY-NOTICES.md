# Third-party notices

viGeo is ported in part from GDAL and PROJ, and its math functions are copied
from the `libm` crate. This file has two parts. The first lists every project
that code was ported from, with that project's full license text. The second,
"What a built program holds besides", lists the other code that a built program
holds: crates from outside, Rust's standard library and, in the program for the
browser, parts of wasi-libc, with the license texts that go with them.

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
`mod.rs`. The crate's `LICENSE.txt` covers them. The whole of `LICENSE.txt`
follows, word for word.

The crate's manifest says `license = "MIT"`. `LICENSE.txt` says that the crate
"as a whole" is available for use under the MIT license. It also holds the
Apache License 2.0, in the part that says that a contributor agrees that their
code can be used under either the MIT license or the Apache-2.0 license. viGeo
takes the code under the MIT license.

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
------------------------------------------------------------------------------

As a contributor, you agree that your code can be used under either the MIT
license or the Apache-2.0 license:

------------------------------------------------------------------------------
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
------------------------------------------------------------------------------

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

## What a built program holds besides

The sections above list code that was ported into viGeo's own source files. A
program that is built from viGeo holds more than that: three crates from
outside, Rust's standard library and, in the program for the browser, parts of
a C library. This part says what each one is and which license viGeo takes
where there is a choice. It gives the license text that goes with each one,
word for word from the file named. It gives no legal opinion: it says what each
file says.

The only built program that viGeo hands out is the one for the browser, built
for `wasm32-wasip1`. A program for another system is not covered: see the end
of this part.

### Crates from outside

Three crates from outside are compiled into the program. They are the same on
every target that was built: macOS, Linux (`aarch64-unknown-linux-musl`) and
the browser (`wasm32-wasip1`). The versions are the ones that `Cargo.lock`
pins, and the SHA-256 of each crate file is the one in `Cargo.lock`. The texts
below are from the crates' own source folders in Cargo's store.

Crates that only the tests use, such as `png` and `pmtiles`, are not in a built
program.

#### `weezl` 0.2.1

Source: the `weezl` crate, version 0.2.1, from crates.io. Its repository is
<https://github.com/image-rs/weezl>. The SHA-256 of the crate file is
`d4ca08e5ef825b65b056d9efbd95c8750683f0a6d0466d02e96dc2e4e360f3d2`.

Used in viGeo: `vigeo-format-geotiff` uses it to decode the LZW compression of
the image data in a chart file.

Its manifest says `license = "MIT OR Apache-2.0"`. viGeo takes it under the MIT
license. The crate's `LICENSE-MIT` follows, word for word.

```text
The MIT License (MIT)

Copyright (c) HeroicKatora 2020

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

```

#### `miniz_oxide` 0.9.1

Source: the `miniz_oxide` crate, version 0.9.1, from crates.io. Its repository
is <https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide>. The SHA-256
of the crate file is
`b63fbc4a50860e98e7b2aa7804ded1db5cbc3aff9193adaff57a6931bf7c4b4c`.

Used in viGeo: `vigeo-format-pmtiles` uses it to deflate the gzip streams that
hold the directories of a PMTiles file, and `vigeo-format-png` uses it to
deflate the data of each PNG tile.

Its manifest says `license = "MIT OR Zlib OR Apache-2.0"`. viGeo takes it under
the MIT license. The crate's `LICENSE-MIT.md`, with its four copyright lines,
follows, word for word.

```text
MIT License

Copyright 2013-2014 RAD Game Tools and Valve Software
Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC
Copyright (c) 2017 Frommi
Copyright (c) 2017-2024 oyvindln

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
```

#### `adler2` 2.0.1

Source: the `adler2` crate, version 2.0.1, from crates.io. Its repository is
<https://github.com/oyvindln/adler2>. The SHA-256 of the crate file is
`320119579fcad9c21884f5c4861d16174d0e06250625266f50fe6898340abefa`.

Used in viGeo: no viGeo crate uses it directly. `miniz_oxide` uses it for the
Adler-32 checksum of a zlib stream.

Its manifest says `license = "0BSD OR MIT OR Apache-2.0"`. viGeo takes it under
the 0BSD license. The crate's `LICENSE-0BSD` follows, word for word.

```text
Copyright (C) Jonas Schievink <jonasschievink@gmail.com>

Permission to use, copy, modify, and/or distribute this software for
any purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR
ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN
AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT
OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.
```

### Rust's standard library, 1.100.1

Source: <https://github.com/rust-lang/rust>, tag `1.100.1`. That is the version
that `rust-toolchain.toml` pins. Every built program holds code from the
standard library (`core`, `alloc` and `std`).

Rust's `COPYRIGHT` file says that, except as otherwise noted, Rust is licensed
under the Apache License 2.0 or the MIT license, at your option. viGeo takes
the MIT license. Rust's `LICENSE-MIT` follows, word for word, and then its
`COPYRIGHT` file, whole. The copyright statement is in that file.

```text
Copyright (c) The Rust Project Contributors

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

```text
Short version for non-lawyers:

The Rust Project is dual-licensed under Apache 2.0 and MIT
terms.

It is Copyright (c) The Rust Project Contributors.

Longer version:

Copyrights in the Rust project are retained by their contributors. No
copyright assignment is required to contribute to the Rust project.

Some files include explicit copyright notices and/or license notices.
For full authorship information, see the version control history or
<https://thanks.rust-lang.org>

Except as otherwise noted, Rust is licensed under the Apache License, Version
2.0 <LICENSE-APACHE> or <http://www.apache.org/licenses/LICENSE-2.0> or the MIT
license <LICENSE-MIT> or <http://opensource.org/licenses/MIT>, at your option.

We track licenses for third-party materials in two ways:

* We use [REUSE](https://reuse.software) to track license information for
  in-tree source files - both those authored by the Rust project and those
  authored by third parties. See `REUSE.toml`, and our cached output of the
  `reuse` tool which is committed to `license-metadata.json`.
* We use `cargo` to track license information for out-of-tree dependencies.

These two sources of information are collected by the tool `generate-copyright`
into a file called `COPYRIGHT.html`, which is shipped with each binary release
of Rust. Please refer to that file for detailed information as to the components of
any given Rust release. We also produce a `COPYRIGHT-library.html` file which only
covers the subset of source code used in the Rust Standard Library, as opposed
to the toolchain as a whole.
```

The standard library also holds parts, and crates from outside, with notices of
their own. The Rust project lists them in the file `COPYRIGHT-library.html`,
which comes with every Rust toolchain. In the toolchain that builds viGeo, it
is at `share/doc/rust/COPYRIGHT-library.html` (1.5 MB). It is not copied here.
The page that hands out the program serves it beside the program.

In the program for the browser, the function names show Rust code of `core`,
`alloc` and `std`, and of the crate `wasip1`, which `COPYRIGHT-library.html`
lists (as `wasip1 1.0.0`). One function is from none of those: `__multi3`. It is
from the crate `compiler_builtins`, which `COPYRIGHT-library.html` does not
name. The next part says what was found about that crate.

#### `compiler_builtins` 0.1.160

`compiler_builtins` is the crate with the helper functions that the compiler
calls, such as `__multi3`, which multiplies two 128-bit integers. The
toolchain's `libcompiler_builtins` defines `__multi3` for `wasm32-wasip1`.

- Where its code is: in Rust's own tree at tag `1.100.1`, in the folder
  `library/compiler-builtins/compiler-builtins`. The folder above it,
  `library/compiler-builtins`, holds the files of the repository
  <https://github.com/rust-lang/compiler-builtins>. The version is 0.1.160, in
  the crate's manifest and in `library/Cargo.lock` at the tag.
- Its manifest says
  `license = "MIT AND Apache-2.0 WITH LLVM-exception AND (MIT OR Apache-2.0)"`.
- Its license file: the crate's own folder has none. The file is
  `library/compiler-builtins/LICENSE.txt` (15,078 bytes, 275 lines). It says
  that the crate is available for use under both the MIT license and the
  Apache-2.0 license with the LLVM exception, and it writes this as
  `MIT AND Apache-2.0 WITH LLVM-exception`. So the file does not give a choice
  for the crate: both apply together. The file also says which code is derived
  from LLVM's compiler-rt, and that its bundled `math` module is from the
  `libm` crate, usable under the MIT license.
- The source file that defines `__multi3` is
  `library/compiler-builtins/compiler-builtins/src/int/mul.rs`. The toolchain's
  object for `__multi3` names the symbol `compiler_builtins::int::mul::__multi3`
  and the file `mul.rs`. A search by name in the compiler-builtins repository
  finds `__multi3` in `compiler-builtins/src/int/mul.rs` (and in two files of
  the test crates). The first 40 lines of the file hold no comment, so no
  notice of its own: it opens with a `use` line. The rest of the file was not
  read.
- The same object also holds helper code from the crate's bundled `math`
  module (integer helpers such as `HInt` and `Int`). In Rust's tree at the tag,
  `library/compiler-builtins/libm` is the `libm` crate, version 0.2.16, with
  `license = "MIT"`. Its `LICENSE.txt` is the same text as the one that the
  libm section above gives.

The file `library/compiler-builtins/LICENSE.txt` at tag `1.100.1`, word for
word:

```text
The compiler-builtins crate is available for use under both the MIT license
and the Apache-2.0 license with the LLVM exception (MIT AND Apache-2.0 WITH
LLVM-exception).

The libm crate is available for use under the MIT license.

As a contributor, you agree that your code may be used under any of the
following: the MIT license, the Apache-2.0 license, or the Apache-2.0 license
with the LLVM exception. In other words, original (non-derivative) work is
licensed under MIT OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception. This is
the default license for all other source in this repository.

Text of the relevant licenses is provided below:

------------------------------------------------------------------------------
MIT License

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
------------------------------------------------------------------------------
                                 Apache License
                           Version 2.0, January 2004
                        http://www.apache.org/licenses/

    TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

    1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

    2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

    3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

    4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

    5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

    6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

    7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

    8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

    9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

    END OF TERMS AND CONDITIONS

    APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

    Licensed under the Apache License, Version 2.0 (the "License");
    you may not use this file except in compliance with the License.
    You may obtain a copy of the License at

       http://www.apache.org/licenses/LICENSE-2.0

    Unless required by applicable law or agreed to in writing, software
    distributed under the License is distributed on an "AS IS" BASIS,
    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
    See the License for the specific language governing permissions and
    limitations under the License.


---- LLVM Exceptions to the Apache 2.0 License ----

As an exception, if, as a result of your compiling your source code, portions
of this Software are embedded into an Object form of such source code, you
may redistribute such embedded portions in such Object form without complying
with the conditions of Sections 4(a), 4(b) and 4(d) of the License.

In addition, if you combine or link compiled forms of this Software with
software that is licensed under the GPLv2 ("Combined Software") and if a
court of competent jurisdiction determines that the patent provision (Section
3), the indemnity provision (Section 9) or other Section of the License
conflicts with the conditions of the GPLv2, you may retroactively and
prospectively choose to deem waived or otherwise exclude such Section(s) of
the License, but only in their entirety and only with respect to the Combined
Software.
------------------------------------------------------------------------------

Portions of this software are derived from third-party works licensed under
terms compatible with the above Apache-2.0 WITH LLVM-exception AND MIT
license:

* compiler-builtins is derived from LLVM's compiler-rt (https://llvm.org/).
  Work derived from compiler-rt prior to 2019-01-19 is usable under the MIT
  license, with the following copyright:

      Copyright (c) 2009-2016 by the contributors listed in CREDITS.TXT

  The relevant CREDITS.TXT is located at
  https://github.com/llvm/llvm-project/blob/main/compiler-rt/CREDITS.TXT.

* Work derived from compiler-rt after 2019-01-19 is usable under the
  Apache-2.0 license with the LLVM exception.

* The bundled `math` module is from the libm crate, usable under the MIT
  license. For further details and copyrights, see see libm/LICENSE.txt at
  https://github.com/rust-lang/compiler-builtins.

Additionally, some source files may contain comments with specific copyrights
or licenses.
```

### wasi-libc, in the program for the browser

The program for the browser is built for `wasm32-wasip1`, and Rust links a C
library into it: wasi-libc, in the copy that rustup puts in the toolchain
(`lib/rustlib/wasm32-wasip1/lib/self-contained/libc.a`). What was found in the
program, and how:

- The `producers` section of the wasm file says that its C code was compiled by
  `clang 23.1.0-wasi-sdk`, from llvm-project commit
  `895aa2c896ada719451be2e3673c83da8ddf1141`, and that the file was made by
  `rustc 1.100.1 (20ddd0171 2026-11-25)`.
- The tag `wasi-sdk-34` of <https://github.com/WebAssembly/wasi-sdk> holds that
  llvm-project commit in `src/llvm-project`. The same tag holds wasi-libc
  commit `2e6fb9d8ee0cdf9e431fbcabe8af3115de000a13` in `src/wasi-libc`. The
  texts below are from
  <https://github.com/WebAssembly/wasi-libc> at that commit.
- The debug strings of the toolchain's `libc.a` name their source files under
  `wasisdk://v34.0/src/wasi-libc/`, which agrees with wasi-sdk 34.
- The `name` section of the wasm file names all 978 functions in it. 854 have
  Rust names. The other 124 have C-level names, 123 of them different. 16 of
  those are the file's imports from the host, named
  `__imported_wasi_snapshot_preview1_` and the call. They hold no code.
  `__multi3` is the one from `compiler_builtins` that is named above, and
  `__wasm_call_ctors` is made by the linker. The other names were matched
  against the objects in `libc.a` and in `crt1-command.o`, which gives the
  source file of each one.

Parts of wasi-libc that are in the file:

- wasi-libc's own code: 13 files in `libc-bottom-half/sources/` (for example
  `preopens.c`, `posix.c` and `__wasilibc_real.c`), and the start-up object
  `crt1-command.o`, from `libc-bottom-half/crt/crt1-command.c`, which defines
  `_start`. wasi-libc's `LICENSE` says that wasi-libc as a whole is licensed
  under the Apache License 2.0 with LLVM Exceptions, the Apache License 2.0 and
  the MIT License. viGeo takes the MIT License.
- musl, in `libc-top-half/musl/src/`, 36 files: `string` (9), `thread` (19),
  `env` (2), `errno`, `exit`, `locale` and `conf` (1 each), and `math` (2:
  `log10.c` and `round.c`). The `LICENSE` says that this part is MIT, and
  points to musl's `COPYRIGHT`.
- cloudlibc, in `libc-bottom-half/cloudlibc/src/libc/`, 15 files: six of
  `dirent` (`closedir.c`, `dirfd.c`, `fdclosedir.c`, `fdopendir.c`,
  `opendirat.c` and `readdir.c`), and `fcntl/openat.c`, `stdlib/_Exit.c`,
  `sys/stat/fstatat.c`, `sys/stat/mkdirat.c`, `sys/uio/writev.c`,
  `time/clock_gettime.c`, `unistd/lseek.c`, `unistd/read.c` and
  `unistd/write.c`. The `LICENSE` says that this part is BSD-2-Clause, and
  points to cloudlibc's own `LICENSE` file. Its second clause asks that a copy
  in binary form reproduces the notice in the documentation or other material
  that comes with the copy. This file is that notice for the program.
- dlmalloc, in `dlmalloc/src/dlmalloc.c`: `malloc`, `free`, `realloc`,
  `calloc` and `posix_memalign`, with their helpers. The `LICENSE` says that
  this part is CC0, and points to the notice in `malloc.c`.

Parts of wasi-libc that are not in the file:

- `fts/musl-fts/` (BSD-3-Clause): `libc.a` has an object for it (`fts.c.obj`),
  but no function with an `fts_` name is in the file.
- `emmalloc/` (MIT): `libc.a` has no object from it. The allocator in the file
  is dlmalloc.
- The parts of musl that its `COPYRIGHT` names as having terms of their own,
  apart from the math code: the regular expression code (TRE), the ARM and
  AArch64 `memcpy` and `memset`, the `crypt` code and the smoothsort in
  `qsort.c`. No function from them is in the file.

The math code of musl is the exception. `log10.c` and `round.c` are in the
file, and musl's `COPYRIGHT` says that much of its math code is copyright of
others (Sun Microsystems and the others that it lists), labelled so in comments
in the source files. The first 40 lines of each of the two files were read, at
the same wasi-libc commit:

- `libc-top-half/musl/src/math/log10.c` opens with a comment that names its
  origin and a comment with a copyright line and a permission notice. The
  notice has the same words as the second of the four Sun wordings in the libm
  section above (the one with "Developed at SunSoft"), set in a C comment.
  Lines 1 to 11 of the file follow, word for word. The comment after them,
  lines 12 to 18, describes the method and holds no notice.
- `libc-top-half/musl/src/math/round.c` has no comment with an origin, a
  copyright line or a permission notice. The file has 35 lines. musl's
  `COPYRIGHT`, below, says that the files that have no copyright comments are
  original works that were made for musl.

Lines 1 to 11 of `libc-top-half/musl/src/math/log10.c`:

```text
/* origin: FreeBSD /usr/src/lib/msun/src/e_log10.c */
/*
 * ====================================================
 * Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
 *
 * Developed at SunSoft, a Sun Microsystems, Inc. business.
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */
```

wasi-libc's `LICENSE`, word for word:

```text
wasi-libc as a whole is multi-licensed under the
Apache License v2.0 with LLVM Exceptions, the Apache License v2.0, and
the MIT License. See the LICENSE-APACHE-LLVM, LICENSE-APACHE and LICENSE-MIT
files, respectively, for details.

Portions of this software are derived from third-party works covered by
their own licenses:

dlmalloc/                     - CC0; see the notice in malloc.c for details
emmalloc/                     - MIT; see the notice in emmalloc.c for details
libc-bottom-half/cloudlibc/   - BSD-2-Clause; see the LICENSE file for details
libc-top-half/musl/           - MIT; see the COPYRIGHT file for details
fts/musl-fts/                 - BSD-3-Clause; see the COPYING file for details

wasi-libc's changes to these files are multi-licensed under the
Apache License v2.0 with LLVM Exceptions, the Apache License v2.0,
the MIT License, and the original licenses of the third-party works.
```

The MIT License of wasi-libc, its file `LICENSE-MIT`, word for word. The text
of the other two licenses is not given here, because viGeo takes the MIT
License.

```text
Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

musl's `COPYRIGHT` file, whole (file `libc-top-half/musl/COPYRIGHT`):

```text
musl as a whole is licensed under the following standard MIT license:

----------------------------------------------------------------------
Copyright © 2005-2020 Rich Felker, et al.

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
----------------------------------------------------------------------

Authors/contributors include:

A. Wilcox
Ada Worcester
Alex Dowad
Alex Suykov
Alexander Monakov
Andre McCurdy
Andrew Kelley
Anthony G. Basile
Aric Belsito
Arvid Picciani
Bartosz Brachaczek
Benjamin Peterson
Bobby Bingham
Boris Brezillon
Brent Cook
Chris Spiegel
Clément Vasseur
Daniel Micay
Daniel Sabogal
Daurnimator
David Carlier
David Edelsohn
Denys Vlasenko
Dmitry Ivanov
Dmitry V. Levin
Drew DeVault
Emil Renner Berthing
Fangrui Song
Felix Fietkau
Felix Janda
Gianluca Anzolin
Hauke Mehrtens
He X
Hiltjo Posthuma
Isaac Dunham
Jaydeep Patil
Jens Gustedt
Jeremy Huntwork
Jo-Philipp Wich
Joakim Sindholt
John Spencer
Julien Ramseier
Justin Cormack
Kaarle Ritvanen
Khem Raj
Kylie McClain
Leah Neukirchen
Luca Barbato
Luka Perkov
Lynn Ochs
M Farkas-Dyck (Strake)
Mahesh Bodapati
Markus Wichmann
Masanori Ogino
Michael Clark
Michael Forney
Mikhail Kremnyov
Natanael Copa
Nicholas J. Kain
orc
Pascal Cuoq
Patrick Oppenlander
Petr Hosek
Petr Skocik
Pierre Carrier
Reini Urban
Rich Felker
Richard Pennington
Ryan Fairfax
Samuel Holland
Segev Finer
Shiz
sin
Solar Designer
Stefan Kristiansson
Stefan O'Rear
Szabolcs Nagy
Timo Teräs
Trutz Behn
Will Dietz
William Haddon
William Pitcock

Portions of this software are derived from third-party works licensed
under terms compatible with the above MIT license:

The TRE regular expression implementation (src/regex/reg* and
src/regex/tre*) is Copyright © 2001-2008 Ville Laurikari and licensed
under a 2-clause BSD license (license text in the source files). The
included version has been heavily modified by Rich Felker in 2012, in
the interests of size, simplicity, and namespace cleanliness.

Much of the math library code (src/math/* and src/complex/*) is
Copyright © 1993,2004 Sun Microsystems or
Copyright © 2003-2011 David Schultz or
Copyright © 2003-2009 Steven G. Kargl or
Copyright © 2003-2009 Bruce D. Evans or
Copyright © 2008 Stephen L. Moshier or
Copyright © 2017-2018 Arm Limited
and labelled as such in comments in the individual source files. All
have been licensed under extremely permissive terms.

The ARM memcpy code (src/string/arm/memcpy.S) is Copyright © 2008
The Android Open Source Project and is licensed under a two-clause BSD
license. It was taken from Bionic libc, used on Android.

The AArch64 memcpy and memset code (src/string/aarch64/*) are
Copyright © 1999-2019, Arm Limited.

The implementation of DES for crypt (src/crypt/crypt_des.c) is
Copyright © 1994 David Burren. It is licensed under a BSD license.

The implementation of blowfish crypt (src/crypt/crypt_blowfish.c) was
originally written by Solar Designer and placed into the public
domain. The code also comes with a fallback permissive license for use
in jurisdictions that may not recognize the public domain.

The smoothsort implementation (src/stdlib/qsort.c) is Copyright © 2011
Lynn Ochs and is licensed under an MIT-style license.

The x86_64 port was written by Nicholas J. Kain and is licensed under
the standard MIT terms.

The mips and microblaze ports were originally written by Richard
Pennington for use in the ellcc project. The original code was adapted
by Rich Felker for build system and code conventions during upstream
integration. It is licensed under the standard MIT terms.

The mips64 port was contributed by Imagination Technologies and is
licensed under the standard MIT terms.

The powerpc port was also originally written by Richard Pennington,
and later supplemented and integrated by John Spencer. It is licensed
under the standard MIT terms.

All other files which have no copyright comments are original works
produced specifically for use as part of this library, written either
by Rich Felker, the main author of the library, or by one or more
contibutors listed above. Details on authorship of individual files
can be found in the git version control history of the project. The
omission of copyright and license comments in each file is in the
interest of source tree size.

In addition, permission is hereby granted for all public header files
(include/* and arch/*/bits/*) and crt files intended to be linked into
applications (crt/*, ldso/dlstart.c, and arch/*/crt_arch.h) to omit
the copyright notice and permission notice otherwise required by the
license, and to use these files without any requirement of
attribution. These files include substantial contributions from:

Bobby Bingham
John Spencer
Nicholas J. Kain
Rich Felker
Richard Pennington
Stefan Kristiansson
Szabolcs Nagy

all of whom have explicitly granted such permission.

This file previously contained text expressing a belief that most of
the files covered by the above exception were sufficiently trivial not
to be subject to copyright, resulting in confusion over whether it
negated the permissions granted in the license. In the spirit of
permissive licensing, and of not having licensing issues being an
obstacle to adoption, that text has been removed.
```

cloudlibc's `LICENSE` file, whole (file `libc-bottom-half/cloudlibc/LICENSE`):

```text
Copyright (c) 2015-2017 Nuxi (https://nuxi.nl/) and contributors.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE AUTHOR AND CONTRIBUTORS ``AS IS'' AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
ARE DISCLAIMED.  IN NO EVENT SHALL THE AUTHOR OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
SUCH DAMAGE.
```

The notice of dlmalloc: the first five lines of `dlmalloc/src/malloc.c`, word
for word. The first line opens a comment that goes on after the fifth line.

```text
/*
  This is a version (aka dlmalloc) of malloc/free/realloc written by
  Doug Lea and released to the public domain, as explained at
  http://creativecommons.org/publicdomain/zero/1.0/ Send questions,
  comments, complaints, performance data, etc to dl@cs.oswego.edu
```

### What is not covered

A program built for another system holds other code of that system's. For
Linux with musl (`aarch64-unknown-linux-musl`), that is musl itself and LLVM's
libunwind. A program for macOS loads Apple's system libraries when it runs; they
are not part of the file. viGeo hands out no such program, and this file does
not give the notices of that code.
