// Prayer times for the preview of a place before it is sent: the same
// calculation as src/common/prayer.js on the band, which explains each step.
// Keep the two alike.
use std::f64::consts::PI;

struct Method {
    fajr: f64,
    isha: f64,
    // Isha as minutes after Maghrib instead of an angle, and in Ramadan
    isha_minutes: Option<(f64, f64)>,
    margin: f64,
    dhuhr_margin: f64,
    sunrise_margin: f64,
    horizon: f64,
    highland_horizon: f64,
}

fn method(code: &str) -> Method {
    let angles = |fajr, isha, margin, dhuhr_margin| Method {
        fajr,
        isha,
        isha_minutes: None,
        margin,
        dhuhr_margin,
        sunrise_margin: margin,
        horizon: 0.8333,
        highland_horizon: 0.8333,
    };
    match code {
        "jakim" => angles(18.0, 18.0, 1.0, 2.0),
        "mwl" => angles(18.0, 17.0, 0.0, 0.0),
        "ummalqura" => Method { isha_minutes: Some((90.0, 120.0)), ..angles(18.5, 0.0, 0.0, 0.0) },
        "isna" => angles(15.0, 15.0, 0.0, 0.0),
        _ => Method { sunrise_margin: 3.0, horizon: 1.0, highland_horizon: 2.0, ..angles(20.0, 18.0, 2.0, 3.0) },
    }
}

// Year, month (1-12) and day of a number of days since 1970-01-01
pub fn civil_date(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, doy - (153 * mp + 2) / 5 + 1)
}

// Month (1-12) of the arithmetic Hijri calendar, as in src/common/hijri.js
fn hijri_month(days: i64) -> i64 {
    let mut l = days + 2440588 - 1948440 + 10632;
    let n = (l - 1).div_euclid(10631);
    l = l - 10631 * n + 354;
    let j = ((10985 - l) / 5316) * ((50 * l) / 17719) + (l / 5670) * ((43 * l) / 15238);
    l = l - ((30 - j) / 15) * ((17719 * j) / 50) - (j / 16) * ((15238 * j) / 43) + 29;
    (24 * l) / 709
}

// Sun declination (radians) and equation of time (hours)
fn sun_position(jd: f64) -> (f64, f64) {
    let d = jd - 2451545.0;
    let g = ((357.529 + 0.98560028 * d) % 360.0).to_radians();
    let q = (280.459 + 0.98564736 * d) % 360.0;
    let l = ((q + 1.915 * g.sin() + 0.02 * (2.0 * g).sin()) % 360.0).to_radians();
    let e = (23.439 - 0.00000036 * d).to_radians();
    let ra = (e.cos() * l.sin()).atan2(l.cos()).to_degrees() / 15.0;
    let eqt = q / 15.0 - ra.rem_euclid(24.0);
    ((e.sin() * l.sin()).asin(), (eqt + 12.0).rem_euclid(24.0) - 12.0)
}

// Hours from solar noon until the sun reaches `alt` degrees; None when it
// never does, unless the nearest reachable time will do
fn hour_angle(alt: f64, lat: f64, decl: f64, strict: bool) -> Option<f64> {
    let cos = (alt.to_radians().sin() - lat.sin() * decl.sin()) / (lat.cos() * decl.cos());
    if strict && !(-1.0..=1.0).contains(&cos) {
        return None;
    }
    Some(cos.clamp(-1.0, 1.0).acos() * 180.0 / PI / 15.0)
}

pub struct Settings<'a> {
    pub method: &'a str,
    pub hanafi: bool,
    pub hijri_offset: i64,
    pub highland: bool,
}

// Fajr, sunrise, Dhuhr, Asr, Maghrib and Isha in minutes since midnight, on
// the day `days` after 1970-01-01 at the place
pub fn times(days: i64, lat: f64, lng: f64, tz: f64, settings: &Settings) -> [i64; 6] {
    let m = method(settings.method);
    let jd = days as f64 + 2440587.5 - lng / 360.0;
    let (decl, eqt) = sun_position(jd + 0.5);
    let lat = lat.to_radians();
    let noon = 12.0 + tz - lng / 15.0 - eqt;
    let shadow = if settings.hanafi { 2.0 } else { 1.0 };
    let asr_alt = (1.0 / (shadow + (lat - decl).abs().tan())).atan().to_degrees();
    let near = |alt| hour_angle(alt, lat, decl, false).unwrap_or(0.0);
    let sunset = near(if settings.highland { -m.highland_horizon } else { -m.horizon });

    // Fajr and Isha stay within their share of the night far from the equator
    let night = 24.0 - 2.0 * sunset;
    let twilight = |angle: f64| {
        let share = angle / 60.0 * night;
        match hour_angle(-angle, lat, decl, true) {
            Some(h) if h >= sunset && h - sunset <= share => h,
            _ => sunset + share,
        }
    };
    let isha = match m.isha_minutes {
        Some((usual, ramadan)) => {
            sunset + if hijri_month(days + settings.hijri_offset) == 9 { ramadan } else { usual } / 60.0
        }
        None => twilight(m.isha),
    };

    let minutes = |hours: f64, margin: f64| (hours * 60.0 + margin).ceil() as i64;
    [
        minutes(noon - twilight(m.fajr), m.margin),
        minutes(noon - sunset, -m.sunrise_margin),
        minutes(noon, m.dhuhr_margin),
        minutes(noon + near(asr_alt), m.margin),
        minutes(noon + sunset, m.margin),
        minutes(noon + isha, m.margin),
    ]
}

pub fn clock(minutes: i64) -> String {
    let m = minutes.rem_euclid(1440);
    format!("{:02}:{:02}", m / 60, m % 60)
}
