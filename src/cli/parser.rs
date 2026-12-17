use crate::export::ExportFormat;
use crate::utils::date::parse_date;
use chrono::NaiveDate;
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum StatsGrouping {
    Week,
    Month,
    Year,
}

/// Command-line interface definition for rTimelogger
/// CLI application to track working hours with SQLite
#[derive(Parser)]
#[command(
    name = "rtimelogger",
    version = env!("CARGO_PKG_VERSION"),
    about = "A simple time logging CLI: track working hours and calculate surplus using SQLite",
    long_about = None
)]
pub struct Cli {
    /// Override database path (useful for tests or custom DB)
    #[arg(global = true, long = "db")]
    pub db: Option<String>,

    /// Run in test mode (no config file update)
    #[arg(global = true, long = "test", hide = true)]
    pub test: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize the database and configuration
    Init,

    /// Manage the configuration file (view or edit)
    Config {
        #[arg(long = "print", help = "Print the current configuration file")]
        print_config: bool,

        #[arg(long = "check", help = "Check configuration file for missing fields")]
        check: bool,

        #[arg(long = "migrate", help = "Run configuration file migrations if needed")]
        migrate: bool,

        #[arg(
            long = "edit",
            help = "Edit the configuration file (default editor: $EDITOR, or nano/vim/notepad)"
        )]
        edit_config: bool,

        #[arg(
            long = "editor",
            help = "Specify the editor to use (vim, nano, or custom path)"
        )]
        editor: Option<String>,
    },

    /// Manage the database (migrations, integrity checks, etc.)
    Db {
        #[arg(long = "migrate", help = "Run pending database migrations")]
        migrate: bool,

        #[arg(long = "check", help = "Check database integrity")]
        check: bool,

        #[arg(long = "vacuum", help = "Optimize the database using VACUUM")]
        vacuum: bool,

        #[arg(long = "info", help = "Show database information")]
        info: bool,
    },

    /// Print or manage the internal log table
    Log {
        #[arg(long = "print", help = "Print rows from the internal log table")]
        print: bool,
    },

    /// Add or update a work session
    Add {
        /// Date of the event (YYYY-MM-DD)
        date: String,

        /// Position (O = Office, R = Remote, H = Holiday, N = National Holiday, L = Local Holiday, C = Client, M = Mixed, S = Sick Leave)
        #[arg(
            long = "pos",
            help = "Work position: O=Office, R=Remote, H=Holiday, N=National Holiday, L=Local Holiday, C=Client, M=Mixed, S=Sick Leave"
        )]
        pos: Option<String>,

        /// Clock-in time (HH:MM)
        #[arg(long = "in", help = "Clock-in time (HH:MM)")]
        start: Option<String>,

        /// Lunch break in minutes
        #[arg(long = "lunch", help = "Lunch break duration in minutes")]
        lunch: Option<i32>,

        /// Mark this pair as a work gap between OUT and IN events
        #[arg(
            long = "work-gap",
            conflicts_with = "no_work_gap",
            help = "Mark this pair as a work gap between OUT and IN events"
        )]
        work_gap: bool,

        /// Do not mark this pair as a work gap between OUT and IN events
        #[arg(
            long = "no-work-gap",
            conflicts_with = "work_gap",
            help = "Do not mark this pair as a work gap between OUT and IN events"
        )]
        no_work_gap: bool,

        /// Clock-out time (HH:MM)
        #[arg(long = "out", help = "Clock-out time (HH:MM)")]
        end: Option<String>,

        /// Edit an existing pair instead of creating a new one
        #[arg(long = "pair", help = "Pair ID to edit (used with --edit)")]
        edit_pair: Option<usize>,

        /// Enable edit mode. If --pair is omitted, the last available pair is edited.
        #[arg(
            long = "edit",
            help = "Edit existing pair instead of creating a new one"
        )]
        edit: bool,

        /// Notes for the workday or edited pair
        #[arg(long = "notes", help = "Add or update notes for the workday/pair")]
        notes: Option<String>,

        /// End date (YYYY-MM-DD). Only valid with --pos Malattia.
        #[arg(long, value_parser = parse_date)]
        to: Option<NaiveDate>,
    },

    /// Delete a work session by ID
    Del {
        #[arg(long = "pair", help = "Pair id to delete for the given date")]
        pair: Option<usize>,

        date: String,
    },

    /// List sessions
    List {
        /// Compact output (single dense line per day)
        #[arg(long, action = clap::ArgAction::SetTrue)]
        compact: bool,

        #[arg(long, short, help = "Filter by year/month/day or a custom range")]
        period: Option<String>,

        #[arg(long)]
        pos: Option<String>,

        #[arg(long = "today", help = "Show only today's record")]
        now: bool,

        #[arg(long = "details", help = "Show today's detailed events")]
        details: bool,

        #[arg(long = "events", help = "List all events (in/out)")]
        events: bool,

        #[arg(long = "pairs", help = "Filter by pair id (only with --events)")]
        pairs: Option<usize>,
    },

    /// Show work statistics for a date range
    Stats {
        /// First day included in the report (YYYY-MM-DD)
        #[arg(long, value_parser = parse_date)]
        from: NaiveDate,

        /// Last day included in the report (YYYY-MM-DD)
        #[arg(long, value_parser = parse_date)]
        to: NaiveDate,

        /// Aggregate results by ISO week, calendar month, or calendar year
        #[arg(long = "group-by", value_enum, default_value = "month")]
        group_by: StatsGrouping,
    },

    /// Create a backup copy of the database
    Backup {
        #[arg(long, value_name = "FILE")]
        file: String,

        #[arg(long)]
        compress: bool,
    },

    /// Export work session data
    Export {
        #[arg(long, value_enum, default_value = "csv")]
        format: ExportFormat,

        #[arg(long, value_name = "FILE")]
        file: String,

        #[arg(
            long,
            value_name = "RANGE",
            help = "Filter export by year/month/day or a custom range"
        )]
        range: Option<String>,

        #[arg(long, short = 'e')]
        events: bool,

        #[arg(long, short = 'f')]
        force: bool,
    },

    /// Import calendar days (e.g., national holidays) from JSON or CSV
    Import {
        /// Path to JSON/CSV file to import
        #[arg(long, value_name = "FILE")]
        file: String,

        /// Input format: json|csv (default: json)
        #[arg(long, default_value = "json", value_parser = ["json", "csv"])]
        format: String,

        /// Print actions without writing to DB
        #[arg(long = "dry-run", action = clap::ArgAction::SetTrue)]
        dry_run: bool,

        /// Replace existing data on conflicting dates (DANGEROUS)
        #[arg(long, action = clap::ArgAction::SetTrue)]
        replace: bool,

        /// Source label stored in DB (default: import)
        #[arg(long, default_value = "import")]
        source: String,
    },
}
