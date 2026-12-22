//! The DST / polar / timezone matrix, run against EXPLICIT IANA zones instead of the host's.
//!
//! # Why explicit zones
//!
//! A test that reads the host's `/etc/localtime` answers differently on every machine, and a
//! DST test that happens to run in a zone without DST is green about nothing. Every case here
//! names its zone in the source (`chrono_tz` is already a dependency of the daemon), so the
//! suite is host-portable: the same assertions hold in CI, on a laptop in Detroit, and on a
//! box in Tokyo.
//!
//! # What is covered
//!
//! * A whole **spring-forward day** and a whole **fall-back day**, minute by minute: the gap
//!   is exactly the shift long, every gap minute brackets the same transition, every fold
//!   minute is two instants a shift apart, and the day is 23 h / 25 h of real UTC time.
//! * A **30-minute** zone (`Australia/Lord_Howe`), because the repair path's own doc records it
//!   as a known limitation and a matrix that only ever sees whole-hour shifts cannot notice it.
//! * **Polar day and polar night** at dates derived from one UTC instant under four explicit
//!   zones: the local DATE moves, the polar verdict does not.
//! * The **shipped binary** with `$TZ` set explicitly to three different zones: the polar note
//!   must not move, because `status` resolves the date from `/etc/localtime`, never `$TZ`.
//!
//! # Recorded findings (not fixed here)
//!
//! * `resolve_local` brackets a zone with two transitions inside 48 h by the FIRST offset
//!   change it meets (recorded at `find_transition` in `src/core/localtime.rs`). Lord Howe's
//!   transitions are months apart, so this matrix does not hit it.
//! * In the SHIPPED path the offset is a sampled `FixedOffset`, so a wall time inside a gap or
//!   a fold resolves `Exact` (see `fixed_offset_always_resolves_exact` in
//!   `src/core/localtime.rs`). A rule on the far side of a fall-back hour is therefore
//!   resolved with the offset in force NOW: at 00:55Z on Berlin's fall-back day, tomorrow's
//!   02:10 is armed an hour early. The daemon re-samples on `OffsetChanged` and corrects it;
//!   [`a_stale_sampled_offset_resolves_the_next_rule_an_hour_early_until_it_is_refreshed`]
//!   pins both halves. Resolving against an IANA zone in production would remove the
//!   dependence, and that is a design change, not a test fix.

use std::collections::BTreeSet;

use chrono::{DateTime, Duration, NaiveDate, NaiveTime, TimeZone, Utc};
use chrono_tz::Tz;

use meredian::core::localtime::{DstResolutionPolicy, LocalTimeResolution, resolve_local};
use meredian::status::polar_solar_note;

/// Tromsø, the repository's polar-night golden site.
const TROMSO: (f64, f64) = (69.65, 18.96);
/// London, the mid-latitude control: it must never produce a polar note.
const LONDON: (f64, f64) = (51.5074, -0.1278);

const POLICY: DstResolutionPolicy = DstResolutionPolicy::FirstValidAfterGap;

fn zone(name: &str) -> Tz {
    name.parse()
        .unwrap_or_else(|_| panic!("{name} must be an IANA zone name"))
}

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("a valid calendar date")
}

/// Every local minute of `day`, in order, resolved against `tz`.
fn scan_day(tz: Tz, day: NaiveDate) -> Vec<(NaiveTime, LocalTimeResolution)> {
    (0..24 * 60)
        .map(|m| {
            let time = NaiveTime::from_hms_opt(m / 60, m % 60, 0).expect("a valid minute");
            (time, resolve_local(day.and_time(time), &tz, POLICY))
        })
        .collect()
}

/// The exact count, the ambiguous count and the nonexistent count of a day.
fn counts(scan: &[(NaiveTime, LocalTimeResolution)]) -> (usize, usize, usize) {
    let mut exact = 0;
    let mut ambiguous = 0;
    let mut nonexistent = 0;
    for (_, r) in scan {
        match r {
            LocalTimeResolution::Exact(_) => exact += 1,
            LocalTimeResolution::Ambiguous { .. } => ambiguous += 1,
            LocalTimeResolution::Nonexistent { .. } => nonexistent += 1,
        }
    }
    (exact, ambiguous, nonexistent)
}

/// The real length of the local day, in UTC: first exact instant to one minute past last.
fn day_length(scan: &[(NaiveTime, LocalTimeResolution)]) -> Duration {
    let exact: Vec<DateTime<Utc>> = scan
        .iter()
        .filter_map(|(_, r)| match r {
            LocalTimeResolution::Exact(u) => Some(*u),
            _ => None,
        })
        .collect();
    let first = *exact.first().expect("midnight is exact");
    let last = *exact.last().expect("23:59 is exact");
    last + Duration::minutes(1) - first
}

/// A whole spring-forward day: exactly `shift` nonexistent minutes, one transition, and a day
/// `shift` shorter than 24 h.
fn check_spring_day(tz_name: &str, day: NaiveDate, shift: Duration) {
    let tz = zone(tz_name);
    let scan = scan_day(tz, day);
    let (exact, ambiguous, nonexistent) = counts(&scan);
    assert_eq!(exact, 24 * 60 - shift.num_minutes() as usize);
    assert_eq!(ambiguous, 0, "{tz_name} {day}: a spring day has no fold");
    assert_eq!(nonexistent, shift.num_minutes() as usize);
    assert_eq!(
        day_length(&scan),
        Duration::hours(24) - shift,
        "{tz_name} {day}: the local day really is one shift shorter"
    );

    // Every exact minute round-trips through the zone: the resolver is not inventing instants.
    for (time, r) in &scan {
        if let LocalTimeResolution::Exact(u) = r {
            assert_eq!(
                u.with_timezone(&tz).naive_local(),
                day.and_time(*time),
                "{tz_name}: an exact instant must render back to the minute it came from"
            );
        }
    }

    // The gap is CONTIGUOUS, every minute in it brackets the SAME instant, and that instant
    // renders to the first valid local time after the gap.
    let gap: Vec<(NaiveTime, DateTime<Utc>)> = scan
        .iter()
        .filter_map(|(time, r)| match r {
            LocalTimeResolution::Nonexistent {
                before_gap,
                after_gap,
            } => {
                assert_eq!(
                    before_gap, after_gap,
                    "{tz_name}: a spring-forward gap is zero-width in UTC"
                );
                Some((*time, *before_gap))
            }
            _ => None,
        })
        .collect();
    let transition = gap[0].1;
    assert!(
        gap.iter().all(|(_, t)| *t == transition),
        "{tz_name}: every gap minute must bracket the same transition: {gap:?}"
    );
    let gap_start = gap[0].0;
    let gap_end = gap[gap.len() - 1].0;
    assert_eq!(
        gap_end - gap_start,
        Duration::minutes(shift.num_minutes() - 1),
        "{tz_name}: the gap minutes are contiguous"
    );
    let first_valid = day.and_time(gap_end) + Duration::minutes(1);
    assert_eq!(
        transition.with_timezone(&tz).naive_local(),
        first_valid,
        "{tz_name}: the transition renders to the first valid local time, {first_valid}"
    );
}

/// A whole fall-back day: exactly `shift` ambiguous minutes, each two instants a shift apart,
/// and a day `shift` longer than 24 h.
fn check_fall_day(tz_name: &str, day: NaiveDate, shift: Duration) {
    let tz = zone(tz_name);
    let scan = scan_day(tz, day);
    let (exact, ambiguous, nonexistent) = counts(&scan);
    assert_eq!(exact, 24 * 60 - shift.num_minutes() as usize);
    assert_eq!(nonexistent, 0, "{tz_name} {day}: a fall day has no gap");
    assert_eq!(ambiguous, shift.num_minutes() as usize);
    assert_eq!(
        day_length(&scan),
        Duration::hours(24) + shift,
        "{tz_name} {day}: the local day really is one shift longer"
    );

    for (time, r) in &scan {
        match r {
            LocalTimeResolution::Exact(u) => assert_eq!(
                u.with_timezone(&tz).naive_local(),
                day.and_time(*time),
                "{tz_name}: an exact instant must render back to its minute"
            ),
            LocalTimeResolution::Ambiguous { earlier, later } => {
                assert_eq!(
                    *later - *earlier,
                    shift,
                    "{tz_name} {time}: the two real instants are one shift apart"
                );
                assert_eq!(
                    earlier.with_timezone(&tz).naive_local(),
                    day.and_time(*time)
                );
                assert_eq!(later.with_timezone(&tz).naive_local(), day.and_time(*time));
                // The policy is explicit and every arm is pinned: the fold does not silently
                // change under a policy rename.
                assert_eq!(r.choose(DstResolutionPolicy::EarlierOnAmbiguous), *earlier);
                assert_eq!(r.choose(DstResolutionPolicy::LaterOnAmbiguous), *later);
                assert_eq!(r.choose(DstResolutionPolicy::FirstValidAfterGap), *later);
            }
            LocalTimeResolution::Nonexistent { .. } => unreachable!("asserted zero above"),
        }
    }
}

/// The southern hemisphere runs the same two shapes in the mirror months, which is what makes
/// the matrix not a northern-hemisphere special case.
#[test]
fn southern_hemisphere_dst_days_are_the_mirror_seasons() {
    // Auckland springs forward 2025-09-28 (02:00 -> 03:00) and falls back 2025-04-06
    // (03:00 -> 02:00).
    check_spring_day("Pacific/Auckland", date(2025, 9, 28), Duration::hours(1));
    check_fall_day("Pacific/Auckland", date(2025, 4, 6), Duration::hours(1));
}

/// A no-DST control in a half-hour offset: the matrix must still be a plain 24-hour day, so
/// "found a gap" cannot be an artefact of every zone looking special.
#[test]
fn a_zone_without_dst_is_a_plain_24_hour_day_at_a_half_hour_offset() {
    let scan = scan_day(zone("Asia/Kolkata"), date(2025, 3, 30));
    assert_eq!(counts(&scan), (24 * 60, 0, 0));
    assert_eq!(day_length(&scan), Duration::hours(24));
}

#[test]
fn spring_forward_day_in_berlin_is_23_hours_with_a_one_hour_gap() {
    // 2025-03-30: 02:00 CET -> 03:00 CEST.
    check_spring_day("Europe/Berlin", date(2025, 3, 30), Duration::hours(1));
}

#[test]
fn fall_back_day_in_new_york_is_25_hours_with_a_one_hour_fold() {
    // 2025-11-02: 02:00 EDT -> 01:00 EST.
    check_fall_day("America/New_York", date(2025, 11, 2), Duration::hours(1));
}

/// Lord Howe Island shifts by THIRTY minutes, not an hour. The resolver's repair path is
/// documented as possibly picking the wrong transition when two are within 48 h; these are
/// months apart, so this case is expected to pass, and it is the one that would notice a
/// half-hour assumption creeping into the day arithmetic.
#[test]
fn lord_howe_thirty_minute_shift_is_a_half_hour_gap_and_fold() {
    check_spring_day(
        "Australia/Lord_Howe",
        date(2025, 10, 5),
        Duration::minutes(30),
    );
    check_fall_day(
        "Australia/Lord_Howe",
        date(2025, 4, 6),
        Duration::minutes(30),
    );
}

/// The polar matrix: ONE UTC instant, FOUR explicit zones, MORE THAN ONE local date, and the
/// SAME polar verdict for every one of them.
///
/// This is the property the policy claims: inside the polar season, the answer does not depend
/// on which side of midnight a zone puts you. The mid-latitude control is what keeps it from
/// passing on a function that answers "polar" unconditionally.
#[test]
fn polar_day_and_night_hold_across_explicit_timezones() {
    for (instant, prefix) in [
        // 2025-12-21 23:30Z: still 21 December in Los Angeles, already the 22nd in Oslo/Tokyo.
        (
            Utc.with_ymd_and_hms(2025, 12, 21, 23, 30, 0)
                .single()
                .expect("valid instant"),
            "polar night",
        ),
        // 2025-07-21 23:30Z: the mirror season at the same site.
        (
            Utc.with_ymd_and_hms(2025, 7, 21, 23, 30, 0)
                .single()
                .expect("valid instant"),
            "polar day",
        ),
    ] {
        let mut dates = BTreeSet::new();
        for tz_name in ["Europe/Oslo", "UTC", "Asia/Tokyo", "America/Los_Angeles"] {
            let tz = zone(tz_name);
            let local_date = instant.with_timezone(&tz).date_naive();
            dates.insert(local_date);
            let note = polar_solar_note(TROMSO.0, TROMSO.1, local_date);
            assert!(
                note.as_deref().is_some_and(|n| n.starts_with(prefix)),
                "{tz_name} local date {local_date} at Tromsø must be {prefix}, got {note:?}"
            );
            assert_eq!(
                polar_solar_note(LONDON.0, LONDON.1, local_date),
                None,
                "{tz_name} local date {local_date}: London crosses the horizon, so the same \
                 function that answers polar for Tromsø must answer nothing here"
            );
        }
        assert!(
            dates.len() > 1,
            "the zones must straddle midnight, or the timezone half of this test is vacuous: \
             {dates:?}"
        );
    }
}

/// RECORDED FINDING, pinned rather than fixed: the shipped path resolves wall-clock rules
/// against a SAMPLED `FixedOffset`, so a rule on the far side of a fall-back hour is resolved
/// with the offset in force NOW.
///
/// Berlin, 2025-10-26: 02:10 local occurs at 00:10Z (CEST) and again at 01:10Z (CET). At
/// 00:55Z the offset is still +02:00, the 02:10 boundary has already passed on its first
/// pass, and tomorrow's 02:10 is armed as 00:10Z - an hour EARLY, because +02:00 is assumed
/// for a day that is +01:00. The engine's `chosen > now` guard keeps it from arming the past;
/// it cannot know tomorrow's offset.
///
/// This is the caller's contract, not a hidden lie: the daemon re-samples the offset and
/// recomputes on `OffsetChanged`, and the second half below shows that refresh landing on
/// the SECOND 02:10 (01:10Z) correctly. A schedule driven only by a stale sample has no way
/// to know by itself.
#[test]
fn a_stale_sampled_offset_resolves_the_next_rule_an_hour_early_until_it_is_refreshed() {
    use chrono::FixedOffset;
    use meredian::core::engine::RecomputeReason;
    use meredian::core::schedule::Schedule;

    let tz = zone("Europe/Berlin");
    let on = NaiveTime::from_hms_opt(2, 10, 0).expect("02:10");
    let off = NaiveTime::from_hms_opt(2, 50, 0).expect("02:50");

    // The real zone says 02:10 happens twice, an hour apart - the fact a FixedOffset lacks.
    let LocalTimeResolution::Ambiguous { earlier, later } =
        resolve_local(date(2025, 10, 26).and_time(on), &tz, POLICY)
    else {
        panic!("02:10 on Berlin's fall-back day is ambiguous");
    };
    assert_eq!(later - earlier, Duration::hours(1));

    let now = Utc
        .with_ymd_and_hms(2025, 10, 26, 0, 55, 0)
        .single()
        .expect("valid instant");
    let cest = FixedOffset::east_opt(2 * 3600).expect("+02:00");

    let mut schedule = Schedule::unresolved();
    schedule.set_manual(on, off);
    schedule.recompute(RecomputeReason::Startup, now, cest);
    let armed = schedule.transition().expect("a boundary is armed").at_utc;

    // What the stale offset produced for TOMORROW, and what the zone really says.
    assert_eq!(
        armed,
        Utc.with_ymd_and_hms(2025, 10, 27, 0, 10, 0)
            .single()
            .expect("valid instant"),
        "resolved with TODAY's +02:00"
    );
    let real_tomorrow = tz
        .from_local_datetime(&date(2025, 10, 27).and_time(on))
        .single()
        .expect("02:10 exists tomorrow")
        .with_timezone(&Utc);
    assert_eq!(
        real_tomorrow,
        Utc.with_ymd_and_hms(2025, 10, 27, 1, 10, 0)
            .single()
            .expect("valid instant")
    );
    assert_ne!(
        armed, real_tomorrow,
        "RECORDED LIMITATION: the stale sample assumes +02:00 for a +01:00 day, an hour early"
    );

    // The refresh the daemon performs on OffsetChanged: at the transition the offset is
    // +01:00 and the SECOND 02:10 (still ahead) is what gets armed.
    let cet = FixedOffset::east_opt(3600).expect("+01:00");
    schedule.recompute(
        RecomputeReason::OffsetChanged,
        Utc.with_ymd_and_hms(2025, 10, 26, 1, 0, 0)
            .single()
            .expect("valid instant"),
        cet,
    );
    assert_eq!(
        schedule.transition().expect("re-armed").at_utc,
        later,
        "after the refresh the second 02:10 is armed, not skipped"
    );
}

// ---------------------------------------------------------------------------
// The shipped binary, with $TZ set explicitly.
// ---------------------------------------------------------------------------

fn run_status(tz: Option<&str>) -> String {
    let dir = tempfile::tempdir().expect("a temp dir");
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "[location]\nlat = 69.65\nlon = 18.96\n").expect("write config");
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_meredian"));
    cmd.arg("status")
        .arg("--config")
        .arg(&config)
        .env("XDG_STATE_HOME", dir.path())
        .env("XDG_CONFIG_HOME", dir.path())
        .env("WAYLAND_DISPLAY", "wayland-time-matrix-test")
        .env("XDG_RUNTIME_DIR", "/run/user/0")
        .env_remove("DISPLAY");
    match tz {
        Some(tz) => {
            cmd.env("TZ", tz);
        }
        None => {
            cmd.env_remove("TZ");
        }
    }
    let out = cmd.output().expect("spawn meredian status");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The solar note a status report carries, or `None` when the host's date is not polar at
/// Tromsø.
fn solar_note(stdout: &str) -> Option<String> {
    stdout
        .lines()
        .find_map(|l| l.strip_prefix("location solar: ").map(str::to_string))
}

/// `status` resolves its date from `/etc/localtime`, never `$TZ` (LIFECYCLE-7). So the note must
/// be IDENTICAL under every explicit zone, including ones that put the process on the other
/// side of midnight from the host.
///
/// The location block's presence is the positive control: without it, three identical absences
/// would pass and prove nothing.
#[test]
fn status_polar_note_does_not_move_with_an_explicit_tz() {
    let unset = run_status(None);
    assert!(
        unset.contains("location: manual (config [location] lat/lon)"),
        "the Tromsø config must reach the tier-1 label, or nothing below is about the right \
         branch. Got:\n{unset}"
    );

    let baseline = solar_note(&unset);
    for tz in [
        "UTC",
        "Asia/Tokyo",
        "Pacific/Kiritimati",
        "America/Los_Angeles",
    ] {
        let out = run_status(Some(tz));
        assert!(
            out.contains("location: manual (config [location] lat/lon)"),
            "TZ={tz} must not break the location block:\n{out}"
        );
        assert_eq!(
            solar_note(&out),
            baseline,
            "TZ={tz} must not move the polar note: status_local_date resolves /etc/localtime, \
             not $TZ. A chrono::Local refactor would fail exactly here"
        );
    }
}
