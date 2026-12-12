use iced::Element;
use iced::widget::{button, column, text};

#[derive(Default)]
struct State {

}

#[derive(Debug, Clone)]
enum Message {

}

fn update(state: &mut State, message: Message) {

}

fn view(state: &State) -> Element<'_, Message> {

    column![

    ]
    .padding(10)
    .spacing(10)
    .into()
}

fn main() -> iced::Result {
    iced::run(update, view)
}
