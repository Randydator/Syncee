use super::gui::GuiMessage;
use crate::types::SyncConfig;
use iced::Alignment;
use iced::Element;
use iced::Font;
use iced::Length;
use iced::widget::Button;
use iced::widget::scrollable;
use iced::widget::{button, column, row, text, text_input};

fn create_button<'a>() -> Button<'a, GuiMessage> {
    return button("New")
        .on_press(GuiMessage::CreateNewTestConfiguration(
            ("From Create Button").to_owned(),
        ))
        .into();
}

pub fn draw_list_item(list_item: &SyncConfig) -> Element<'_, GuiMessage> {
    let title_text = text(&list_item.title).size(16).font(Font {
        weight: iced::font::Weight::Bold,
        ..Font::DEFAULT
    });
    let desc_text = text(&list_item.description).size(12);

    let info_column = column![title_text, desc_text].spacing(4);

    let time_str = list_item.last_synced.format("%Y-%m-%d %H:%M").to_string();
    let time_text = text(time_str).size(11);

    row![
        info_column.width(Length::Fill), // Takes up available space
        time_text,
        button("Sync Now")
            .on_press(GuiMessage::SendLog(format!(
                "Pressed Sync Now for: {}",
                list_item.id
            )))
            .padding(6)
    ]
    .spacing(15)
    .align_y(Alignment::Center)
    .padding(10)
    .into()
}

// from https://docs.iced.rs/iced/widget/text_input/index.html for now till I understand it
struct State {
    content: String,
}
#[derive(Debug, Clone)]
enum Message {
    ContentChanged(String),
}

pub fn draw_list_ui<'a, T, F>(
    title: &'a str,
    items: &'a [T],
    item_drawer: F,
) -> Element<'a, GuiMessage>
where
    F: Fn(&'a T) -> Element<'a, GuiMessage>,
{
    let mut list_column = column![
        text(title).size(28),
        create_button(),
        text_input("placeholder", "") // Look at https://docs.iced.rs/iced/widget/text_input/index.html. I think I might need some GuiMessage::UpdateInputText? But so far that is for UI to Backend.
                                      // so I guess maybe a new one for UI updates only? Define that in gui, there have UiUpdate::Update_Input and that changes does  Message::ContentChanged(content) => { state.content = content;  }
                                      // Maybe I can do it in here as well idk. it's 1:18, need to sleep
    ]
    .spacing(15);

    // Iterate over whatever slice of items is passed in
    for item in items {
        list_column = list_column.push(item_drawer(item));
    }

    scrollable(list_column).into()
}
