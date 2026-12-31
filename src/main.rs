use std::collections::BTreeMap;

use activity_tracker_lib::data::state::ActivityState;
use chrono::NaiveTime;
use iced::widget::svg::{Handle, Svg};
use iced::widget::{center, column, container, mouse_area, operation, row, space, stack};
#[cfg(target_os = "windows")]
use iced::window::settings::platform::CornerPreference;
#[cfg(target_os = "windows")]
use iced::window::settings::PlatformSpecific;
use iced::{Background, Color, alignment, window};
use iced::{Fill, Shrink, Size, Subscription, Task, Vector};
use std::sync::LazyLock;

use iced_fluent_theme::{
    font::{self},
    BrandVariants, Theme,
};

mod component;
mod dates;
mod islands;
mod window_controls;
mod key_events;
mod state;
mod tray;

mod assets;

use crate::assets::{fonts::*, images::*};

use crate::islands::activity_bar::ActivityBar;
use crate::state::MainMessage;

use crate::key_events::data_subscription;
use crate::tray::{tray_icon, tray_subscription};
use crate::window_controls::WindowControls;

use crate::islands::activity_graphs::ActivityGraphs;
use crate::islands::header::main_header;

#[macro_export]
macro_rules! handle {
    ($name:ident, $svg:literal) => {
        static $name: LazyLock<Handle> =
            LazyLock::new(|| Handle::from_memory(include_bytes!(concat!($svg))));
    };
}

// Type alias to save specifying the theme every time
pub type Element<'a, Message> = iced::Element<'a, Message, iced_fluent_theme::Theme>;

pub fn version() -> String {
    format!("{}-{}-{}", env!("GIT_VERSION"), env!("GIT_HASH"), env!("GIT_DATE"))
}

fn main() -> iced::Result {
    let settings = iced::Settings {
        fonts: font::load(),
        antialiasing: true,
        default_font: REGULAR,
        ..Default::default()
    };

    let _tray_icon = tray_icon("Activity tracker", ICON);

    iced::daemon(MyApp::new, MyApp::update, MyApp::view)
        .subscription(|state| Subscription::batch([
            state.subscription(),
            tray_subscription(),
            data_subscription()
        ]))
        .settings(settings)
        .title(MyApp::title)
        .theme(MyApp::theme)
        .scale_factor(MyApp::scale_factor)
        .run()
}

struct MyApp {
    windows: BTreeMap<window::Id, Window>,
    activity_bar: ActivityBar,
    state: ActivityState,
    pub activity_graphs: ActivityGraphs,
}

#[derive(Debug)]
struct Window {
    title: String,
    current_scale: f32,
}

impl MyApp {
    fn new() -> (Self, Task<MainMessage>) {
        let segoe_ui_regular_task = iced::font::load(SEGOE_UI_REGULAR);
        let segoe_ui_light_task = iced::font::load(SEGOE_UI_LIGHT);
        let segoe_ui_semibold_task = iced::font::load(SEGOE_UI_SEMI_BOLD);
        let segoe_ui_bold_task = iced::font::load(SEGOE_UI_BOLD);

        let (_, open) = window::open(window::Settings {
            icon: Some(window::icon::from_file_data(ICON, Option::None).unwrap()),
            resizable: false,
            size: Size {
                width: 678.0,
                height: 529.0,
            },
            decorations: false,
            transparent: true,
            closeable: false,
            minimizable: true,
            #[cfg(target_os = "windows")]
            platform_specific: PlatformSpecific {
                skip_taskbar: true,
                corner_preference: CornerPreference::Round,
                ..Default::default()
            },
            ..window::Settings::default()
        });

        let activity_graphs = ActivityGraphs::new();

        (
            Self {
                windows: BTreeMap::new(),
                activity_graphs,
                state: ActivityState::default(),
                activity_bar: ActivityBar::new(),
            },
            Task::batch([
                segoe_ui_light_task.map(MainMessage::FontLoaded),
                segoe_ui_regular_task.map(MainMessage::FontLoaded),
                segoe_ui_semibold_task.map(MainMessage::FontLoaded),
                segoe_ui_bold_task.map(MainMessage::FontLoaded),
                open.map(MainMessage::WindowOpened),
            ]),
        )
    }

    fn remove_window(&mut self, id: window::Id) -> Task<MainMessage> {
        self.windows.remove(&id);

        if self.windows.is_empty() {
            iced::exit()
        } else {
            Task::none()
        }
    }

    fn update(&mut self, message: MainMessage) -> Task<MainMessage> {
        match message {
            MainMessage::OpenWindow => {
                let Some(last_window) = self.windows.keys().last() else {
                    return Task::none();
                };

                window::position(*last_window)
                    .then(|last_position| {
                        let position =
                            last_position.map_or(window::Position::Default, |last_position| {
                                window::Position::Specific(last_position + Vector::new(20.0, 20.0))
                            });

                        let (_, open) = window::open(window::Settings {
                            position,
                            ..window::Settings::default()
                        });

                        open
                    })
                    .map(MainMessage::WindowOpened)
            }
            MainMessage::WindowOpened(id) => {
                let window = Window::new(self.windows.len() + 1);
                let focus_input = operation::focus(format!("input-{id}"));

                self.windows.insert(id, window);

                focus_input
            }
            MainMessage::FontLoaded(res) => {
                if res.is_err() {
                    eprintln!("failed to load font: {res:?}");
                }
                Task::none()
            }
            MainMessage::WindowClosed(id) => self.remove_window(id),
            MainMessage::TrayEvent(name) => match name.as_str() {
                "quit" => iced::exit(),
                "week_data" => {
                    dbg!("week_data");
                    Task::none()
                }
                "hide" => Task::batch(
                    self.windows
                        .iter()
                        .map(|w| iced::window::minimize(*w.0, true)),
                ),
                _ => Task::none(),
            },
            MainMessage::WindowDrag(id) => iced::window::drag(id),
            MainMessage::TrayIconClick => self
                .windows
                .iter()
                .next()
                .map(|w| {
                    let id = w.0.clone();
                    iced::window::is_minimized(id)
                        .then(move |is_minimized| iced::window::minimize(id, !is_minimized.unwrap_or(false)))
                            .chain(iced::window::gain_focus(id))
                })
                .unwrap_or_default(),
            MainMessage::WindowMaximize(id) => iced::window::is_maximized(id)
                .then(move |is_maximized| iced::window::maximize(id, !is_maximized)),
            MainMessage::WindowClose(id) | MainMessage::WindowMinimize(id) => {
                iced::window::minimize(id, true)
            },
            MainMessage::ActivityData(_, _) => {
                Task::none()
            },
            MainMessage::Payload(act_state) => {
                let (click_samples, input_samples) = match act_state.today() {
                    Some(today_state) => {
                        let today = ActivityState::date();

                        let sensor_samples = today_state.activity
                            .iter()
                            .filter(|(_,_,c,i)| *c > 0 || *i > 0)
                            .fold((vec![], vec![]), |(mut click_vec, mut input_vec), (h,m,c,i)| {
                                if c > 0 {
                                    click_vec.push((
                                        today.with_time(
                                            NaiveTime::from_hms_opt(h as u32, m as u32, 0).unwrap()
                                        ).unwrap(), c
                                    ))
                                }
                                if i > 0 {
                                    input_vec.push((
                                        today.with_time(
                                            NaiveTime::from_hms_opt(h as u32, m as u32, 0).unwrap()
                                        ).unwrap(), c
                                    ))
                                }
                                (click_vec, input_vec)
                            });

                        sensor_samples
                    },
                    None => (vec![], vec![])
                };
                self.state = act_state;

                self.activity_graphs.click_activity.set(click_samples.clone());
                self.activity_graphs.input_activity.set(input_samples.clone());
                self.activity_bar.set(
                    [click_samples, input_samples].concat()
                );
                // dbg!(day_state);
                Task::none()
            }
        }
    }

    fn view(&self, window_id: window::Id) -> Element<'_, MainMessage> {
        if let Some(window) = self.windows.get(&window_id) {
            center(window.view(window_id, self)).into()
        } else {
            space().into()
        }
    }

    fn title(&self, window: window::Id) -> String {
        self.windows
            .get(&window)
            .map(|window| window.title.clone())
            .unwrap_or_default()
    }

    fn theme(&self, _window: window::Id) -> Theme {
        Theme::light(Some(BrandVariants::DEFAULT))
    }

    fn scale_factor(&self, window: window::Id) -> f32 {
        self.windows
            .get(&window)
            .map(|window| window.current_scale)
            .unwrap_or(1.0)
    }

    fn subscription(&self) -> Subscription<MainMessage> {
        window::close_events().map(MainMessage::WindowClosed)
    }
}

handle!(GRADIENT_HANDLE, "../Images/orange_gradient.svg");

impl Window {
    fn new(count: usize) -> Self {
        Self {
            title: format!("Window_{count}"),
            current_scale: 1.0,
        }
    }

    fn view<'a>(&self, id: window::Id, app: &'a MyApp) -> Element<'a, MainMessage> {
        let drag_area =
            mouse_area(space().width(Fill).height(Fill)).on_press(MainMessage::WindowDrag(id));

        let top_window_controls = WindowControls::empty(id).with_minimize().with_close();

        let top_bar = row![drag_area, top_window_controls]
            .width(Fill)
            .height(Shrink);

        let gradient = Svg::new(GRADIENT_HANDLE.clone())
            .height(Fill)
            .width(Fill)
            .content_fit(iced::ContentFit::Fill);

        let today_duration = app.state.today().map(|ds| ds.stats.duration_stats.duration);
        let gradient_content = container(column![
                top_bar,
                container(column![
                    main_header(dates::today(), dates::format_duration(today_duration)),
                    app.activity_bar.view(),
                    app.activity_graphs.view(),
                ].width(Fill))
                .align_x(alignment::Horizontal::Left)
                .align_y(alignment::Vertical::Top)
                .style(|_| -> container::Style {
                    container::Style {
                        text_color: Color::WHITE.into(),
                        ..Default::default()
                    }
                })
                .height(Fill)
                .width(Fill)
            ])
            .align_x(alignment::Horizontal::Left)
            .align_y(alignment::Vertical::Top)
            .height(Fill)
            .width(Fill);

        let gradient_container = stack!(gradient, gradient_content);

        let black_column = container(crate::islands::left_bar::left_bar(&app.state))
            .style(|_| container::Style {
                background: Some(Background::Color(Color::BLACK)),
                ..Default::default()
            })
            .height(Fill)
            .width(107);

        container(row![black_column, gradient_container]).into()
    }
}
