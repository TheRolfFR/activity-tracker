use std::ops::AddAssign;

use chrono::{NaiveTime, TimeDelta};

use crate::data::FIVE_MINUTES;

#[derive(Debug, Clone, Copy)]
pub struct DayActivityDuration {
    pub from: NaiveTime,
    pub to: NaiveTime,
}

#[derive(Debug, Clone, Default, Copy, PartialEq)]
pub struct DurationStats {
    pub duration: TimeDelta,
    pub active_duration: TimeDelta
}

impl AddAssign for DurationStats {
    fn add_assign(&mut self, rhs: Self) {
        *self = Self {
            duration: self.duration + rhs.duration,
            active_duration: self.active_duration + rhs.active_duration,
        }
    }
}

#[derive(Debug, Clone)]
pub struct DayStats {
    pub activities: Vec<DayActivityDuration>,
    pub last_activity: Option<DayActivityDuration>,
    pub duration_stats: DurationStats
}

impl Default for DayStats {
    fn default() -> Self {
        Self {
            activities: vec![],
            last_activity: None,
            duration_stats: Default::default()
        }
    }
}

impl DayStats {
    fn update_duration(&self) -> TimeDelta {
        if self.last_activity.is_none() {
            return TimeDelta::zero();
        }

        // Find closest activity before 12h30
        let midday = NaiveTime::from_hms_opt(12, 30, 0).unwrap();
        let first_morning_act = self.activities.iter().find(|act| act.to <= midday);
        let last_morning_act = self.activities.iter().rev().find(|act| act.to <= midday);
        let morning_duration = match (first_morning_act, last_morning_act) {
            (Some(first), Some(last)) => last.to - first.from,
            _ => TimeDelta::zero()
        };

        let first_afternoon_act = self.activities.iter().find(|act| act.from > midday);
        let last_afternoon_act = self.activities.iter().rev().find(|act| act.from > midday);
        let afternoon_duration = match (first_afternoon_act, last_afternoon_act) {
            (Some(first), Some(last)) => last.to - first.from,
            _ => TimeDelta::zero()
        };

        morning_duration + afternoon_duration
    }

    pub(crate) fn update(&mut self, time: NaiveTime) -> DurationStats {
        match self.last_activity.as_mut() {
            Some(last_act) if (time - last_act.to) >= FIVE_MINUTES => {
                self.activities.push(*last_act);
                self.duration_stats.active_duration += last_act.to - last_act.from;

                // Replace last activity
                *last_act = DayActivityDuration {
                    from: time,
                    to: time,
                };
            },
            None => {
                // No active_duration change
                // Create last activity
                self.last_activity = Some(DayActivityDuration {
                    from: time,
                    to: time,
                });
            }
            Some(last_act) => {
                // retrieve previous last activity duration
                self.duration_stats.active_duration -= last_act.to - last_act.from;

                last_act.to = time;

                // Add last activity duration
                self.duration_stats.active_duration += last_act.to - last_act.from;
            }
        }

        self.duration_stats.active_duration = self.update_duration();

        self.duration_stats.clone()
    }
}
