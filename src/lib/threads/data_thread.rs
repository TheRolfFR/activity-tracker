use std::sync::mpsc::{Receiver, Sender};

use chrono::{NaiveTime, Timelike};
use log::error;

use crate::data::activity::MinuteActivity;
use crate::data::state::{ActivityState, DayState};
use crate::storage::WeekStorage;
use crate::data::{ONE_MINUTE, ONE_SECOND};
use crate::throttle::Throttle;

pub enum DataMessage {
    EventRecord((MinuteActivity, NaiveTime)),
    Adjustement(i32)
}

pub fn data_thread(evt_rchan: Receiver<DataMessage>, evt_schan: Sender<ActivityState>) -> ! {
    let mut act_state = ActivityState::default();
    act_state.week_days.iter_mut().enumerate().for_each(|(weekday, day_state)| {
        if let Some(activity) = WeekStorage::load_activity_day(weekday as u32) {
            *day_state = Some(DayState {
                activity,
                ..Default::default()
            });
        }
    });

    // once per minute
    let mut file_throttle = Throttle::new(ONE_MINUTE, 1);
    let mut ui_throttle = Throttle::new(ONE_SECOND, 1);
    let min_timeout = ONE_MINUTE.min(ONE_SECOND);

    loop {
        let res_message = evt_rchan.recv_timeout(min_timeout);

        // diverge and converge
        if let Ok(message) = res_message {
            match message {
                DataMessage::EventRecord((min_act, time)) => {
                    act_state.edit_today().activity.update_minute(min_act, time.hour() as usize, time.minute() as usize);
                },
                DataMessage::Adjustement(adjusted) => {
                    act_state.edit_today().activity.update_ajusted(adjusted);
                }
            }
        }

        if ui_throttle.update() {
            if let Err(err) = evt_schan.send(act_state.clone()) {
                error!("Failed to send payload from data thread: {}", err);
            }
        }

        if file_throttle.update() && let Some(today) = act_state.today().as_ref() {
            WeekStorage::save(today.activity.clone());
        }
    }
}
