use std::time::SystemTime;

use group_files_contracts::{
    File,
    group_file_strategy::{FileGroup, GroupFileStrategy},
};
use jiff::{Timestamp, tz::TimeZone};

use crate::group_files::group_by;

const UNKNOWN_DATE_KEY: &str = "unknown_date";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DatePeriod {
    Day,
    #[default]
    Month,
    Year,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CreationDateGroupFiles {
    pub period: DatePeriod,
}

impl GroupFileStrategy for CreationDateGroupFiles {
    fn group(&self, files: Vec<File>) -> Vec<FileGroup> {
        let format = match self.period {
            DatePeriod::Day => "%Y-%m-%d",
            DatePeriod::Month => "%Y-%m",
            DatePeriod::Year => "%Y",
        };
        let time_zone = TimeZone::system();

        group_by(files, |file| {
            file.created_at
                .and_then(|time| date_key(time, &time_zone, format))
                .unwrap_or_else(|| UNKNOWN_DATE_KEY.to_owned())
        })
    }
}

fn date_key(time: SystemTime, time_zone: &TimeZone, format: &str) -> Option<String> {
    let timestamp = Timestamp::try_from(time).ok()?;

    Some(
        timestamp
            .to_zoned_datetime(time_zone.clone())
            .strftime(format)
            .to_string(),
    )
}
