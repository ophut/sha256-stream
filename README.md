# sha256-stream

Streaming SHA-256 for the command line. Input is read in fixed-size
chunks, so hashing a large disk image costs the same few kilobytes of
memory as hashing a short text file.

## Quick start

cargo build --release
printf 'hello' | ./target/release/sha256-stream

2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824  -

Hash a file instead, with a 1 KiB read size:

printf 'hello world' > notes.txt
./target/release/sha256-stream --chunk 1024 notes.txt

b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9  notes.txt

## Options

| Flag | Meaning | Default |
| --- | --- | --- |
| `--chunk BYTES` | bytes requested per read, 1 to 16777216 | `65536` |
| `-h`, `--help` | print usage and exit 0 | |
| `FILE ...` | files to hash; `-` reads standard input | stdin |

## Chunk sizing

The default of 65536 bytes keeps syscall counts low on ordinary files.
Smaller chunks are handy when you want to watch progress on a slow pipe;
larger ones reduce overhead further. The value is clamped to the range
shown above before the first read, so a bad number cannot break a run.

## Output format

Each result is one line: the lowercase hex digest, two spaces, then the
name that was hashed.

printf 'hello' | ./target/release/sha256-stream
2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824  -

Exit codes: `0` when every input hashed, `1` when a file could not be
read, `2` for a bad flag or chunk size.

## How it works

`src/sha256.rs` holds the compression function and message schedule.
`src/lib.rs` wraps it in `hash_reader`, which pulls at most `chunk` bytes
per read and feeds them to the hasher. Padding and the length prefix are
applied in `finalize`, so no full copy of the input is ever made.

## Development and tests

git clone https://github.com/ophut/sha256-stream
cd sha256-stream
cargo test
cargo build --release

Unit tests sit next to the code they cover and check the empty input,
the `abc` vector, a two-block vector, and that chunk sizes never change
the digest.

## Limits

Single-threaded, no HMAC or keyed mode, and not constant time. Use it
for checksums and file integrity, not for password storage.
