// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: MPL-2.0

//! Subscribe to common application keyboard shortcuts.

use iced::{Event, Subscription, event, keyboard};
use iced_core::keyboard::key::Named;
use iced_futures::event::listen_raw;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Escape,
    FocusNext,
    FocusPrevious,
    Fullscreen,
    Search,
}

/// Whether a key closes what is open above the window, such as a menu: Escape, and in tablet mode
/// also the back gesture, which arrives as Alt and the left arrow.
#[must_use]
pub fn is_dismiss(event: &Event) -> bool {
    is_key(event, Named::Escape, None) || is_back(event)
}

/// The back gesture of a tablet. Never true outside of tablet mode.
#[must_use]
pub fn is_back(event: &Event) -> bool {
    crate::config::tablet_mode() && is_back_key(event)
}

fn is_back_key(event: &Event) -> bool {
    is_key(event, Named::ArrowLeft, Some(keyboard::Modifiers::ALT))
}

fn is_key(event: &Event, named: Named, with: Option<keyboard::Modifiers>) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(key),
            modifiers,
            ..
        }) if *key == named && with.is_none_or(|with| *modifiers == with)
    )
}

#[cold]
pub fn subscription() -> Subscription<Action> {
    listen_raw(|event, status, _| {
        if event::Status::Ignored != status {
            return None;
        }

        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(key),
                modifiers,
                ..
            }) => match key {
                Named::Tab if !modifiers.control() => {
                    return Some(if modifiers.shift() {
                        Action::FocusPrevious
                    } else {
                        Action::FocusNext
                    });
                }

                Named::Escape => {
                    return Some(Action::Escape);
                }

                Named::F11 => {
                    return Some(Action::Fullscreen);
                }

                _ => (),
            },
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Character(c),
                modifiers,
                ..
            }) if c == "f" && modifiers.control() => {
                return Some(Action::Search);
            }

            _ => (),
        }

        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pressed(named: Named, modifiers: keyboard::Modifiers) -> Event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(named),
            modified_key: keyboard::Key::Named(named),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })
    }

    #[test]
    fn only_alt_and_the_left_arrow_are_the_back_gesture() {
        use keyboard::Modifiers;
        assert!(is_back_key(&pressed(Named::ArrowLeft, Modifiers::ALT)));
        assert!(!is_back_key(&pressed(Named::ArrowLeft, Modifiers::empty())));
        assert!(!is_back_key(&pressed(
            Named::ArrowLeft,
            Modifiers::ALT | Modifiers::SHIFT
        )));
        assert!(!is_back_key(&pressed(Named::ArrowRight, Modifiers::ALT)));
        assert!(is_dismiss(&pressed(Named::Escape, Modifiers::empty())));
    }
}
