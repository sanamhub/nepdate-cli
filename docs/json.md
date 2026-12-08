# JSON output, schema 1

What `--json` and `--ndjson` print, and what `nepdate mcp` returns as `structuredContent`. This
is a public interface: within schema 1 a field may be added, never renamed, removed or given
another type. A breaking change starts schema 2 and a new major version of the tool.

Rules for every shape:

- Every top-level object, and every NDJSON line, has `"schema": 1`.
- Dates are ISO strings. `bs` is a BS date `YYYY-MM-DD`, the same string as the library's serde
  form; `ad` is a Gregorian date `YYYY-MM-DD`.
- A name is an object with both languages: `{"en": "Shrawan", "ne": "साउन"}`.
- `--json` is pretty-printed; `--ndjson` writes one compact object per line.
- Field order is as listed, but a reader must not depend on it.

## Errors

On stderr for a command that fails, and in place of a result in bulk output and in MCP results
with `isError: true`.

```json
{"schema":1,"error":{"code":"invalid_day","message":"invalid day 33: month has 32 days","input":"2081-04-33"}}
```

| `code` | Exit | Meaning |
|---|---|---|
| `out_of_range` | 1 | Outside BS 1901-01-01 to 2199-12-30 (or the AD equivalent) |
| `invalid_month` | 1 | Month not 1 to 12 |
| `invalid_day` | 1 | Day not in the month |
| `invalid_gregorian` | 1 | Not a real AD date |
| `parse_invalid_character` | 1 | A character the parser does not accept |
| `parse_wrong_group_count` | 1 | Not three groups (year, month, day) |
| `parse_number_too_long` | 1 | A group longer than four digits |
| `parse_ambiguous` | 1 | Lenient parser could not decide the order, or a two-digit year |
| `parse_unrecognized` | 1 | Lenient parser found no date |
| `parse_error`, `invalid_date` | 1 | A library error newer than this tool |
| `usage` | 2 | Bad argument (MCP tools and a few checks clap cannot make) |
| `no_patro_data` | 3 | The range has no tithi, holiday or event data |
| `io` | 1 | Reading input or writing output failed |

`input` is present when the error is about one input. `message` is for people and may change.

## `to-ad`, `to-bs`

One object for one argument with `--json`; an array of objects (and error objects) for several
arguments or stdin; one line per input with `--ndjson`.

| Field | Type | |
|---|---|---|
| `input` | string | The input exactly as given |
| `bs` | date | |
| `ad` | date | |
| `weekday` | name | |

## `parse`, `validate`

Same container rules as `to-ad`. `validate --json` prints the same objects; its exit code says
whether all were valid.

| Field | Type | |
|---|---|---|
| `input` | string | |
| `valid` | bool | Always `true`; an invalid input is an error object |
| `bs` | date | Canonical form |
| `ad` | date | |

## `today`, `info`

| Field | Type | |
|---|---|---|
| `bs`, `ad` | date | |
| `year`, `month`, `day` | integer | BS parts, month 1 to 12 |
| `month_name` | name | |
| `weekday` | name | |
| `long` | `{"en","ne"}` strings | Spec long form with weekday: `Tuesday, Shrawan 15, 2081` |
| `day_of_year` | integer | 1-based |
| `month_length`, `year_length` | integer | Days |
| `fiscal_year` | string | `2081/82` |
| `quarter` | integer | 1 to 4, fiscal quarter |
| `patro` | object | See below |

`patro`:

| Field | Type | |
|---|---|---|
| `covered` | bool | False outside the patro data; then the rest is empty |
| `tithi` | name or null | Shown exactly as in the data, including a trailing `*` or ` (K)` |
| `public_holiday` | bool | |
| `events` | name array | In display order |

## `holidays`, `events`, `next`

`--json`: one object. `--ndjson`: one line per day, each a day object with `schema`.

| Field | Type | |
|---|---|---|
| `from`, `to` | date | The range searched, clipped to the patro data |
| `days` | array | Day objects |

Day object: `bs`, `ad`, `weekday`, `public_holiday`, `tithi`, `events` as above, and for `next`
only, `days_away` (integer, 0 is the start date).

## `cal`

| Field | Type | |
|---|---|---|
| `months` | array | One month, or twelve with `--year` |

Month: `year`, `month`, `name`, `from`, `to`, `from_ad`, `to_ad`, `day_count`, `first_weekday`
(0 = Sunday) and `days`, an array of `{day, ad, weekday, public_holiday, tithi, events}` where
`weekday` is 0 to 6 from Sunday.

## `add`

| Field | Type | |
|---|---|---|
| `from` | date | |
| `amount` | string | Normalized: `+2m`, `-14d`, `+1y` |
| `bs`, `ad` | date | The result |
| `weekday` | name | |

## `diff`

The library's `DateDiff` from `from` to `to`.

| Field | Type | |
|---|---|---|
| `from`, `to` | date | |
| `total_days` | integer | `to - from`, signed |
| `negative` | bool | `to` is before `from` |
| `years`, `months`, `days` | integer | The absolute span, months counted with clamping |

## `fy`

| Field | Type | |
|---|---|---|
| `fiscal_year` | string | `2081/82` |
| `label` | `{"en","ne"}` strings | |
| `start_year` | integer | |
| `from`, `to`, `from_ad`, `to_ad` | date | |
| `day_count` | integer | |
| `quarters` | array | `{quarter, from, to, from_ad, to_ad, day_count}` |

## `format`

| Field | Type | |
|---|---|---|
| `bs` | date | |
| `pattern` | string or null | Null for `--short` and `--long` |
| `lang` | string | `en` or `ne` |
| `text` | string | |

## MCP

`bs_to_ad` and `ad_to_bs` return `{"schema": 1, "results": [...]}`, one conversion or error
object per input in order. Every other tool returns the same object as the matching command
with `--json`.
