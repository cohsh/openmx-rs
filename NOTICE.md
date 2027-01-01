# Attribution and upstream terms

This is an unofficial, modified Rust translation of the OpenMX CPU code. See [CHANGES.md](CHANGES.md) for the date and scope of the changes. Original notices in the source files continue to apply.

The [OpenMX download page](https://www.openmx-square.org/download.html) and [manual](https://openmx-square.org/openmx_man4.0/s3_related-papers.html) identify GNU GPL version 3 as the license of the software.

The project license for openmx-rs as a whole and its original contributions is [GNU GPL version 3 only](LICENSE) (`GPL-3.0-only`). The individual notices, exceptions and license options for third-party material remain in effect.

## OpenMX

The [OpenMX manual, section 83](https://www.openmx-square.org/openmx_man4.0/s83_others.html) identifies Taisuke Ozaki as the copyright holder of the original version. The package is provided without warranty. The original attribution in the code includes the SIESTA group in XC_EX, XC_PBE and XC_PW92C, and PWSCF in DFTDvdW_init. Inputtools.c carries Copyright (C), 2002-2026, Hiori Kino and refers to the GNU GPL. DFTD3vdW_init identifies DFT-D3 parameter tables and the covalent radii of Pyykkö and Atsumi. The esp utility cites WebElements for van der Waals radii.

The shared operations in [port_krylov.rs](runtime/source/port_krylov.rs) are adapted from `source/Krylov.c` by T. Ozaki (2005). The translation uses the declarations from `source/mimic_sse.h` and the SSE2 intrinsics of the Rust standard library.

The original Total_Energy.c contains these credits and references for dispersion terms.

> DFT-D2 and D3 by Grimme (implemented by Okuno and Ellner)
> S. Grimme, J. Comput. Chem. 27, 1787 (2006).
> S. Grimme, et al., J. Chem. Phys. 132, 154104 (2010).

## Exchange and correlation

OpenMX credits the SIESTA group for the Fortran routines on which `XC_EX`, `XC_PBE` and `XC_PW92C` are based. The [SIESTA 4.0 release](https://www.siesta-project.org/siesta/news/2016/07/01/release-4.0/) contains the related `exchng`, `PBEXC` and `PW92C` routines in `Src/xc.f`, Copyright (C) 1996-2016 The SIESTA group. This file refers to the GPL in the top-level `COPYING` file. The OpenMX implementations date to 2001, before the [SIESTA licensing change](https://www.siesta-project.org/siesta/news/2016/05/13/going-gpl/). The exact earlier source and its terms remain unconfirmed.

## Dispersion and atomic radii

The DFT-D3 tables in [DFTD3vdW_init.rs](runtime/source/program/DFTD3vdW_init.rs) follow OpenMX. The C6 data and pair radii match `pars.f` and `setr0ab` in the [original DFT-D3 distribution, version 3.2 revision 0](https://www.chemie.uni-bonn.de/grimme/de/software/dft-d3/get_dft-d3). Its `dftd3.f` bears the following notice and identifies GPL version 1 or later.

> Copyright (C) 2009 - 2011 Stefan Grimme, University of Muenster, Germany

The DFT-D2 implementation in [DFTDvdW_init.rs](runtime/source/program/DFTDvdW_init.rs) follows OpenMX's attribution to PWscf. The first 54 coefficient and radius pairs also appear in `Modules/mm_dispersion.f90` in [Quantum ESPRESSO 5.0](https://archive.debian.org/debian/pool/main/e/espresso/). That module credits D. Forrer and M. Pavone (2009). The distribution README specifies GPL version 2 or later. The comparison identifies matching data only.

The [ESP utility](runtime/analysis/esp.rs) retains the van der Waals radii from OpenMX. Source: WebElements [https://www.webelements.com/](https://www.webelements.com/). The version of the WebElements table and its redistribution terms remain unconfirmed.

## Coulomb interactions

Siheon Ryee is credited for Coulomb_Interaction.c. Two further credits in that file apply to the implementations in runtime/source/program/Coulomb_Interaction.rs. The upstream comments at lines 553–555 and 964–965 read as follows.

> Bessel_h and Bessel_j are based on the
> subroutine of Elk code created by F. Bultmark,
> F. Cricchio, L. Nordstrom and J. K. Dewhurst.

> Wigner3-j symbol calculator using Racah formula.
> Algorithm is based on the python code by David Terr.

The descriptions of `Bessel_j` and `Bessel_h` in OpenMX match those of `src/zbessela.f90` and `src/zbesselb.f90`, respectively, in [archived Elk releases](https://archive.debian.org/debian/pool/main/e/elkcode/) 2.3.22, 4.0.15, 5.4.24 and 6.3.2. Both Elk files carry the following attribution.

> Copyright (C) 2008 F. Bultmark, F. Cricchio, L. Nordstrom and J. K. Dewhurst.

The Elk files refer to the GNU GPL and the distribution's `COPYING` file. The accompanying README specifies GPL version 3 or later. The exact historical release used by OpenMX is unidentified. The Wigner 3j credit above records the source identified by OpenMX. The specific Python implementation remains unidentified.

## Additional upstream contributions

The following credits refer to the upstream sources in SOURCES.tsv. They supplement notices retained in the files. They do not imply that the original contributors have reviewed or endorsed this translation.

- The transport sources credit Y. Xiao for revisions to noncollinear NEGF. The original DFT.c credits T. B. Prayitno and F. Ishii for work on the generalized Bloch theorem, M. Fukuda for FLPQ additions and YTL for optical calculations.
- Poisson_ESM.c and truncation.c credit AdvanceSoft. The transport and molecular dynamics routines also acknowledge changes by mari and T. Ohwaki. Input_std.c credits MIZUHO for NPT-MD changes.
- The exact exchange headers exx_vector.h and exx_log.h credit M. Toyoda. The history in jx_tools.h credits Taisuke Ozaki, Fumiyuki Ishii and Asako Terasawa for changes. polB.c and related utilities credit N. Yamaguchi and F. Ishii. The read_scfout interface acknowledges additions by N. Yamaguchi.
- The exchange-correlation code acknowledges S. Ryee for LDA+U changes. The force and overlap code credits A. Ito and A.M. Ito (AITUNE). The API examples credit T. Ozaki. The PrintMemory.c release notice credits H. Kino.

## The s3j routine

The s3j routine in Gaunt.c is credited to Riccardo Gusmeroli and was adopted by T. Ozaki on 13 September 2002. The upstream file gives the original source as <http://www.ph.surrey.ac.uk/~phs3ps/cleb.html>. The following original notice applies to its translation in runtime/source/src/Gaunt.rs.

> This program is free software; you can redistribute it and/or
> modify it under the terms of the GNU General Public License
> as published by the Free Software Foundation; either version 2
> of the License, or (at your option) any later version.
> This program is distributed in the hope that it will be useful,
> but WITHOUT ANY WARRANTY; without even the implied warranty of
> MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
> GNU General Public License for more details.
> You should have received a copy of the GNU General Public License
> along with this program; if not, write to the Free Software
> Foundation, Inc., 59 Temple Place - Suite 330, Boston, MA  02111-1307, USA.

## Source inspection utility

The [OpenMX 4.0 manual](https://www.openmx-square.org/openmx_man4.0/s83_others.html) specifies GPLv3 for the program package. Its CPU archive includes `source/filA3.py`. [The Rust translation](runtime/scripts_build/filA3.py.rs) implements the source checker used by both `filA3_py` and `run_dat`. The original script carries the following notice without a separate license statement in its header.

> Copyright(C) 2006
> Hiori Kino
> All rights reserved.

## ELPA

The ELPA consortium and the authors named in the original files retain their respective rights. The [ELPA licensing page](https://elpa.mpcdf.mpg.de/LICENSING.html) identifies GNU LGPL version 3. The [LGPLv3 text](LICENSES/LGPL-3.0.txt) and [GPLv3 text](LICENSE) accompany this source draft.

The [OpenMX ELPA1 module](runtime/source/elpa1.rs) identifies version 1.1.2, dated 21 February 2011. The same version appears in `src/elpa1.f90` in the [ELPA 2011.12.002 distribution](https://elpa.mpcdf.mpg.de/software/tarball-archive/Releases/2011.12.002/). That source and `COPYING/COPYING` specify GNU LGPL version 3. OpenMX modified the module and placed `get_elpa_row_col_comms`, `solve_evp_real` and `solve_evp_complex` in separate files. The Rust port follows that arrangement. The ELPA consortium asks developers to contribute changes back and retain the LGPL for derivatives.

The separate OpenMX sources under `source/elpa-2018.05.001` carry their own notices. See the [ELPA 2018.05.001 distribution](https://elpa.mpcdf.mpg.de/software/tarball-archive/Releases/2018.05.001/) for the corresponding upstream terms.

Two source modules, mod_redist_band_real.F90 and mod_redist_band_complex.F90, share the following notice in the bundled elpa-2018.05.001 directory. It applies to their translation in runtime/source/elpa2018/redist_band.rs in addition to the notice already present there.

> !   This file is part of ELPA.
> !
> !    The ELPA library was originally created by the ELPA consortium,
> !    consisting of the following organizations:
> !
> !    - Max Planck Computing and Data Facility (MPCDF), fomerly known as
> !      Rechenzentrum Garching der Max-Planck-Gesellschaft (RZG),
> !    - Bergische Universität Wuppertal, Lehrstuhl für angewandte
> !      Informatik,
> !    - Technische Universität München, Lehrstuhl für Informatik mit
> !      Schwerpunkt Wissenschaftliches Rechnen ,
> !    - Fritz-Haber-Institut, Berlin, Abt. Theorie,
> !    - Max-Plack-Institut für Mathematik in den Naturwissenschaften,
> !      Leipzig, Abt. Komplexe Strukutren in Biologie und Kognition,
> !      and
> !    - IBM Deutschland GmbH
> !
> !    This particular source code file contains additions, changes and
> !    enhancements authored by Intel Corporation which is not part of
> !    the ELPA consortium.
> !
> !    More information can be found here:
> !    http://elpa.mpcdf.mpg.de/
> !
> !    ELPA is free software: you can redistribute it and/or modify
> !    it under the terms of the version 3 of the license of the
> !    GNU Lesser General Public License as published by the Free
> !    Software Foundation.
> !
> !    ELPA is distributed in the hope that it will be useful,
> !    but WITHOUT ANY WARRANTY; without even the implied warranty of
> !    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
> !    GNU Lesser General Public License for more details.
> !
> !    You should have received a copy of the GNU Lesser General Public License
> !    along with ELPA.  If not, see <http://www.gnu.org/licenses/>
> !
> !    ELPA reflects a substantial effort on the part of the original
> !    ELPA consortium, and we ask you to respect the spirit of the
> !    license that we chose: i.e., please contribute any changes you
> !    may have back to the original ELPA library distribution, and keep
> !    any derivatives of ELPA under the same license that we chose for
> !    the original distribution, the GNU Lesser General Public License.
> !
> !
> ! ELPA1 -- Faster replacements for ScaLAPACK symmetric eigenvalue routines
> !
> ! Copyright of the original code rests with the authors inside the ELPA
> ! consortium. The copyright of any additional modifications shall rest
> ! with their original authors, but shall adhere to the licensing terms
> ! distributed along with the original code in the file "COPYING".
> 
> 
> 
> ! ELPA2 -- 2-stage solver for ELPA
> !
> ! Copyright of the original code rests with the authors inside the ELPA
> ! consortium. The copyright of any additional modifications shall rest
> ! with their original authors, but shall adhere to the licensing terms
> ! distributed along with the original code in the file "COPYING".

## Python loaders

The BoltzTraP2-derived loaders in runtime/python/work retain their author notices and GPL version 3 or later terms. The interface to an external Python interpreter does not include an interpreter distribution.

## External components

MPI, FFTW, ScaLAPACK, LAPACK, BLAS, compiler runtimes and optional external bindings are not bundled. The external input datasets, complete compiler releases, dependency source trees and generated binaries are not included.

## Source conversion

The [OpenMX conversion rules](tools/source_graph/README.md) include material translated or adapted from the original CPU sources. In particular, the stress reconstruction uses Stress.c, the standalone tools restore the final branch of find_Emin_withS.c, and the declaration checks use lapack_prototypes.h and openmx_common.h. These examples illustrate the relationship to the upstream sources in [SOURCES.tsv](SOURCES.tsv). Other rules also follow the upstream declarations, control flow and numeric constants. Original attribution continues to apply.

The [C2Rust patch](tools/source_graph/generator_toolchain/c2rust-0.22.1.patch) includes portions of c2rust and c2rust-transpile 0.22.1. Retain the [copyright notice and BSD three-clause terms](LICENSES/C2Rust-BSD-3-Clause.txt) with those portions. The patch modifies the compiler package selection, renaming, syntax tree reporting, translation and scope handling. [Tool preparation](tools/source_graph/generator_toolchain/README.md) identifies the source archives and the changes.

The separate parser crate includes source and a dependency lock file. Its dependencies are obtained separately. Their own terms apply. The terms of the C2Rust excerpts do not establish the license of other contributions.
