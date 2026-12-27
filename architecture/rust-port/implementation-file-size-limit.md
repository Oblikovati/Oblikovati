# Size limit of a document file

The reader accepts a document of up to 256 MiB (#4460). Before, the limit was 64 MiB, and a part
with about 1000 bodies had a larger file. The constant is `MAX_INPUT_BYTES` in
`crates/storage/src/yaml_graph/mod.rs`.

The web build keeps 64 MiB. It has 1 GiB of memory for the file, the parsed graph, and the decoded
data together.

## Evidence

`crates/storage/src/yaml_graph/tests.rs` opens a file of 65 MiB and refuses a file above the
limit.

## Limits

- `save` does not compare the size with the limit. A larger file can be saved and not opened.
- The limit of 5 000 000 nodes does not change. A file with many small values can get to it first.
