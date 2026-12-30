use std::fs::File;
use std::io::Read;
use std::path::Path;

use chrono::DateTime;
use chrono::Utc;
use serde::Deserialize;
use serde::Serialize;

use crate::data::activity::DayActivity;

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct DayActivityFile {
    pub date: DateTime<Utc>,
    pub activity: DayActivity,
}

impl DayActivityFile {
    /// Try to load file and parse into struct
    pub fn open<P: AsRef<Path>>(path: P) -> Option<Self> {
        let mut file = File::open(path).ok()?;

        let mut buff = String::new();
        file.read_to_string(&mut buff).unwrap();

        serde_json::from_str::<Self>(&buff).ok()
    }

    /// Save current file to given path
    pub fn save<P: AsRef<Path>>(&self, path: P) {
        std::fs::write(
            path,
            serde_json::to_string_pretty(self).unwrap(),
        ).unwrap();
    }
}
