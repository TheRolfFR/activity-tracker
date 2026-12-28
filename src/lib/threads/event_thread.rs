use rdev::{grab, Event, EventType::*};

pub enum EventType {
    Click,
    Input
}

pub fn event_thread<T>(callback: T) ->Result<(), String>
where T: Fn(EventType) + 'static {
    grab(move |event: Event| {
        match event.event_type {
            KeyRelease(_) |
            ButtonRelease(_) |
            MouseMove { x: _, y: _ } |
            Wheel { delta_x: _, delta_y: _ } => Some(event),
            KeyPress(_) => {
                callback(EventType::Click);
                Some(event)
            },
            ButtonPress(_) => {
                callback(EventType::Input);
                Some(event)
            }
        }
    }).map_err(|e| format!("{e:?}"))
}
