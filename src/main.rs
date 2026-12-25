mod ui_widgets;
mod ec_control;

use iced::widget::{column, row};
use iced::{Element, Length, window};
use ui_widgets::ui_card;
use ec_control::HardwareTemperatures;

#[derive(Default)]
struct State {
    temps: Option<HardwareTemperatures>,
    error: Option<String>
}

#[derive(Debug, Clone)]
enum Message {
    Refresh
}

fn update(_state: &mut State, _message: Message) {

}

fn view(_state: &State) -> Element<'_, Message> {
    let left_column = column![ui_card("Temperatures")]
        .width(Length::Fill)
        .spacing(10);

    let right_column = column![]
        .width(Length::Fill)
        .spacing(10);

    row![left_column, right_column]
        .spacing(10)
        .padding(10)
        .width(Length::Fill)
        .into()
}

fn main() -> iced::Result {
    iced::application(State::default, update, view)
        .title("Msi Hardware Controller")
        .window(window::Settings {
            icon: window::icon::from_file_data(
                include_bytes!("../assets/processor-icon.png"),
                None,
            )
            .ok(),
            platform_specific: window::settings::PlatformSpecific {
                application_id: "msi-hardware-controller".to_string(),
                ..Default::default()
            },
            ..Default::default()
        })
        .run()
}
