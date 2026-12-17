use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Location {
    Office,          // O
    Remote,          // R
    Holiday,         // H
    NationalHoliday, // N
    LocalHoliday,    // L
    OnSite,          // C (Customer)
    Mixed,           // M
    SickLeave,       // S
}

impl Location {
    pub fn code(&self) -> &str {
        match self {
            Location::Office => "O",
            Location::Remote => "R",
            Location::Holiday => "H",
            Location::NationalHoliday => "N",
            Location::LocalHoliday => "L",
            Location::OnSite => "C",
            Location::Mixed => "M",
            Location::SickLeave => "S",
        }
    }

    /// Convert enum → DB string
    pub fn to_db_str(&self) -> &str {
        self.code()
    }

    /// Convert DB string → enum
    pub fn from_db_str(s: &str) -> Option<Self> {
        match s {
            "O" => Some(Location::Office),
            "R" => Some(Location::Remote),
            "H" => Some(Location::Holiday),
            "N" => Some(Location::NationalHoliday),
            "L" => Some(Location::LocalHoliday),
            "C" => Some(Location::OnSite),
            "M" => Some(Location::Mixed),
            "S" => Some(Location::SickLeave),
            _ => None,
        }
    }

    /// Helper: convert input code from CLI (lowercase or uppercase)
    pub fn from_code(code: &str) -> Option<Self> {
        Location::from_db_str(&code.to_uppercase())
    }

    /// Calendar holidays are stored as a single marker for the date.
    pub fn is_holiday_marker(&self) -> bool {
        matches!(
            self,
            Self::Holiday | Self::NationalHoliday | Self::LocalHoliday
        )
    }

    /// Human-readable label for printing
    pub fn label(&self) -> &'static str {
        match self {
            Location::Office => "Office",
            Location::Remote => "Remote",
            Location::Holiday => "Holiday",
            Location::NationalHoliday => "National Holiday",
            Location::LocalHoliday => "Local Holiday",
            Location::OnSite => "On-site (Client)",
            Location::Mixed => "Mixed",
            Location::SickLeave => "Sick Leave",
        }
    }

    /// ANSI color code used when printing in list mode
    pub fn color(&self) -> &'static str {
        match self {
            Location::Office => "\x1b[34m",               // blue
            Location::Remote => "\x1b[36m",               // cyan
            Location::Holiday => "\x1b[45;97;1m",         // magenta bg, white bold
            Location::NationalHoliday => "\x1b[41;97;1m", // red bg, white bold
            Location::LocalHoliday => "\x1b[48;2;11;79;56;38;2;255;255;255m",
            Location::OnSite => "\x1b[33m",          // yellow
            Location::Mixed => "\x1b[35m",           // purple
            Location::SickLeave => "\x1b[100;37;1m", // bright black bg, white bold
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_holiday_code_and_style() {
        let local = Location::LocalHoliday;
        assert_eq!(local.code(), "L");
        assert_eq!(Location::from_db_str("L"), Some(local));
        assert_eq!(Location::from_code("l"), Some(local));
        assert!(local.is_holiday_marker());
        assert_eq!(local.label(), "Local Holiday");
        assert_eq!(local.color(), "\x1b[48;2;11;79;56;38;2;255;255;255m");
        assert!(!Location::SickLeave.is_holiday_marker());
    }
}
