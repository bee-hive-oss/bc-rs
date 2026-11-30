# Origin of `tests/gnu_bc_testsuite`

The files in `tests/gnu_bc_testsuite/` are the official GNU bc 1.08.2 Test/ scripts
from GNU bc 1.08.2, copied from the official tarball and not
modified.

- Upstream package: GNU bc
- Version: 1.08.2
- Released: 25 May 2025
- Official download directory: <https://ftp.gnu.org/gnu/bc/>
- Tarball: <https://ftp.gnu.org/gnu/bc/bc-1.08.2.tar.gz>
- SHA-256: `ae470fec429775653e042015edc928d07c8c3b2fc59765172a330d3d87785f86`
- License of the imported tests: GNU GPL version 3, same as the upstream
  package (see the upstream COPYING in the tarball).

NEWS has no calendar day for 1.08.2; the date is the official tarball timestamp on ftp.gnu.org (25 May 2025, 11:34 CDT / America/Chicago).
The SHA-256 was computed from the official tarball downloaded from
ftp.gnu.org. `tests/run_gnu_testsuite.sh` runs this suite against this
project's `bc` binary. It does not modify the imported files.

Thin informal suite: about 18 .b/.bc scripts plus signum. timetest is vendored but the default runner skips it because upstream says it takes at least 10 minutes. There is no automake TESTS / make check target. Starter cases add extra arithmetic coverage.
