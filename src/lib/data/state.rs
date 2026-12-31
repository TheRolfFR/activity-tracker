use chrono::{Datelike, Local, NaiveTime, Timelike};

use crate::data::activity::DayActivity;
use crate::data::measure::MeasureDate;
use crate::data::stats::{DayStats, DurationStats};

#[derive(Debug, Default, Clone)]
pub struct DayState {
    pub activity: DayActivity,
    pub stats: DayStats,
}

#[derive(Debug, Clone)]
pub struct ActivityState {
    pub week_days: [Option<DayState>; 7],
    pub last_dow: u32
}

impl Default for ActivityState {
    fn default() -> Self {
        Self {
            week_days: Default::default(),
            last_dow: Self::today_index()
        }
    }
}

impl ActivityState {
    pub fn date() -> MeasureDate {
        Local::now().to_utc()
    }

    pub fn time() -> NaiveTime {
        Self::date().time().with_second(0).unwrap()
    }

    pub fn hour_minute() -> (u32, u32) {
        let time = Self::time();
        (time.hour(), time.minute())
    }

    pub(crate) fn today_index() -> u32 {
        Self::date().weekday().num_days_from_monday()
    }

    fn update(&mut self) {
        let today_dow = Self::today_index();

        if self.last_dow != today_dow {
            // new week here (I hope it will never happen)
            if today_dow < self.last_dow {
                *self = Default::default();
            } else {
                self.last_dow = today_dow;
            }
        }
    }

    pub fn edit_today(&mut self) -> &mut DayState {
        // Update last dow
        self.update();

        let today_dow = Self::today_index();

        {
            let opt_today = &mut self.week_days[today_dow as usize];
            if opt_today.is_none() {
                *opt_today = Some(Default::default());
            }
        };

        self.week_days[today_dow as usize].as_mut().expect("never None")
    }

    pub fn today(&self) -> Option<&DayState> {
        let today_dow = Self::today_index();
        self.week_days[today_dow as usize].as_ref()
    }

    pub fn week_duration(&self) -> DurationStats {
        let mut final_duraton = DurationStats::default();

        for opt_day in self.week_days.iter() {
            if let Some(day) = opt_day {
                let day_duration = day.stats.duration_stats;
                final_duraton += day_duration;
            }
        }

        final_duraton
    }
}
