
use std::{thread, time::Duration};
use std::sync::mpsc::channel;

use activity_tracker_lib::data::ONE_SECOND;
use activity_tracker_lib::data::activity::MinuteActivity;
use activity_tracker_lib::data::state::ActivityState;
use activity_tracker_lib::throttle::Throttle;
use iced::{task::{Never, Sipper, sipper}, Subscription};
use activity_tracker_lib::threads::*;

use crate::state::MainMessage;

fn data_stream() -> impl Sipper<Never, MainMessage> {

    let (evt_schan, rs_rchan) = channel::<EventType>();
    let mut min_act = MinuteActivity::default();
    let mut time = ActivityState::time();
    let mut second_throttle = Throttle::new(ONE_SECOND, 1);

    let (record_schan, record_rchan) = channel::<DataMessage>();
    let (state_schan, state_rchan) = channel::<ActivityState>();

    sipper(async move |mut output| {
        let mut interval = tokio::time::interval(Duration::from_millis(100));

        thread::spawn(move || -> () {
            event_thread(move |evt| {
                evt_schan.send(evt).expect("Failed to send record message");
            }).expect("Failed to listen to events");
        });

        thread::spawn(move || -> () {
            data_thread(record_rchan, state_schan);
        });

        loop {
            interval.tick().await;

            if let Ok(act_state) =  state_rchan.try_recv() {
                // output.send(MainMessage::Payload(act_state)).await;
            }

            if let Ok(evt) = rs_rchan.try_recv() {
                match evt {
                    EventType::Click => min_act.clicks = min_act.clicks.saturating_add(1),
                    EventType::Input => min_act.inputs = min_act.inputs.saturating_add(1),
                };
            }

            if second_throttle.update() {
                record_schan.send(DataMessage::EventRecord((min_act, time))).expect("Failed to send record");
                min_act = Default::default();
                time = ActivityState::time();
            }
        }
    })
}

pub fn data_subscription() -> Subscription<MainMessage> {
    Subscription::run(data_stream)
}
