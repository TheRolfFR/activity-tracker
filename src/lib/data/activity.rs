use serde::{Deserialize, Serialize};
use serde_big_array::BigArray;

use crate::data::{measure::MeasureCount, records::{DayRecord, Record}};

pub type Adjusted = i32;

#[derive(Debug, Default, Copy, Clone, Serialize, Deserialize)]
pub struct MinuteActivity {
    pub clicks: MeasureCount,
    pub inputs: MeasureCount,
}

pub struct ActivityRate {
    pub clicks_per_minute: f64,
    pub inputs_per_minute: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct DayActivity {
    #[serde(with = "BigArray")]
    hours: [HourActivity; 24],
    adjusted: Adjusted,
}

impl DayActivity {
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

    pub fn update_measure(&mut self, min_act: MinuteActivity, hour: usize, minute: usize) {
        self.hours[hour].0[minute] = min_act;
    }

    pub fn update_ajusted(&mut self, adj: Adjusted) {
        self.adjusted = adj;
    }

    pub fn adjusted(&self) -> Adjusted {
        self.adjusted
    }
}
