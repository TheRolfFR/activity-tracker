use serde::{Deserialize, Serialize};
use serde_big_array::BigArray;

use crate::data::measure::MeasureCount;

pub type Adjusted = i32;

#[derive(Debug, Default, Copy, Clone, Serialize, Deserialize)]
/// Smallest unit of data stored with clicks keypresses for this minute
pub struct MinuteActivity {
    pub clicks: MeasureCount,
    pub inputs: MeasureCount,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
/// Larger unit of data compiling all 60 minutes activities
pub struct HourActivity(
    #[serde(with = "BigArray")]
    pub [MinuteActivity; 60]
);

impl Default for HourActivity {
    fn default() -> Self {
        let act: [MinuteActivity; 60] = [Default::default(); 60];
        HourActivity(act)
    }
}

impl HourActivity {
    fn not_null_sum(acc: (u32, u32), val: MeasureCount) -> (u32, u32) {
        if val > 0 { (acc.0 + val, acc.1 + 1u32) } else { acc }
    }

    /// Compute active activity rate for clicks and inputs per minute
    pub fn activity_rate(&self) -> (f64, f64) {
        let sums = self.0.iter().fold((
            (0u32, 0u32),
            (0u32, 0u32)
        ), |acc, cur| {
            (Self::not_null_sum(acc.0, cur.clicks),
             Self::not_null_sum(acc.1, cur.inputs))
        });

        let click_rate = f64::from(sums.0.0) / f64::from(sums.0.1.max(1));
        let input_rate = f64::from(sums.1.0) / f64::from(sums.1.1.max(1));

        (click_rate, input_rate)
    }
}

pub struct DayActivityIter<'a> {
    day: &'a DayActivity,
    index: usize,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
/// Largest unit of data stored with all 24 hours of activity + manual adjustment
pub struct DayActivity {
    #[serde(with = "BigArray")]
    hours: [HourActivity; 24],
    adjusted: Adjusted,
}

impl DayActivity {
    /// Provides entire day active activity rate for clicks and inputs per minute
    pub fn activity_rate(&self) -> (f64, f64) {
        let sums = self.hours
            .iter()
            .map(|h| h.activity_rate())
            .fold((
                (0f64, 0u32),
                (0f64, 0u32)
            ), |mut acc, cur| {
                    if cur.0 > 0f64 {
                        acc.0.0 += cur.0;
                        acc.0.1 += 1;
                    }
                    if cur.1 > 0f64 {
                        acc.1.0 += cur.1;
                        acc.1.1 += 1;
                    }
                    acc
                }
            );

        let click_rate = sums.0.0 / f64::from(sums.0.1.max(1));
        let input_rate = sums.1.0 / f64::from(sums.1.1.max(1));

        (click_rate, input_rate)
    }

    /// Main edit entry for activity data, we override the current hour-minute value
    pub fn update_minute(&mut self, min_act: MinuteActivity, hour: usize, minute: usize) {
        self.hours[hour].0[minute] = min_act;
    }

    /// Also we edit the adjusted time
    pub fn update_ajusted(&mut self, adj: Adjusted) {
        self.adjusted = adj;
    }

    /// We can only get it there
    pub fn adjusted(&self) -> Adjusted {
        self.adjusted
    }

    pub fn iter(&self) -> DayActivityIter<'_> {
        DayActivityIter { day: self, index: 0 }
    }
}

impl Iterator for DayActivityIter<'_> {
    type Item = (usize, usize, MeasureCount, MeasureCount);

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= 24 * 60 {
            return None;
        }

        let hour = self.index / 60;
        let minute = self.index % 60;
        self.index += 1;

        let activity = &self.day.hours[hour].0[minute];
        Some((hour, minute, activity.clicks, activity.inputs))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = 24 * 60 - self.index;
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for DayActivityIter<'_> {}
