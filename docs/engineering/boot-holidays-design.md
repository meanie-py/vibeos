# Holiday boot logos

On some days of the year the boot logo dresses up. Christmas comes first; New Year, Valentine's Day,
Lunar New Year or a local holiday later is one table entry and one picture, with no change to the
drawing code. The user approved this on 2026-12-27.

**State: built** (`sdk/lib/rust/inbv-rust/src/holiday.rs`) for the boot logo, with the fixed date rule and Christmas. The
other date rules and the reminder in `check` come with the first holiday that needs them.

**Who sees it:** an installed system starts the boot entry "ReactOS", which has no `/SOS` and shows the logo.
"ReactOS (Debug)" and the live CD have `/SOS` and show the text. Setup writes the entries
(`CreateFreeLoaderReactOSEntries`); existing installations keep theirs. `install-smoke` checks both entries.

## The table

In `inbv-rust`, the module `holiday.rs`: plain Rust without `unsafe`. `holiday-difftest` runs its tests on the host.

```rust
pub struct Holiday {
    pub id: u32,            // never reused; 100 = Christmas. The registry value names it
    pub name: &'static str,
    pub when: When,
    pub place: Place,
    pub logo: u32,          // bitmap resource
}
pub fn today(date: Option<Date>, langid: u16, setting: u32) -> Option<&'static Holiday>;
```

`DisplayBootBitmap` calls `today` once and loads `logo` in place of `IDB_LOGO_DEFAULT`. No entry, or a
picture that doesn't load: the normal logo.

## When

| Rule | Example | Now |
|---|---|---|
| `Span { from: (month, day), to: (month, day) }`, both days included, may cross the year's end | Christmas 20–31 Dec (ReactOS's dates); New Year 31 Dec – 1 Jan; 14 Feb | built |
| `NthWeekday { month, weekday, nth }`, `nth` = -1 for the last | Thanksgiving | later |
| `Easter { from, to }`, days relative to Easter Sunday, western or orthodox | Easter, Carnival | later |
| `Dates(&[(year, month, day, days)])` | Lunar New Year, Diwali, Eid | later |

A `Dates` table ends some year; after that the holiday no longer shows. `check` prints a reminder line
from two years before, never an error, because nothing may turn red just by the date. A `Span` that starts on 29 February starts on 1 March in other years.

## Where

`Place` is `Everywhere`, `Languages(&[u16])` (primary language IDs) or `Locales(&[u16])` (full ones).
Known when the logo is drawn, before `CmInitSystem1`:

- `Control\Nls\Language` `Default` and `InstallLanguage`: already read into `CmDefaultLanguageId` and
  `CmInstallUILanguageId` by `CmGetSystemControlValues` in phase 0. The rule uses `Default`, as
  `PsDefaultSystemLocaleId`.
- Not the region a user picked: it is in the user's hive, and no user is loaded.

A language is not a country: `Locales` tells Austria from Germany, but not where the computer is. So a
holiday that would be wrong for part of a language's speakers needs `Locales`.

**Two on one day:** `Locales` before `Languages` before `Everywhere`; then the shorter span; then the
table's order. With New Year in the table, 31 December is New Year's, not Christmas's.

## The date

`KeBootTime` isn't set yet, so the date comes from `HalQueryRealTimeClock`. On x86 that clock holds local
time and the date is right. On arm64 it holds UTC and the time zone isn't loaded yet, so near midnight
the logo can be a day early or late. That is accepted; `ActiveTimeBias` is in the control vector and
could be loaded if somebody minds. No clock, an invalid date or a year before 2026: the normal logo.

## The switch

`HKLM\SYSTEM\CurrentControlSet\Control\Session Manager`, `BootHoliday` (REG_DWORD), read through the
same control vector:

| Value | Logo |
|---|---|
| missing or 1 | by date |
| 0 | always the normal one |
| a holiday's `id` | always that one, for tests and for fun |

An unknown number behaves like 1. README.md has a line on this: somebody will want the hat in July.

## Pictures

- 190×224, 4 bits per pixel, like `logo.bmp`, so nothing on the screen moves.
- All boot pictures share the logo's 16 colours, and the fade-in works on them. **Colours 2 and 11 belong
  to the holiday**; the other 14 stay as in `logo.bmp`. For that, `logo`, `copyright`, `progress`, `line`
  and `shutdown.bmp` use 1 for 2 and 10 for 11, which are almost the same shades.
  Everyone sees these pictures all year, so compare them by eye before and after, the fade-in too.
- Christmas is our own logo with a red hat on the star: `logo_christmas.bmp`. It keeps the Twemoji credit
  in `bootanim.rc` (CC-BY 4.0, changed); the hat is drawn for VibeOS.
- ReactOS's `logo_xmas.bmp` is not used: it shows ReactOS's emblem and name.

## Tests

- **Host:** first and last day of each span and the days beside them, a span across the year's end, 29
  February, no date, overlap, place, and each value of the switch.
- **Boot:** QEMU's `-rtc base=` sets the day. A picture on 25 December, one on an ordinary day, one with
  the switch at 0. The smoke markers and the boot time stay as they are.
- No smoke or payload test may compare the boot picture with a stored one, because gates run on holidays
  too. By a search on 2026-12-27 none does: `test_smoke.py` and `test_install.py` compare pictures of
  the same run.

## Later, not planned in detail

The shutdown picture (`DisplayShutdownBitmap` draws the same logo), the logon screen and the wallpaper.
There a user is known or can be, so the region and the time zone are too.
