---
name: nepdate
description: Answer questions about Bikram Sambat (BS, the Nepali calendar) dates with the `nepdate` command-line tool. Use for converting BS to AD or AD to BS, today's Nepali date, tithi, Nepal public holidays and festivals, month calendars, fiscal years, date arithmetic, formatting or parsing Nepali dates, and .ics holiday files. Trigger on "Nepali date", "BS date", "Bikram Sambat", "miti", "patro", "tithi", "Nepal holiday", "Dashain", "Tihar", "fiscal year 2081/82".
---

# nepdate

`nepdate` answers from the NepDate calendar data, offline. Never compute BS dates yourself: the
month lengths come from a table, not a formula. Always pass `--json` and read the fields; the
shapes are in `docs/json.md` of the nepdate-cli repository.

## Which command

| Question | Command |
|---|---|
| What is today's Nepali date? | `nepdate today --json` |
| What AD date is BS 2081-04-15? | `nepdate to-ad 2081-04-15 --json` |
| What BS date is AD 2024-07-30? | `nepdate to-bs 2024-07-30 --json` |
| Tithi, holiday, events of a day | `nepdate info 2081-04-15 --json` (see `patro`) |
| Holidays in a year or month | `nepdate holidays --year 2081 --json`, `--month 2081-06` |
| When is the next holiday? | `nepdate next -c 3 --json` (`days_away`) |
| When is a festival (e.g. Dashain)? | `nepdate events --year 2081 --json`, then search `events[].en` |
| A month calendar | `nepdate cal 2081 4 --json` |
| Days between two dates | `nepdate diff 2081-01-01 2081-12-30 --json` |
| A date plus 45 days or 2 months | `nepdate add 2081-04-15 +45d --json`, `+2m` |
| Fiscal year of a date | `nepdate fy --date 2082-02-10 --json` |
| Write a date in Nepali | `nepdate format 2081-04-15 'd MMMM yyyy' --lang ne --json` |
| Is this text a valid BS date? | `nepdate parse '15 Shrawan 2081' --lenient --json` |
| Many dates at once | one per line on stdin: `nepdate to-ad --ndjson < dates.txt` |

## Rules

- Dates are BS unless the command says AD. Write them `YYYY-MM-DD`.
- Range: BS 1901-01-01 to 2199-12-30. Patro data (tithi, holidays, events): BS 2077-01-01 to
  2084-08-20. Outside it `patro.covered` is false and holiday commands exit 3 with
  `no_patro_data`. Say the data does not cover the date; do not guess.
- "Today" is the date in Asia/Kathmandu; `--tz <IANA zone>` for another place.
- Exit 0 success, 1 invalid date, 2 usage error, 3 no patro data. Errors are JSON on stderr with a
  `code`; tell the user what was wrong with their date from `message`.
- Names come in `en` and `ne`; answer in the user's language.
- Tithi names may end in `*` or ` (K)`. Show them as they are.

## MCP

If the client supports MCP, `nepdate mcp` serves the same answers as tools (`today`,
`date_info`, `bs_to_ad`, `ad_to_bs`, `format_date`, `parse_date`, `calendar_month`, `holidays`,
`events`, `next_holidays`, `add_to_date`, `date_diff`, `fiscal_year`).
