use iced::widget::{button, column, text};
use iced::{Element, window};

#[derive(Default)]
struct State {}

#[derive(Debug, Clone)]
enum Message {}

fn update(state: &mut State, message: Message) {}

fn view(state: &State) -> Element<'_, Message> {
    column![].padding(10).spacing(10).into()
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
