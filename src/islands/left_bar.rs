use std::str::FromStr;

use activity_tracker_lib::data::state::ActivityState;
use iced::{Radians, border};
use iced::gradient::Linear;
use iced::{Border, Color, Length, alignment::Vertical, border::Radius};
use iced::widget::{Column, column, container, row, space};
use iced::widget::{button::{self, Button}, text, image};
use iced_core::{image::FilterMethod, text::LineHeight};

use crate::Element;
use crate::assets::fonts::{REGULAR, SEMIBOLD};
use crate::state::MainMessage;
use crate::component::labelled_stat;
use crate::dates;

fn top_logo<'a>() -> Element<'a, MainMessage> {
    let image_icon = image("Images/icon.png").width(24).filter_method(FilterMethod::Linear);
    let title = text("Activity\nTracker").size(14).color(Color::WHITE).font(SEMIBOLD);

    row![
        image_icon,
        title,
    ].spacing(10).align_y(Vertical::Center).into()
}

fn week_stats<'a>(state: &ActivityState) -> Element<'a, MainMessage> {
    let button_text = text("Stats")
        .size(12).color(Color::WHITE).font(REGULAR)
        .line_height(LineHeight::Absolute(21.into()))
        .center()
        .width(Length::Fill);

    let button_background_solid = container(button_text)
        .style(|_| container::Style {
            background: Some(iced::Background::Color(Color::from_rgb8(0x2d, 0x2d, 0x2d))),
            border: border::rounded(2),
            ..Default::default()
        }).height(Length::Fill)
        .width(Length::Fill);

    let linear = Linear::new(Radians::PI)
        .add_stop(0., Color::BLACK.scale_alpha(0.09))
        .add_stop(0.1, Color::WHITE.scale_alpha(0.1))
        .add_stop(1., Color::WHITE.scale_alpha(0.1));

    let button_background_gradient = container(button_background_solid)
        .style(move |_| container::Style {
            background: Some(iced::Background::Gradient(iced::Gradient::Linear(linear))),
            border: border::rounded(3),
            ..Default::default()
        })
        .padding(1)
        .width(Length::Fill)
        .height(21);

    let week_dur = state.week_duration().duration;

    column![
        labelled_stat::labbeled_stat("Semaine".into(), dates::format_duration(Some(week_dur))),

        Button::new(button_background_gradient).width(Length::Fill).style(|_, _| button::Style {
            background: Some(iced::Background::Color(Color::from_str("#2d2d2d").unwrap())),
            text_color: Color::WHITE,
            border: Border {
                width: 1.0f32,
                color: Color::from_rgba8(255, 255, 255, 0.1),
                radius: Radius::new(3),
            },
            ..Default::default()
        }).height(21).padding(0)
    ].spacing(6).into()
}

pub (crate) fn left_bar<'a>(state: &ActivityState) -> Element<'a, MainMessage> {
    let weekdays = dates::weekdays();
    let wd_durs = state.week_days.clone().map(|opt_ds| opt_ds.map(|ds| ds.stats.duration_stats.duration));
    let wd_durs_str = wd_durs.into_iter().map(dates::format_duration);

    column![
        top_logo(),
        space::Space::new().height(20),

        Column::with_children(
            weekdays.into_iter().zip(wd_durs_str).map(|(wd,dur)| {
                labelled_stat::labbeled_stat(wd, dur).into()
            })
        ).spacing(6),

        space::vertical(),

        week_stats(state),
    ].padding(12).into()
}
