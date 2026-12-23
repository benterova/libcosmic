// SPDX-License-Identifier: MPL-2.0

//! The widgets on a few pages, to test them with real touch events.
//!
//! `TOUCH_PAGE` selects the page. Each message is printed, so that a script can
//! compare what a tap, a drag or a long press did.

use cosmic::app::{Core, Settings, Task};
use cosmic::iced::{Color, Length, Size};
use cosmic::widget::{self, button, menu, segmented_button, settings};
use cosmic::{Element, executor};
use std::collections::HashMap;

fn main() -> cosmic::iced::Result {
    cosmic::app::run::<App>(Settings::default().size(Size::new(1024., 768.)), ())
}

#[derive(Clone, Debug)]
pub enum Message {
    Button(&'static str),
    Row(usize),
    Tab(segmented_button::Entity),
    CloseTab(segmented_button::Entity),
    TabMenu(segmented_button::Entity),
    Control(segmented_button::Entity),
    Toggle(bool),
    Check(bool),
    Radio(u8),
    Slider(u8),
    Spin(i32),
    Dropdown(usize),
    Input(String),
    Color(widget::color_picker::ColorPickerUpdate),
    Day(jiff::civil::Date),
    PrevMonth,
    NextMonth,
    Edit(widget::text_editor::Action),
    Surface(cosmic::surface::Action<Message>),
    Popover,
    Menu(Action),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    First,
    Second,
    Checked,
}

impl menu::Action for Action {
    type Message = Message;
    fn message(&self) -> Message {
        Message::Menu(*self)
    }
}

pub struct App {
    core: Core,
    page: String,
    last: String,
    tabs: segmented_button::SingleSelectModel,
    control: segmented_button::SingleSelectModel,
    toggled: bool,
    checked: bool,
    radio: u8,
    slider: u8,
    spin: i32,
    dropdown: Option<usize>,
    choices: Vec<String>,
    input: String,
    color: widget::ColorPickerModel,
    calendar: widget::calendar::CalendarModel,
    editor: widget::text_editor::Content,
    popover: bool,
}

fn empty() -> widget::RcElementWrapper<Message> {
    widget::RcElementWrapper::new(Element::from(widget::row::with_capacity(0)))
}

impl App {
    fn menu_items(&self) -> Vec<menu::Tree<Message>> {
        menu::items(&HashMap::new(), self.menu_entries())
    }

    fn menu_entries(&self) -> Vec<menu::Item<Action, &'static str>> {
        vec![
            menu::Item::Button("First entry", None, Action::First),
            menu::Item::CheckBox("Checked entry", None, self.checked, Action::Checked),
            menu::Item::Divider,
            menu::Item::Folder(
                "Submenu",
                vec![menu::Item::Button("Second entry", None, Action::Second)],
            ),
        ]
    }

    fn tabs_page(&self) -> Element<'_, Message> {
        widget::column::with_capacity(2)
            .spacing(24)
            .push(
                widget::tab_bar::horizontal(&self.tabs)
                    .button_height(48)
                    .button_spacing(8)
                    .on_activate(Message::Tab)
                    .on_close(Message::CloseTab)
                    .on_context(Message::TabMenu)
                    .on_surface_action(Message::Surface)
                    .window_id_maybe(self.core.main_window_id())
                    .context_menu(Some(menu::nav_context(
                        &HashMap::new(),
                        self.tabs.iter().map(|_| self.menu_entries()).collect(),
                    ))),
            )
            .push(
                widget::segmented_control::horizontal(&self.control).on_activate(Message::Control),
            )
            .into()
    }

    fn controls_page(&self) -> Element<'_, Message> {
        settings::section()
            .title("Controls")
            .add(settings::item(
                "Toggler",
                widget::toggler(self.toggled).on_toggle(Message::Toggle),
            ))
            .add(settings::item(
                "Checkbox",
                widget::checkbox(self.checked).on_toggle(Message::Check),
            ))
            .add(widget::radio(
                "Radio 1",
                1,
                Some(self.radio),
                Message::Radio,
            ))
            .add(widget::radio(
                "Radio 2",
                2,
                Some(self.radio),
                Message::Radio,
            ))
            .add(settings::item(
                "Slider",
                widget::slider(0..=100, self.slider, Message::Slider).width(300),
            ))
            .add(settings::item(
                "Spin",
                widget::spin_button(self.spin.to_string(), self.spin, 1, 0, 100, Message::Spin),
            ))
            .add(settings::item(
                "Dropdown",
                widget::dropdown(&self.choices, self.dropdown, Message::Dropdown),
            ))
            .add(
                widget::row::with_capacity(5)
                    .spacing(12)
                    .push(button::standard("Standard").on_press(Message::Button("standard")))
                    .push(button::text("Text").on_press(Message::Button("text")))
                    .push(
                        button::icon(widget::icon::from_name("edit-delete-symbolic"))
                            .on_press(Message::Button("icon")),
                    )
                    .push(button::link("Link").on_press(Message::Button("link")))
                    .push(
                        {
                            let popover = widget::popover(
                                button::standard("Popover").on_press(Message::Popover),
                            );
                            if self.popover {
                                popover.popup(
                                    widget::container(
                                        button::standard("Inside")
                                            .on_press(Message::Button("inside")),
                                    )
                                    .padding(24)
                                    .class(cosmic::theme::Container::Dialog(false)),
                                )
                            } else {
                                popover
                            }
                        }
                        .on_close(Message::Popover),
                    ),
            )
            .into()
    }

    fn list_page(&self) -> Element<'_, Message> {
        let mut strip = widget::row::with_capacity(20).spacing(8);
        for card in 0..20 {
            strip = strip.push(
                button::custom(widget::text::body(format!("Card {card}")))
                    .width(160)
                    .height(80)
                    .on_press(Message::Row(100 + card)),
            );
        }
        let mut list = widget::list_column().add(widget::scrollable::horizontal(strip));
        for row in 0..60 {
            list = list.add(
                button::custom(widget::text::body(format!("Row {row}")))
                    .width(Length::Fill)
                    .class(cosmic::theme::Button::MenuItem)
                    .on_press(Message::Row(row)),
            );
        }
        list.into()
    }

    fn text_page(&self) -> Element<'_, Message> {
        widget::column::with_capacity(4)
            .spacing(24)
            .push(widget::text_input("Placeholder", &self.input).on_input(Message::Input))
            .push(widget::selectable_text(
                "A long press selects a word of this text, and a menu offers to copy it.",
            ))
            .push(
                widget::text_editor::text_editor(&self.editor)
                    .height(200)
                    .on_action(Message::Edit),
            )
            .push(
                widget::context_menu(
                    button::standard("Context menu").on_press(Message::Button("context")),
                    Some(self.menu_items()),
                )
                .on_surface_action(Message::Surface),
            )
            .into()
    }

    fn pickers_page(&self) -> Element<'_, Message> {
        widget::row::with_capacity(2)
            .spacing(24)
            .push(
                self.color
                    .builder(Message::Color)
                    .reset_label("Reset")
                    .save_label("Save")
                    .cancel_label("Cancel")
                    .build("Recent", "Copy", "Copied"),
            )
            .push(widget::calendar(
                &self.calendar,
                Message::Day,
                || Message::PrevMonth,
                || Message::NextMonth,
                jiff::civil::Weekday::Monday,
            ))
            .into()
    }
}

impl cosmic::Application for App {
    type Executor = executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "org.cosmic.TouchGallery";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, (): ()) -> (Self, Task<Message>) {
        let mut tabs = segmented_button::Model::default();
        for tab in 0..12 {
            let entity = tabs.insert().text(format!("Tab {tab}")).closable().id();
            if tab == 0 {
                tabs.activate(entity);
            }
        }
        let control = segmented_button::Model::builder()
            .insert(|b| b.text("Left").activate())
            .insert(|b| b.text("Middle"))
            .insert(|b| b.text("Right"))
            .build();
        let app = App {
            core,
            page: std::env::var("TOUCH_PAGE").unwrap_or_else(|_| "controls".into()),
            last: String::new(),
            tabs,
            control,
            toggled: false,
            checked: false,
            radio: 1,
            slider: 20,
            spin: 5,
            dropdown: None,
            choices: (1..=20).map(|n| format!("Choice {n}")).collect(),
            input: "Some words here".into(),
            color: widget::ColorPickerModel::new("Hex", "RGB", None, Some(Color::WHITE)),
            calendar: widget::calendar::CalendarModel::now(),
            editor: widget::text_editor::Content::with_text(
                &"A line of text in the editor.\n".repeat(30),
            ),
            popover: false,
        };
        (app, Task::none())
    }

    fn header_start(&self) -> Vec<Element<'_, Message>> {
        vec![
            menu::bar(vec![menu::Tree::with_children(
                widget::RcElementWrapper::new(Element::from(menu::root("Menu"))),
                self.menu_items(),
            )])
            .window_id_maybe(self.core.main_window_id())
            .on_surface_action(Message::Surface)
            .into(),
        ]
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let mut name = format!("{message:?}");
        match message {
            Message::Surface(action) => {
                println!("Surface");
                return cosmic::task::message(cosmic::Action::Surface(action));
            }
            Message::Tab(entity) => {
                self.tabs.activate(entity);
                name = format!("Tab {}", self.tabs.text(entity).unwrap_or_default());
            }
            Message::CloseTab(entity) => {
                name = format!("Close {}", self.tabs.text(entity).unwrap_or_default());
                self.tabs.remove(entity);
            }
            Message::TabMenu(entity) => {
                name = format!("TabMenu {}", self.tabs.text(entity).unwrap_or_default());
            }
            Message::Control(entity) => {
                self.control.activate(entity);
                name = format!("Control {}", self.control.text(entity).unwrap_or_default());
            }
            Message::Toggle(on) => self.toggled = on,
            Message::Check(on) => self.checked = on,
            Message::Radio(value) => self.radio = value,
            Message::Slider(value) => self.slider = value,
            Message::Spin(value) => self.spin = value,
            Message::Dropdown(index) => self.dropdown = Some(index),
            Message::Input(ref text) => self.input.clone_from(text),
            Message::Day(day) => self.calendar.set_selected_visible(day),
            Message::PrevMonth => self.calendar.show_prev_month(),
            Message::NextMonth => self.calendar.show_next_month(),
            Message::Popover => self.popover = !self.popover,
            Message::Edit(action) => self.editor.perform(action),
            Message::Color(update) => {
                println!("{name}");
                self.last = name;
                return self.color.update(update);
            }
            Message::Button(_) | Message::Row(_) | Message::Menu(_) => {}
        }
        println!("{name}");
        self.last = name;
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let page = match self.page.as_str() {
            "tabs" => self.tabs_page(),
            "list" => self.list_page(),
            "text" => self.text_page(),
            "pickers" => self.pickers_page(),
            _ => self.controls_page(),
        };
        widget::column::with_capacity(2)
            .push(widget::text::body(&self.last))
            .push(
                widget::scrollable(widget::container(page).padding(24).width(Length::Fill))
                    .height(Length::Fill),
            )
            .into()
    }
}
