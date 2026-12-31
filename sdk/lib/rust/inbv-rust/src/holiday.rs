//! Which holiday the boot logo dresses up for. Plain rules over a date, a system locale and the
//! `BootHoliday` setting, with no kernel calls, so `holiday-difftest` runs the tests on the host.
//!
//! A new holiday is one entry in [`HOLIDAYS`] and one bitmap. The design, with the rules for
//! moving dates that aren't built yet, is in `docs/engineering/boot-holidays-design.md`.

/// Always the normal logo.
pub const SETTING_OFF: u32 = 0;
/// The date decides. Also what a missing or unknown value means.
pub const SETTING_BY_DATE: u32 = 1;

/// Before this year the clock is taken as not set.
const FIRST_YEAR: u16 = 2026;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

impl Date {
    /// `None` for a date that doesn't exist or lies before [`FIRST_YEAR`].
    pub fn new(year: u16, month: u16, day: u16) -> Option<Date> {
        if year < FIRST_YEAR || day == 0 || day > days_in(month, is_leap(year)) {
            return None;
        }
        Some(Date {
            year,
            month: month as u8,
            day: day as u8,
        })
    }
}

fn is_leap(year: u16) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// 0 for a month that doesn't exist.
fn days_in(month: u16, leap: bool) -> u16 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + u16::from(leap),
        _ => 0,
    }
}

/// The day's number in a leap year, so 29 February has its own and all others keep theirs.
fn day_number(month: u8, day: u8) -> u16 {
    (1..u16::from(month)).map(|m| days_in(m, true)).sum::<u16>() + u16::from(day)
}

pub enum When {
    /// From and to as (month, day), both included. It may cross the year's end.
    Span { from: (u8, u8), to: (u8, u8) },
}

impl When {
    fn includes(&self, date: Date) -> bool {
        let When::Span { from, to } = *self;
        let (from, to) = (day_number(from.0, from.1), day_number(to.0, to.1));
        let day = day_number(date.month, date.day);
        if from <= to {
            from <= day && day <= to
        } else {
            from <= day || day <= to
        }
    }

    fn days(&self) -> u16 {
        let When::Span { from, to } = *self;
        let (from, to) = (day_number(from.0, from.1), day_number(to.0, to.1));
        if from <= to {
            to - from + 1
        } else {
            366 - from + to + 1
        }
    }
}

/// Where a holiday is shown, by the system locale. A locale names a language's country, not where
/// the computer stands.
pub enum Place {
    Everywhere,
    /// Primary language identifiers.
    Languages(&'static [u16]),
    /// Whole language identifiers.
    Locales(&'static [u16]),
}

impl Place {
    /// How exactly the holiday names this locale, `None` if it isn't shown there.
    fn rank(&self, langid: u16) -> Option<u8> {
        match self {
            Place::Everywhere => Some(0),
            Place::Languages(l) => l.contains(&(langid & 0x3ff)).then_some(1),
            Place::Locales(l) => l.contains(&langid).then_some(2),
        }
    }
}

pub struct Holiday {
    /// Never reused: the `BootHoliday` value that always shows this one.
    pub id: u32,
    pub name: &'static str,
    pub when: When,
    pub place: Place,
    /// The bitmap's resource identifier.
    pub logo: u32,
}

pub const CHRISTMAS: u32 = 100;
/// ntoskrnl/include/resource.h, `IDB_LOGO_XMAS`.
const IDB_LOGO_XMAS: u32 = 19;

pub static HOLIDAYS: &[Holiday] = &[Holiday {
    id: CHRISTMAS,
    name: "Christmas",
    when: When::Span {
        from: (12, 20),
        to: (12, 31),
    },
    place: Place::Everywhere,
    logo: IDB_LOGO_XMAS,
}];

/// The holiday to show, if any.
pub fn today(date: Option<Date>, langid: u16, setting: u32) -> Option<&'static Holiday> {
    pick(HOLIDAYS, date, langid, setting)
}

/// Of several on one day: the one that names the place most exactly, then the shortest, then the
/// first in the table.
fn pick(table: &[Holiday], date: Option<Date>, langid: u16, setting: u32) -> Option<&Holiday> {
    if setting == SETTING_OFF {
        return None;
    }
    if let Some(forced) = table.iter().find(|h| h.id == setting) {
        return Some(forced);
    }
    let date = date?;
    let mut best: Option<(&Holiday, u8, u16)> = None;
    for holiday in table {
        let Some(rank) = holiday.place.rank(langid) else {
            continue;
        };
        if !holiday.when.includes(date) {
            continue;
        }
        let days = holiday.when.days();
        if best.is_none_or(|(_, r, d)| rank > r || (rank == r && days < d)) {
            best = Some((holiday, rank, days));
        }
    }
    best.map(|(holiday, ..)| holiday)
}

#[cfg(test)]
mod tests {
    use super::*;

    const US: u16 = 0x409;
    const GERMANY: u16 = 0x407;
    const AUSTRIA: u16 = 0xc07;

    fn date(year: u16, month: u16, day: u16) -> Option<Date> {
        let d = Date::new(year, month, day);
        assert!(d.is_some(), "{year}-{month}-{day}");
        d
    }

    fn entry(id: u32, from: (u8, u8), to: (u8, u8), place: Place) -> Holiday {
        Holiday {
            id,
            name: "",
            when: When::Span { from, to },
            place,
            logo: id,
        }
    }

    fn id(table: &[Holiday], date: Option<Date>, langid: u16) -> Option<u32> {
        pick(table, date, langid, SETTING_BY_DATE).map(|h| h.id)
    }

    #[test]
    fn christmas_is_20_to_31_december() {
        for year in [2026, 2027, 2028, 2100] {
            for month in 1..=12 {
                for day in 1..=days_in(month, is_leap(year)) {
                    let shown = today(date(year, month, day), US, SETTING_BY_DATE);
                    assert_eq!(
                        shown.is_some(),
                        month == 12 && day >= 20,
                        "{year}-{month}-{day}"
                    );
                    assert!(shown.is_none_or(|h| h.id == CHRISTMAS && h.logo == IDB_LOGO_XMAS));
                }
            }
        }
    }

    #[test]
    fn a_span_can_cross_the_years_end() {
        let t = [entry(200, (12, 31), (1, 1), Place::Everywhere)];
        assert_eq!(id(&t, date(2026, 12, 30), US), None);
        assert_eq!(id(&t, date(2026, 12, 31), US), Some(200));
        assert_eq!(id(&t, date(2027, 1, 1), US), Some(200));
        assert_eq!(id(&t, date(2027, 1, 2), US), None);
        assert_eq!(t[0].when.days(), 2);
    }

    #[test]
    fn one_day_and_the_29th_of_february() {
        let one = [entry(200, (2, 14), (2, 14), Place::Everywhere)];
        assert_eq!(id(&one, date(2027, 2, 13), US), None);
        assert_eq!(id(&one, date(2027, 2, 14), US), Some(200));
        assert_eq!(id(&one, date(2027, 2, 15), US), None);
        assert_eq!(one[0].when.days(), 1);

        let from = [entry(200, (2, 29), (3, 2), Place::Everywhere)];
        assert_eq!(id(&from, date(2027, 2, 28), US), None);
        assert_eq!(id(&from, date(2027, 3, 1), US), Some(200));
        assert_eq!(id(&from, date(2028, 2, 28), US), None);
        assert_eq!(id(&from, date(2028, 2, 29), US), Some(200));

        let to = [entry(200, (2, 27), (2, 29), Place::Everywhere)];
        assert_eq!(id(&to, date(2027, 2, 28), US), Some(200));
        assert_eq!(id(&to, date(2027, 3, 1), US), None);
        assert_eq!(id(&to, date(2028, 2, 29), US), Some(200));
    }

    #[test]
    fn a_date_that_does_not_exist_is_refused() {
        for (y, m, d) in [
            (2025, 12, 25),
            (0, 12, 25),
            (2026, 0, 1),
            (2026, 13, 1),
            (2026, 12, 0),
            (2026, 12, 32),
            (2026, 11, 31),
            (2027, 2, 29),
            (2100, 2, 29),
            (2026, 268, 25),
            (2026, 12, 281),
        ] {
            assert_eq!(Date::new(y, m, d), None, "{y}-{m}-{d}");
        }
        date(2028, 2, 29);
        date(2400, 2, 29);
        assert!(today(None, US, SETTING_BY_DATE).is_none());
    }

    #[test]
    fn place_goes_by_language_or_by_locale() {
        let t = [
            entry(200, (10, 26), (10, 26), Place::Locales(&[AUSTRIA])),
            entry(201, (11, 11), (11, 11), Place::Languages(&[0x07])),
        ];
        assert_eq!(id(&t, date(2026, 10, 26), AUSTRIA), Some(200));
        assert_eq!(id(&t, date(2026, 10, 26), GERMANY), None);
        assert_eq!(id(&t, date(2026, 11, 11), AUSTRIA), Some(201));
        assert_eq!(id(&t, date(2026, 11, 11), GERMANY), Some(201));
        assert_eq!(id(&t, date(2026, 11, 11), US), None);
    }

    #[test]
    fn of_two_on_one_day_the_more_exact_wins() {
        let day = date(2026, 12, 31);
        let t = [
            entry(200, (12, 20), (12, 31), Place::Everywhere),
            entry(201, (12, 31), (1, 1), Place::Everywhere),
            entry(202, (12, 31), (1, 1), Place::Everywhere),
            entry(203, (12, 1), (12, 31), Place::Languages(&[0x07])),
            entry(204, (11, 1), (12, 31), Place::Locales(&[AUSTRIA])),
        ];
        assert_eq!(id(&t, day, US), Some(201));
        assert_eq!(id(&t, day, GERMANY), Some(203));
        assert_eq!(id(&t, day, AUSTRIA), Some(204));
        assert_eq!(id(&t, date(2026, 12, 25), US), Some(200));
    }

    #[test]
    fn the_setting_switches_off_or_forces_one() {
        let (july, christmas) = (date(2026, 7, 14), date(2026, 12, 25));
        let show = |d, s| today(d, US, s).map(|h| h.id);
        assert_eq!(show(christmas, SETTING_OFF), None);
        assert_eq!(show(july, CHRISTMAS), Some(CHRISTMAS));
        assert_eq!(show(None, CHRISTMAS), Some(CHRISTMAS));
        for unknown in [SETTING_BY_DATE, 2, 99, 101, u32::MAX] {
            assert_eq!(show(christmas, unknown), Some(CHRISTMAS));
            assert_eq!(show(july, unknown), None);
        }
    }

    #[test]
    fn the_table_is_sound() {
        for (i, h) in HOLIDAYS.iter().enumerate() {
            assert!(
                h.id >= CHRISTMAS,
                "{}: below 100 are the setting's own values",
                h.name
            );
            assert!(
                HOLIDAYS[..i].iter().all(|o| o.id != h.id),
                "{}: id used twice",
                h.name
            );
            let When::Span { from, to } = h.when;
            for (m, d) in [from, to] {
                assert!(
                    d >= 1 && u16::from(d) <= days_in(m.into(), true),
                    "{}: {m}-{d}",
                    h.name
                );
            }
        }
    }
}
