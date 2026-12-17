use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveTime};

use crate::config::Config;
use crate::db::pool::DbPool;
use crate::db::queries;
use crate::db::queries::import as qimp;
use crate::errors::{AppError, AppResult};
use crate::models::event::{Event, EventExtras};
use crate::models::event_type::EventType;

use super::parser_csv::parse_csv_days;
use super::parser_json::parse_json_days;
use super::types::{ImportDay, ImportInputFormat, ImportReport};

pub fn import_days_from_str(
    cfg: &Config,
    content: &str,
    format: ImportInputFormat,
    dry_run: bool,
    replace: bool,
    source: &str,
) -> AppResult<ImportReport> {
    let parsed = match format {
        ImportInputFormat::Json => parse_json_days(content),
        ImportInputFormat::Csv => parse_csv_days(content),
    };

    // NOTE: total = rows read from file (before validation/dedup)
    let mut rep = ImportReport {
        total: parsed.len(),
        ..Default::default()
    };

    // normalize + validate + dedup(last wins)
    let mut dedup: BTreeMap<NaiveDate, ImportDay> = BTreeMap::new();

    for row in parsed {
        match row {
            Ok(day) => {
                // Accept only day-markers
                if !day.position.is_holiday_marker() {
                    rep.invalid += 1;
                    continue;
                }
                dedup.insert(day.date, day);
            }
            Err(_) => rep.invalid += 1,
        }
    }

    let mut pool = DbPool::new(&cfg.database)?;

    if dry_run {
        for (_, day) in dedup {
            evaluate_one(&pool, &day, replace, &mut rep)?;
        }
        return Ok(rep);
    }

    let tx = pool.conn.transaction()?;

    for (_, day) in dedup {
        apply_one(&tx, &day, replace, source, &mut rep)?;
    }

    tx.commit()?;
    Ok(rep)
}

fn evaluate_one(
    pool: &DbPool,
    day: &ImportDay,
    replace: bool,
    rep: &mut ImportReport,
) -> AppResult<()> {
    if qimp::day_marker_exists(&pool.conn, &day.date)? {
        rep.skipped_existing += 1;
        return Ok(());
    }

    let has_work = qimp::date_has_work_events(&pool.conn, &day.date)?;
    if has_work && !replace {
        rep.conflicts += 1;
        return Ok(());
    }

    rep.imported += 1;
    Ok(())
}

fn apply_one(
    conn: &rusqlite::Connection, // tx deref -> Connection
    day: &ImportDay,
    replace: bool,
    source: &str,
    rep: &mut ImportReport,
) -> AppResult<()> {
    if qimp::day_marker_exists(conn, &day.date)? {
        rep.skipped_existing += 1;
        return Ok(());
    }

    let has_work = qimp::date_has_work_events(conn, &day.date)?;
    if has_work && !replace {
        rep.conflicts += 1;
        return Ok(());
    }

    if has_work && replace {
        qimp::delete_events_for_date(conn, &day.date)?;
    }

    // Insert the holiday marker at 00:00 as IN.
    let t0 = NaiveTime::from_hms_opt(0, 0, 0)
        .ok_or_else(|| AppError::InvalidArgs("Invalid midnight time".into()))?;

    let ev = Event::new(
        0,
        day.date,
        t0,
        EventType::In,
        day.position,
        EventExtras {
            lunch: Some(0),
            work_gap: false,
            source: Some(source.to_string()),
            meta: day.meta.clone(), // ✅ persisted into events.meta
            ..Default::default()
        },
    );

    queries::insert_event(conn, &ev)?;

    // For markers, pair can stay 0 (recalc_pairs_for_date will keep it at 0 for marker-only days).
    rep.imported += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn local_holidays_import_from_csv_and_json() {
        let csv = "date,position,name\n2027-06-29,L,SS Pietro e Paolo\n";
        let json = r#"{"days":[{"date":"2027-06-29","position":"l","name":"SS Pietro e Paolo"}]}"#;
        for parsed in [parse_csv_days(csv), parse_json_days(json)] {
            assert_eq!(parsed.len(), 1);
            let day = parsed.into_iter().next().unwrap().unwrap();
            assert_eq!(
                day.position,
                crate::models::location::Location::LocalHoliday
            );
            assert_eq!(day.meta.as_deref(), Some("SS Pietro e Paolo"));
        }
    }

    #[test]
    fn replace_preserves_existing_local_holidays_and_sick_leave() {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        crate::db::migrate::run_pending_migrations(&conn).unwrap();
        let date = NaiveDate::from_ymd_opt(2027, 6, 29).unwrap();
        let day = ImportDay {
            date,
            position: crate::models::location::Location::LocalHoliday,
            meta: Some("SS Pietro e Paolo".into()),
        };
        let mut report = ImportReport::default();
        apply_one(&conn, &day, false, "test", &mut report).unwrap();
        apply_one(&conn, &day, true, "test", &mut report).unwrap();
        assert_eq!(report.imported, 1);
        assert_eq!(report.skipped_existing, 1);

        conn.execute("UPDATE events SET position = 'S'", [])
            .unwrap();
        apply_one(&conn, &day, true, "test", &mut report).unwrap();
        assert_eq!(report.skipped_existing, 2);
        let position: String = conn
            .query_row("SELECT position FROM events", [], |row| row.get(0))
            .unwrap();
        assert_eq!(position, "S");
    }
}
