// SPDX-License-Identifier: GPL-2.0-only
//! The text of a small mesh file for the surface fixtures.

pub(crate) const SAMPLE_ASCII_STL: &str = "\
solid tetra
  facet normal 0 0 -1
    outer loop
      vertex 0 0 0
      vertex 0 4 0
      vertex 4 0 0
    endloop
  endfacet
  facet normal 0 -1 0
    outer loop
      vertex 0 0 0
      vertex 4 0 0
      vertex 0 0 4
    endloop
  endfacet
  facet normal 1 1 1
    outer loop
      vertex 4 0 0
      vertex 0 4 0
      vertex 0 0 4
    endloop
  endfacet
  facet normal -1 0 0
    outer loop
      vertex 0 4 0
      vertex 0 0 0
      vertex 0 0 4
    endloop
  endfacet
endsolid tetra
";
