use crate::Message;
use iced::widget::{column, container, rule, text};
use iced::{Border, Color, Element, Font, Length, Theme, font};

pub fn ui_card(title: &str) -> Element<'_, Message> {
    container(
        iced::widget::column![
            text(title)
                .size(16)
                .font(Font {
                    weight: font::Weight::Bold,
                    ..Font::DEFAULT
                }),
            rule::horizontal(1),
            column![].height(120),
        ]
            .spacing(10),
    )
        .padding(14)
        .width(Length::Fill)
        .style(|_theme: &Theme| container::Style {
            background: Some(Color::from_rgb8(0x23, 0x26, 0x29).into()),
            border: Border {
                color: Color::from_rgb8(0x3b, 0x40, 0x45),
                width: 1.0,
                radius: 6.0.into(),
            },
            ..Default::default()
        })
        .into()
}