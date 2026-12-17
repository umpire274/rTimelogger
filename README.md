<h1>
  <img src="res/rtimelogger.svg" width="90" alt="rTimelogger logo" />
  rTimelogger
</h1>

**Version 0.9.2** · Cross-platform working-time tracker for the command line

rTimelogger records IN/OUT events, work locations, breaks and absences in a local SQLite database. It displays daily balances and aggregates working time by week, month or year.

[Source repository](https://astronavis.duckdns.org/umpire274/rTimelogger.git) · [Changelog](CHANGELOG.md) · [MIT License](LICENSE)

## What's new in 0.9.2

- Local holidays use the new `L` position code.
- Local holidays have a fir-green background with white text in the terminal.
- Calendar imports accept `L` in CSV and JSON files.
- Statistics show local-holiday time and day counts separately.
- An existing holiday marker can be reclassified while preserving its name and source.
- A SQLite migration extends the allowed position codes. See [Upgrading](#upgrading) before using an existing database.

## Features

- Multiple IN/OUT pairs per date, with optional lunch breaks and notes
- Office, remote, on-site and mixed work locations
- Paid leave, sick leave, national holidays and local holidays
- Working and non-working gaps between pairs
- Daily target times and balances
- Weekly, monthly and yearly statistics
- Standard, compact, detailed and raw-event views
- CSV, JSON, XLSX and PDF exports
- CSV and JSON calendar imports with a preview option
- Database backups, integrity checks, migrations and an audit log
- Linux, macOS and Windows support

## Installation

### Build from source

Install a recent stable Rust toolchain, then clone and build the project.

```bash
git clone https://astronavis.duckdns.org/umpire274/rTimelogger.git
cd rTimelogger
cargo build --release --locked
```

The executable is in `target/release/` (`rtimelogger.exe` on Windows). To install it in Cargo's binary directory:

```bash
cargo install --path . --locked
```

If the package is published to crates.io, it can also be installed with:

```bash
cargo install rtimelogger --locked
```

### Arch Linux

Where the AUR package is available:

```bash
yay -S rtimelogger
# or
paru -S rtimelogger
```

### Homebrew

Where the Homebrew formula is available:

```bash
brew tap umpire274/tap
brew install rtimelogger
```

### Debian and Ubuntu

Download the appropriate `.deb` package for your architecture. Substitute its actual filename below.

```bash
sudo dpkg -i ./rtimelogger_0.9.2_amd64.deb
sudo apt --fix-broken install
```

### Release archives

For Linux and macOS, extract the archive for your architecture and place the executable in a directory on your `PATH`. For example, with the Linux x86-64 archive:

```bash
tar -xvf rtimelogger-0.9.2-x86_64-unknown-linux-gnu.tar.gz
sudo install -m 755 rtimelogger-x86_64-unknown-linux-gnu/rtimelogger /usr/local/bin/rtimelogger
```

On macOS, use the `x86_64-apple-darwin` archive for Intel or `aarch64-apple-darwin` for Apple Silicon. On Windows, extract the ZIP and add the directory containing `rtimelogger.exe` to your user or system `PATH`.

## Quick start

Initialize the configuration and database.

```bash
rtimelogger init
```

Record a working day and view the current month.

```bash
rtimelogger add 2026-09-04 --pos O --in 09:00 --lunch 30 --out 17:30
rtimelogger list
```

Check the database path and information with:

```bash
rtimelogger db --info
```

Show monthly statistics for a date range.

```bash
rtimelogger stats --from 2026-01-01 --to 2026-12-31
```

Use `rtimelogger --version` to check the installed version and `rtimelogger <command> --help` for command options.

## Configuration

The configuration file is `rtimelogger.conf`. By default it is stored in `~/.rtimelogger/` on Linux and macOS, and in `%APPDATA%\rtimelogger\` on Windows.

Example configuration:

```yaml
database: /home/user/.rtimelogger/rtimelogger.sqlite
default_position: O
min_work_duration: 8h
lunch_window: 12:30-14:00
min_duration_lunch_break: 30
max_duration_lunch_break: 90
separator_char: "-"
show_weekday: None
```

The `database` value selects the SQLite file. The `min_work_duration` value sets the contractual work time used in statistics. Supported weekday display modes are `None`, `Short`, `Medium` and `Long`.

```bash
rtimelogger config --print
rtimelogger config --check
rtimelogger config --edit
rtimelogger config --edit --editor vim
rtimelogger config --migrate
```

Override the configured database for a command with the global `--db` option.

```bash
rtimelogger --db /custom/path/rtimelogger.sqlite db --info
```

```powershell
rtimelogger.exe --db C:\Data\rtimelogger.sqlite db --info
```

## Position codes

| Code | Name | Meaning |
| --- | --- | --- |
| `O` | Office | Work from the office |
| `R` | Remote | Remote work |
| `C` | On-site | Work at a customer site |
| `M` | Mixed | Multiple work locations on the same date |
| `H` | Paid Leave | Personal paid leave |
| `S` | Sick Leave | Sick leave |
| `N` | National Holiday | National public holiday |
| `L` | Local Holiday | Local or municipal public holiday |

Codes can be entered in uppercase or lowercase. `H`, `S`, `N` and `L` are day markers and do not require IN/OUT times. Statistics classify a working date with multiple work locations as `M` and count it once.

## Recording and editing

### Working sessions

Add a complete pair or record IN and OUT separately.

```bash
rtimelogger add 2026-09-04 --pos O --in 09:00 --lunch 30 --out 17:30
rtimelogger add 2026-09-07 --pos R --in 09:00
rtimelogger add 2026-09-07 --out 17:30
```

A date can contain several pairs. The interval between an OUT and the next IN is normally a non-working gap. Mark the preceding OUT with `--work-gap` to count the gap as working time.

```bash
rtimelogger add 2026-09-08 --pos O --in 09:00 --out 12:00 --work-gap
rtimelogger add 2026-09-08 --pos R --in 13:00 --out 17:30
```

Edit a selected pair or the last pair on a date.

```bash
rtimelogger add 2026-09-04 --edit --pair 1 --in 08:45 --out 17:45
rtimelogger add 2026-09-04 --edit --out 18:00
rtimelogger add 2026-09-08 --edit --pair 1 --no-work-gap
```

Attach notes when adding or editing a pair. Notes appear in the detailed view and do not affect time calculations.

```bash
rtimelogger add 2026-09-09 --pos R --in 09:00 --out 17:30 --notes "Planning"
rtimelogger add 2026-09-09 --edit --pair 1 --notes "Planning and review"
```

### Day markers

```bash
rtimelogger add 2026-09-10 --pos H
rtimelogger add 2026-09-11 --pos S
rtimelogger add 2026-12-25 --pos N
rtimelogger add 2027-06-29 --pos L
```

Sick leave can cover a range. Weekends, national and local holidays, and dates that already contain events are skipped.

```bash
rtimelogger add 2026-09-08 --pos S --to 2026-09-11
```

An existing holiday marker can be reclassified without losing its source or name. For example, change a national marker to a local one.

```bash
rtimelogger add 2027-06-29 --edit --pos L
```

### Deleting data

Deletion requires confirmation. Omit `--pair` to delete all events for a date.

```bash
rtimelogger del 2026-09-04 --pair 1
rtimelogger del 2026-09-04
```

## Viewing data

```bash
rtimelogger list
rtimelogger list --today
rtimelogger list --period 2026-09
rtimelogger list --period 2026-09-01:2026-09-30 --compact
rtimelogger list --period 2026-09-04 --details
rtimelogger list --period 2026-09-04 --events
```

The default view covers the current month. A period can be a year, month, date or a colon-separated range. The detailed view is available for today or a single date. The events view prints stored events.

## Statistics

The `stats` range is inclusive. Grouping defaults to `month`; choose `week` for ISO weeks or `year` for calendar years.

```bash
rtimelogger stats --from 2026-01-01 --to 2026-12-31
rtimelogger stats --from 2026-08-01 --to 2026-09-30 --group-by week
rtimelogger stats --from 2024-01-01 --to 2026-12-31 --group-by year
```

The time table shows expected, worked, paid-leave, sick-leave, national-holiday and local-holiday time, followed by recognized time and balance.

```text
recognized = worked + paid leave + sick leave + national holiday + local holiday
balance    = recognized - expected
```

A marker credits the configured contractual time on weekdays. Weekend markers receive no contractual minutes. A weekday without a record contributes expected time and no recognized time. Lunch and non-working gaps are excluded from worked time; working gaps are included.

The day-distribution table counts each recorded date once.

```text
worked_days = O + R + C + M
total_days  = O + R + C + M + H + S + N + L
```

`Avg/day` divides worked time by worked days. Marker days do not enter that average.

## Importing calendar days

Import accepts holiday markers `H`, `N` and `L`. Preview a file before importing it.

```bash
rtimelogger import --file holidays.csv --format csv --dry-run
rtimelogger import --file holidays.csv --format csv --source calendar
```

### CSV

Use a header row with `date,position,name`. Dates use `YYYY-MM-DD`. The name is stored as event metadata.

```csv
date,position,name
2027-01-01,N,Capodanno
2027-06-02,N,Festa della Repubblica
2027-06-29,L,SS Pietro e Paolo (patroni di Roma)
```

Quote names containing commas using standard CSV quoting.

### JSON

A JSON object with `days` or `holidays`, or a root array, is accepted. An omitted `position` defaults to `N`.

```json
{
  "days": [
    {
      "date": "2027-01-01",
      "position": "N",
      "name": "Capodanno"
    },
    {
      "date": "2027-06-29",
      "position": "L",
      "name": "SS Pietro e Paolo (patroni di Roma)"
    }
  ]
}
```

```bash
rtimelogger import --file holidays.json --format json --dry-run
rtimelogger import --file holidays.json --format json
```

Existing work events cause a conflict. The `--replace` option deletes work events on conflicting dates before inserting the holiday marker. Use it only after checking the preview. Existing holiday and sick-leave markers are preserved even with `--replace`. To change an existing holiday's category, use `add --edit --pos` as shown above.

## Backups and exports

Create a backup at a destination path. The source is the configured database or the one selected with `--db`.

```bash
rtimelogger backup --file /absolute/path/rtimelogger-backup.sqlite
rtimelogger backup --file /absolute/path/rtimelogger-backup.sqlite --compress
```

Compressed backups use ZIP. The command asks before overwriting an existing destination.

Export stored event data to CSV, JSON, XLSX or PDF. The output path must be absolute.

```bash
rtimelogger export --format xlsx --file /absolute/path/rtimelogger.xlsx --range 2026-09
```

`--range` accepts a year, month, date or colon-separated range. Omit it to export all events. Use `--force` to overwrite an existing output file.

## Database maintenance

```bash
rtimelogger db --info
rtimelogger db --check
rtimelogger db --vacuum
rtimelogger db --migrate
rtimelogger log --print
```

## Upgrading

For an existing database from 0.9.1, install the new executable, make a backup, then run the migration before using `L`.

```bash
rtimelogger db --info
rtimelogger backup --file /absolute/path/rtimelogger-before-0.9.2.sqlite
rtimelogger db --migrate
rtimelogger db --check
```

The migration preserves existing events and allows `L` in the position constraint. It does not automatically reclassify previously imported national holidays. Use `add <date> --edit --pos L` for a local holiday already stored as `N`.

Users upgrading from 0.7.x or earlier should first read the [0.7 to 0.8 upgrade guide](UPGRADE-0.7-to-0.8.md).

## Development

Run the Rust checks from the repository root.

```bash
cargo fmt --all -- --check
cargo test --all
cargo clippy --all-targets --all-features -- -D warnings
```

On Windows, the project also provides `dev_tools/build_check.ps1`.

## License

Released under the MIT License. See [LICENSE](LICENSE).
