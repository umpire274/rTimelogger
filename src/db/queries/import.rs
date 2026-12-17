use chrono::NaiveDate;
use rusqlite::{Connection, params};

use crate::errors::AppResult;

/// Return true for an existing holiday marker or sick leave.
pub fn day_marker_exists(conn: &Connection, date: &NaiveDate) -> AppResult<bool> {
    let date_str = date.format("%Y-%m-%d").to_string();

    let count: i64 = conn.query_row(
        r#"
        SELECT COUNT(1)
        FROM events
        WHERE date = ?1
          AND position IN ('H','N','L','S')
        "#,
        params![date_str],
        |row| row.get(0),
    )?;

    Ok(count > 0)
}

/// Return true if the date contains work events.
pub fn date_has_work_events(conn: &Connection, date: &NaiveDate) -> AppResult<bool> {
    let date_str = date.format("%Y-%m-%d").to_string();

    let count: i64 = conn.query_row(
        r#"
        SELECT COUNT(1)
        FROM events
        WHERE date = ?1
          AND position NOT IN ('H','N','L','S')
        "#,
        params![date_str],
        |row| row.get(0),
    )?;

    Ok(count > 0)
}

/// Cancella tutti gli eventi di una data (solo con --replace).
pub fn delete_events_for_date(conn: &Connection, date: &NaiveDate) -> AppResult<usize> {
    let date_str = date.format("%Y-%m-%d").to_string();
    Ok(conn.execute("DELETE FROM events WHERE date = ?1", params![date_str])?)
}
