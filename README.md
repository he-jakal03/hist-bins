# hist-bins

Reads a column of numbers and prints a text histogram. Input is whitespace or
comma separated, `#` starts a comment, and every bin is half-open
`[low, high)` so each sample lands in exactly one bucket.

## Quick start

```
cargo run --quiet -- samples/ttl.txt --bins 4
```

## Flags

| Flag | Default | Meaning |
| --- | --- | --- |
| `--bins N` | `10` | Bucket count, `1..=200`. |
| `--width W` | even split | Fixed bucket width, must be positive. |
| `--bar-width N` | `40` | Character width of the longest bar. |
| `-h`, `--help` | | Print usage and exit. |

## Exit codes

| Code | Reason |
| --- | --- |
| `0` | Chart printed. |
| `1` | File could not be read, or a token was not a number. |
| `2` | Unknown flag, missing value, or out-of-range bin count. |

## Sample input

```
# TTL values pulled from a zone file
300 3600 3600 600
900
3600 120
```

## Sample output

```
$ cargo run --quiet -- samples/ttl.txt --bins 4
  120.00 ..  990.00 | ######################################## 4
  990.00 .. 1860.00 |                                         0
 1860.00 .. 2730.00 |                                         0
 2730.00 .. 3600.00 | ############################## 3
samples: 7  min: 120  max: 3600
```

## How bins are chosen

Without `--width`, the span `max - min` is divided by the bin count. When all
samples are equal the span collapses and a unit width is used, so the single
occupied bucket still shows up in the chart. Values on the upper edge of the
last bin are counted there rather than dropped.

## Development

```
cargo test
cargo clippy --all-targets
```

Licensed under MIT; see `LICENSE`.
