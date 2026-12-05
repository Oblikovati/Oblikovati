# Inventor spatial sketch input

The persistence reader uses Corliss 0.1.0 to decode recognized 3D point and
line records in an Inventor part. It returns the sketch name, segment-local
node identities, coordinates in centimetres, and each line's point references.
It refuses incomplete nodes, malformed coordinates, and endpoints that do not
belong to the same sketch.

The reader can project those recognized records into a validated spatial-sketch
model. The caller supplies the document sketch identity; source node numbers
are used only as entity identities within that projected sketch. Coordinates are
converted from Inventor centimetres to the caller's document working scale.
Points and lines retain their source order and shared endpoint references.

The reader does not claim to decode every spatial entity type. Native `.ipt`
part opening now routes OLE compound files through `DocumentPackage::decode`
into `oblikovati_persistence::inventor_part::decode_inventor_part_package`,
projecting 2D planar sketches, closed-loop distance extrusions, and 3D spatial
sketches into a validated schema-3 package while preserving the raw `.ipt`
bytes in `resources["inventor/source"]` and recording unprojected segments,
features, and sketch entities explicitly in `resources["inventor/unsupported"]`
(#4092).

The regression fixture is the generated Inventor part supplied for viewport
entity selection. Tests check its two populated 3D sketches, five points, two
lines, source names, coordinates, endpoint references, malformed inputs,
first-class `DocumentPackage::decode` / save-reopen round-trip, and native
viewport solid-face and 3D-sketch selection with real mouse input and visual
feedback.
