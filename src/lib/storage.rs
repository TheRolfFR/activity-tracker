use std::path::PathBuf;

use chrono::Utc;

use crate::data::state::ActivityState;
use crate::data::activity::DayActivity;
use crate::data::file::DayActivityFile;

/// All activities loaded
pub(crate) struct WeekStorage;

impl WeekStorage {
    fn today_index() -> u32 {
        ActivityState::today_index()
    }
    fn path_activity_day(day_index: u32) -> PathBuf {
        std::env::temp_dir().join(format!("activity-tracker-{day_index}.json"))
    }
    fn path_activity_today() -> PathBuf {
        Self::path_activity_day(Self::today_index())
    }

    pub fn load_activity_day(day: u32) -> Option<DayActivity> {
        let path = Self::path_activity_day(day);

        DayActivityFile::open(path).and_then(|act_file| {
            if Utc::now().signed_duration_since(act_file.date).num_days() >= 6 {
                // Do not return record if older than 6 days
                None
            } else {
                Some(act_file.activity)
            }
        })
    }

    pub fn save(activity: DayActivity) {
        let path = Self::path_activity_today();
        let act_file = DayActivityFile {
            date: Utc::now(),
            activity,
        };
        act_file.save(path);
    }
}
