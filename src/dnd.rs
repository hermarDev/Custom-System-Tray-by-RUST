#[cfg(feature = "qt-plugin")]
pub(crate) mod notifications;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::sync::{mpsc, watch};

const MANUAL_DURATION: Duration = Duration::from_secs(365 * 24 * 60 * 60);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DndStatus {
    pub available: bool,
    pub inhibited: bool,
    pub manual: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DndSnapshot {
    pub inhibited: bool,
    pub manual_until: Option<SystemTime>,
}

impl DndSnapshot {
    fn into_status(self, now: SystemTime) -> DndStatus {
        let manual = self.manual_until.is_some_and(|until| until > now);
        DndStatus {
            available: true,
            inhibited: self.inhibited,
            manual,
        }
    }
}

pub(crate) trait DndAdapter {
    type Owner: Eq;

    async fn snapshot(&mut self) -> zbus::Result<Option<(Self::Owner, DndSnapshot)>>;
    async fn changed(&mut self) -> bool;
    async fn set_manual_until(&mut self, until: Option<SystemTime>) -> bool;
}

pub(crate) async fn watch_dnd(
    mut backend: impl DndAdapter,
    commands: &mut mpsc::Receiver<()>,
    status: &watch::Sender<DndStatus>,
) {
    while !commands.is_closed() {
        let now = SystemTime::now();
        let snapshot = backend.snapshot().await;
        let retry_snapshot = snapshot.is_err();
        let snapshot = snapshot.ok().flatten();
        let manual_expiry = snapshot
            .as_ref()
            .and_then(|(_, snap)| snap.manual_until)
            .and_then(|until| until.duration_since(now).ok())
            .filter(|dur| !dur.is_zero());
        let next = snapshot
            .as_ref()
            .map(|(_, snap)| snap.into_status(now))
            .unwrap_or_default();
        crate::publish_if_changed(status, next);

        tokio::select! {
            biased;
            changed = backend.changed() => if !changed { break; },
            command = commands.recv() => {
                if command.is_none() || commands.is_closed() {
                    break;
                }
                if !next.available {
                    continue;
                }
                let next_until = if next.manual {
                    None
                } else {
                    Some(SystemTime::now() + MANUAL_DURATION)
                };
                if !backend.set_manual_until(next_until).await {
                    break;
                }
            },
            () = tokio::time::sleep(manual_expiry.unwrap_or(Duration::ZERO)), if manual_expiry.is_some() => {},
            () = tokio::time::sleep(Duration::from_secs(2)), if retry_snapshot => {},
        }
    }
    crate::publish_if_changed(status, DndStatus::default());
}

pub(crate) fn parse_plasmanotifyrc_until(contents: &str) -> Option<SystemTime> {
    let mut in_dnd = false;
    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_dnd = &line[1..line.len() - 1] == "DoNotDisturb";
            continue;
        }
        if in_dnd && let Some(value) = line.strip_prefix("Until=") {
            return parse_iso8601_datetime(value.trim());
        }
    }
    None
}

fn parse_iso8601_datetime(value: &str) -> Option<SystemTime> {
    let (date_part, rest) = value.split_once('T')?;
    let mut date_parts = date_part.split('-');
    let year: i64 = date_parts.next()?.parse().ok()?;
    let month: u32 = date_parts.next()?.parse().ok()?;
    let day: u32 = date_parts.next()?.parse().ok()?;
    if date_parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    let (time_str, offset_secs) = if let Some(stripped) = rest.strip_suffix('Z') {
        (stripped, 0i64)
    } else if let Some(idx) = rest.rfind(['+', '-']) {
        let (t, off) = rest.split_at(idx);
        let sign = if off.starts_with('-') { -1i64 } else { 1i64 };
        let (oh, om) = off[1..].split_once(':')?;
        let oh: i64 = oh.parse().ok()?;
        let om: i64 = om.parse().ok()?;
        (t, sign * (oh * 3600 + om * 60))
    } else {
        (rest, 0i64)
    };

    let time_no_frac = time_str.split('.').next()?;
    let mut time_parts = time_no_frac.split(':');
    let hour: i64 = time_parts.next()?.parse().ok()?;
    let min: i64 = time_parts.next()?.parse().ok()?;
    let sec: i64 = time_parts.next()?.parse().ok()?;
    if time_parts.next().is_some()
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&min)
        || !(0..=60).contains(&sec)
    {
        return None;
    }

    let days = days_from_civil(year, month, day);
    let secs = days * 86_400 + hour * 3600 + min * 60 + sec - offset_secs;
    if secs >= 0 {
        UNIX_EPOCH.checked_add(Duration::from_secs(secs as u64))
    } else {
        UNIX_EPOCH.checked_sub(Duration::from_secs(secs.unsigned_abs()))
    }
}

pub(crate) fn format_until_iso8601(time: SystemTime) -> String {
    let secs = time
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let hour = rem / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z")
}

// Howard Hinnant's civil-from-days / days-from-civil algorithms.
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let m = i64::from(month);
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    (y + i64::from(m <= 2), m as u32, d as u32)
}

#[cfg(test)]
mod tests;
