# tzoff-cli

Print the UTC offset for a named time zone at one exact instant.

```console
$ tzoff Europe/Berlin --at 2024-03-31T01:30Z
Europe/Berlin  +02:00  CEST  2024-03-31T03:30:00+02:00
```

The output has four fields: zone name, offset, abbreviation, and local civil time. The input instant is always UTC and must end in `Z`.

## Quick start

Build with the Rust toolchain:

```console
cargo build --release
./target/release/tzoff Europe/Berlin --at 2024-03-31T01:30Z
```

List the zones compiled into the binary:

```console
$ tzoff --list
Europe/Berlin
America/New_York
Asia/Tokyo
Australia/Sydney
UTC
```

## Usage

```
tzoff <zone> --at <YYYY-MM-DDTHH:MM[:SS]Z>
tzoff --list
```

`--at` is required unless `--list` is used. Seconds are optional. Invalid dates, unknown zones, and missing arguments exit with status 2 and print the usage line.

Examples:

```console
$ tzoff America/New_York --at 2024-07-01T12:00Z
America/New_York  -04:00  EDT  2024-07-01T08:00:00-04:00
$ tzoff Asia/Tokyo --at 2024-07-01T12:00Z
Asia/Tokyo  +09:00  JST  2024-07-01T21:00:00+09:00
$ tzoff Australia/Sydney --at 2024-01-15T00:00Z
Australia/Sydney  +11:00  AEDT  2024-01-15T11:00:00+11:00
```

## Supported zones

| Zone | Standard | Summer |
| --- | --- | --- |
| Europe/Berlin | CET +01:00 | CEST +02:00 |
| America/New_York | EST -05:00 | EDT -04:00 |
| Asia/Tokyo | JST +09:00 | none |
| Australia/Sydney | AEST +10:00 | AEDT +11:00 |
| UTC | UTC +00:00 | none |

Zone rules are compiled in. There is no system tzdata lookup and no network access.

## How it works

`src/time.rs` parses the UTC instant into Unix seconds, converts days to civil dates, and formats fixed offsets. `src/zones.rs` holds compact rules for the five supported zones. Each rule names a month, weekday, occurrence, and UTC hour; the code resolves the transition instant for the requested year.

Northern zones use a start/end pair inside the same year. Southern zones use a start later than the end, so January dates fall inside the previous season's window. The offset lookup is pure and does not mutate state.

## Output format

```
<zone>  <offset>  <abbreviation>  <local-time>
```

Two spaces separate fields. The local time always includes seconds and a numeric offset. `--at` accepts minutes or seconds; seconds default to zero.

## Build and test

```console
cargo test
cargo clippy --all-targets
```

Unit tests live inline in `src/time.rs` and `src/zones.rs`. They cover parsing, weekday math, the Berlin spring transition, New York summer time, Sydney's southern DST window, and Tokyo's fixed offset.

## Limits

- Only the five zones listed above are known.
- Historical rules before 1970 are not modelled.
- Future political changes to time zones are not tracked.
- The parser accepts UTC instants only, not local times or offsets other than `Z`.
