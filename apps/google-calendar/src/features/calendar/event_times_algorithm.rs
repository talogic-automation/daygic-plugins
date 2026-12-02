//! Local event times: parsing, the end from a duration, the time zone, and the RFC 3339 window.

use chrono::{Duration, NaiveDateTime, TimeZone};
use chrono_tz::Tz;

/// How long an event lasts when the payload gives no end.
const DEFAULT_MINUTES: i64 = 60;

/// The zone used when the host's zone is not an IANA name chrono-tz knows.
const FALLBACK_ZONE: Tz = chrono_tz::Europe::London;

fn local(text: &str) -> Option<NaiveDateTime> {
    ["%Y-%m-%dT%H:%M", "%Y-%m-%dT%H:%M:%S", "%Y-%m-%d %H:%M"]
        .iter()
        .find_map(|format| NaiveDateTime::parse_from_str(text.trim(), format).ok())
}

/// The start and end of an event or a window, in local time.
///
/// # Parameters
///
/// - `start`: the local start, `YYYY-MM-DDTHH:MM`.
/// - `end`: the local end, when given.
/// - `minutes`: the duration when there is no end (60 when not given).
///
/// # Returns
///
/// `(start, end)`, or `None` when a time cannot be read.
pub fn times(
    start: &str,
    end: Option<&str>,
    minutes: Option<i64>,
) -> Option<(NaiveDateTime, NaiveDateTime)> {
    let start = local(start)?;
    let end = match end {
        Some(end) => local(end)?,
        None => start + Duration::minutes(minutes.unwrap_or(DEFAULT_MINUTES)),
    };
    Some((start, end))
}

/// The person's time zone, from the IANA name the host gives.
///
/// # Parameters
///
/// - `name`: the IANA name, such as `Europe/London`.
///
/// # Returns
///
/// The zone, or Europe/London when the name is not known.
pub fn zone_of(name: &str) -> Tz {
    name.trim().parse().unwrap_or(FALLBACK_ZONE)
}

/// A local window as RFC 3339 times, for a free/busy query.
///
/// # Parameters
///
/// - `start`: the local start.
/// - `end`: the local end.
/// - `zone`: the zone the times are in.
///
/// # Returns
///
/// `(start, end)` as RFC 3339, or `None` for a local time that does not exist in the zone.
pub fn window(start: NaiveDateTime, end: NaiveDateTime, zone: Tz) -> Option<(String, String)> {
    let rfc = |time: NaiveDateTime| {
        zone.from_local_datetime(&time)
            .earliest()
            .map(|at| at.to_rfc3339())
    };
    Some((rfc(start)?, rfc(end)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_local_times_and_ends() {
        let (start, end) = times("2026-12-04T15:00", None, None).unwrap();
        assert_eq!(start.to_string(), "2026-12-04 15:00:00");
        assert_eq!(end.to_string(), "2026-12-04 16:00:00");
        let (_, short) = times("2026-12-04T15:00", None, Some(30)).unwrap();
        assert_eq!(short.to_string(), "2026-12-04 15:30:00");
        assert!(times("Friday at 3", None, None).is_none());
    }

    #[test]
    fn makes_a_window_in_the_zone() {
        let (start, end) = times("2026-07-01T09:00", Some("2026-07-01T10:00"), None).unwrap();
        let london = zone_of("Europe/London");
        assert_eq!(
            window(start, end, london).unwrap(),
            (
                "2026-07-01T09:00:00+01:00".to_string(),
                "2026-07-01T10:00:00+01:00".to_string()
            )
        );
        assert_eq!(zone_of("Not/AZone"), chrono_tz::Europe::London);
        assert_eq!(zone_of("America/Sao_Paulo").name(), "America/Sao_Paulo");
    }
}
