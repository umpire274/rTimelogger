use crate::cli::parser::Commands;
use crate::config::Config;
use crate::core::stats::calculate;
use crate::db::pool::DbPool;
use crate::db::queries::events::load_events_by_range;
use crate::errors::{AppError, AppResult};
use crate::models::location::Location;
use crate::models::work_stats::WorkStats;
use crate::utils::colors;
use crate::utils::time::format_minutes;

const BOLD: &str = "\x1b[1m";
const BOLD_CYAN: &str = "\x1b[1;36m";
const TITLE_WORK: &str = "\x1b[1;48;2;20;50;100;97m";
const TITLE_DAYS: &str = "\x1b[1;45;97m";

#[derive(Clone, Copy)]
enum Alignment {
    Left,
    Right,
}

pub fn handle(cmd: &Commands, cfg: &Config) -> AppResult<()> {
    let Commands::Stats { from, to, group_by } = cmd else {
        return Err(AppError::InvalidOperation("Expected stats command".into()));
    };

    if from > to {
        return Err(AppError::InvalidDateRange {
            from: *from,
            to: *to,
        });
    }

    let mut pool = DbPool::new(&cfg.database)?;
    let events = load_events_by_range(&mut pool, from, to)?;
    let rows = calculate(&events, *from, *to, *group_by, cfg)?;

    println!("{BOLD_CYAN}WORK STATISTICS{}", colors::RESET);
    println!("Period: {from} → {to}");
    let grouping_label = match group_by {
        crate::cli::parser::StatsGrouping::Week => "week",
        crate::cli::parser::StatsGrouping::Month => "month",
        crate::cli::parser::StatsGrouping::Year => "year",
    };
    println!("Grouped by: {}\n", grouping_label);
    print_table(&rows);
    Ok(())
}

fn duration(minutes: i64) -> String {
    format_minutes(minutes)
}

fn signed_duration(minutes: i64) -> String {
    if minutes == 0 {
        "0:00".to_string()
    } else {
        format!(
            "{}{}",
            if minutes > 0 { "+" } else { "-" },
            duration(minutes.abs())
        )
    }
}

fn outer_border(left: char, right: char, widths: &[usize]) -> String {
    format!("{left}{}{right}", "─".repeat(table_width(widths) - 2))
}

fn border(left: char, middle: char, right: char, widths: &[usize]) -> String {
    let segments = widths
        .iter()
        .map(|width| "─".repeat(width + 2))
        .collect::<Vec<_>>()
        .join(&middle.to_string());
    format!("{left}{segments}{right}")
}

fn table_width(widths: &[usize]) -> usize {
    widths.iter().sum::<usize>() + widths.len() * 3 + 1
}

fn title_row(title: &str, widths: &[usize], style: &str) -> String {
    format!(
        "│{style} {title:<width$} {reset}│",
        width = table_width(widths) - 4,
        reset = colors::RESET,
    )
}

fn row(values: &[String], widths: &[usize], alignments: &[Alignment], styles: &[&str]) -> String {
    let mut output = String::from("│");
    for (((value, width), alignment), style) in
        values.iter().zip(widths).zip(alignments).zip(styles)
    {
        let padded = match alignment {
            Alignment::Left => format!("{value:<width$}"),
            Alignment::Right => format!("{value:>width$}"),
        };
        output.push_str(&format!(" {style}{padded}{} │", colors::RESET));
    }
    output
}

fn print_table(rows: &[WorkStats]) {
    let time_widths = [9, 8, 8, 10, 10, 12, 13, 10, 9];
    let mut time_alignments = [Alignment::Right; 9];
    time_alignments[0] = Alignment::Left;
    let local_color = Location::LocalHoliday.color();

    println!("{}", outer_border('╭', '╮', &time_widths));
    println!(
        "{}",
        title_row(
            "WORK TIME · Expected and recognized hours",
            &time_widths,
            TITLE_WORK
        )
    );
    println!("{}", border('├', '┬', '┤', &time_widths));
    println!(
        "{}",
        row(
            &[
                "Period".into(),
                "Expected".into(),
                "Worked".into(),
                "Paid Leave".into(),
                "Sick Leave".into(),
                "Nat. Holiday".into(),
                "Local Holiday".into(),
                "Recognized".into(),
                "Balance".into(),
            ],
            &time_widths,
            &time_alignments,
            &[BOLD_CYAN; 9],
        )
    );
    println!("{}", border('├', '┼', '┤', &time_widths));

    for stats in rows {
        let balance = stats.balance_minutes();
        println!(
            "{}",
            row(
                &[
                    stats.label.clone(),
                    duration(stats.expected_minutes),
                    duration(stats.worked_minutes),
                    duration(stats.paid_leave_minutes),
                    duration(stats.sick_leave_minutes),
                    duration(stats.national_holiday_minutes),
                    duration(stats.local_holiday_minutes),
                    duration(stats.recognized_minutes()),
                    signed_duration(balance),
                ],
                &time_widths,
                &time_alignments,
                &[
                    colors::RESET,
                    colors::RESET,
                    colors::CYAN,
                    colors::MAGENTA,
                    colors::GREY,
                    colors::RED,
                    local_color,
                    colors::RESET,
                    colors::color_for_surplus(balance),
                ],
            )
        );
    }

    let sum_minutes = |get: fn(&WorkStats) -> i64| rows.iter().map(get).sum::<i64>();
    let sum_days = |get: fn(&WorkStats) -> u32| rows.iter().map(get).sum::<u32>();
    let expected = sum_minutes(|s| s.expected_minutes);
    let worked = sum_minutes(|s| s.worked_minutes);
    let recognized = sum_minutes(WorkStats::recognized_minutes);
    let balance = recognized - expected;
    println!("{}", border('├', '┼', '┤', &time_widths));
    println!(
        "{}",
        row(
            &[
                "TOTAL".into(),
                duration(expected),
                duration(worked),
                duration(sum_minutes(|s| s.paid_leave_minutes)),
                duration(sum_minutes(|s| s.sick_leave_minutes)),
                duration(sum_minutes(|s| s.national_holiday_minutes)),
                duration(sum_minutes(|s| s.local_holiday_minutes)),
                duration(recognized),
                signed_duration(balance),
            ],
            &time_widths,
            &time_alignments,
            &[
                BOLD,
                BOLD,
                BOLD,
                BOLD,
                BOLD,
                BOLD,
                local_color,
                BOLD,
                colors::color_for_surplus(balance),
            ],
        )
    );
    println!("{}", border('╰', '┴', '╯', &time_widths));

    let day_widths = [9, 3, 3, 3, 3, 3, 3, 3, 3, 5, 8];
    let mut day_alignments = [Alignment::Right; 11];
    day_alignments[0] = Alignment::Left;
    println!();
    println!("{}", outer_border('╭', '╮', &day_widths));
    println!(
        "{}",
        title_row("DAYS · Distribution by category", &day_widths, TITLE_DAYS)
    );
    println!("{}", border('├', '┬', '┤', &day_widths));
    println!(
        "{}",
        row(
            &[
                "Period".into(),
                "O".into(),
                "R".into(),
                "C".into(),
                "M".into(),
                "H".into(),
                "S".into(),
                "N".into(),
                "L".into(),
                "Total".into(),
                "Avg/day".into(),
            ],
            &day_widths,
            &day_alignments,
            &[BOLD_CYAN; 11],
        )
    );
    println!("{}", border('├', '┼', '┤', &day_widths));

    for stats in rows {
        let covered = stats.worked_days
            + stats.paid_leave_days
            + stats.sick_leave_days
            + stats.national_holiday_days
            + stats.local_holiday_days;
        println!(
            "{}",
            row(
                &[
                    stats.label.clone(),
                    stats.office_days.to_string(),
                    stats.remote_days.to_string(),
                    stats.onsite_days.to_string(),
                    stats.mixed_days.to_string(),
                    stats.paid_leave_days.to_string(),
                    stats.sick_leave_days.to_string(),
                    stats.national_holiday_days.to_string(),
                    stats.local_holiday_days.to_string(),
                    covered.to_string(),
                    stats
                        .average_worked_minutes()
                        .map(duration)
                        .unwrap_or_else(|| "-".into()),
                ],
                &day_widths,
                &day_alignments,
                &[
                    colors::RESET,
                    colors::BLUE,
                    colors::CYAN,
                    colors::YELLOW,
                    colors::MAGENTA,
                    colors::MAGENTA,
                    colors::GREY,
                    colors::RED,
                    local_color,
                    colors::RESET,
                    colors::RESET,
                ],
            )
        );
    }

    let worked_days = sum_days(|s| s.worked_days);
    let paid_days = sum_days(|s| s.paid_leave_days);
    let sick_days = sum_days(|s| s.sick_leave_days);
    let national_days = sum_days(|s| s.national_holiday_days);
    let local_days = sum_days(|s| s.local_holiday_days);
    let average = if worked_days > 0 {
        duration(worked / i64::from(worked_days))
    } else {
        "-".into()
    };
    println!("{}", border('├', '┼', '┤', &day_widths));
    println!(
        "{}",
        row(
            &[
                "TOTAL".into(),
                sum_days(|s| s.office_days).to_string(),
                sum_days(|s| s.remote_days).to_string(),
                sum_days(|s| s.onsite_days).to_string(),
                sum_days(|s| s.mixed_days).to_string(),
                paid_days.to_string(),
                sick_days.to_string(),
                national_days.to_string(),
                local_days.to_string(),
                (worked_days + paid_days + sick_days + national_days + local_days).to_string(),
                average,
            ],
            &day_widths,
            &day_alignments,
            &[BOLD; 11],
        )
    );
    println!("{}", border('╰', '┴', '╯', &day_widths));
    println!(
        "\nO=Office · R=Remote · C=On-site · M=Mixed · H=Paid Leave · S=Sick Leave · N=National Holiday · L=Local Holiday"
    );
}
