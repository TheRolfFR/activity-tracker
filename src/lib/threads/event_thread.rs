use rdev::{listen, Event, EventType::*};
use crate::{data::{ONE_SECOND, records::Record}, throttle::Throttle};

pub fn event_thread<T>(mut callback: T) ->Result<(), String>
where T: FnMut(Record) + 'static {
    let mut record = Record::default();
    let mut evt_throttle = Throttle::new(ONE_SECOND, 1);

    listen(move |event: Event| {
        let modified = match event.event_type {
            KeyRelease(_) |
            ButtonRelease(_) |
            MouseMove { x: _, y: _ } |
            Wheel { delta_x: _, delta_y: _ } => false,
            KeyPress(_) => {
                record.inputs = record.inputs.saturating_add(1);
                true
            },
            ButtonPress(_) => {
                record.clicks = record.clicks.saturating_add(1);
                true
            }
        };

        if modified && evt_throttle.update() {
            callback(record);
            // reset
            record = Record::default();
        }
    }).map_err(|e| format!("error code: {e:?}"))
}
