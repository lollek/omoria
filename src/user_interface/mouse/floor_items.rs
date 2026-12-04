use crate::user_interface::mouse::{
    MouseButton, MouseEvent, MouseEventKind, MouseTarget, SidebarPanel,
};

fn click_description(
    event: MouseEvent,
    target: Option<MouseTarget>,
    floor_item_position: impl FnOnce(i32) -> Option<(i64, i64)>,
    describe_at: impl FnOnce(i64, i64) -> Option<String>,
) -> Option<String> {
    if event.kind != MouseEventKind::Click(MouseButton::Left) {
        return None;
    }
    let Some(MouseTarget::Sidebar {
        panel: SidebarPanel::FloorItems,
        index,
    }) = target
    else {
        return None;
    };
    let (y, x) = floor_item_position(index)?;
    describe_at(y, x)
}

#[cfg(test)]
mod test_adapters {
    use std::sync::Mutex;

    struct State {
        position: (i64, i64),
        description: String,
        prompt: Option<String>,
        refreshes: usize,
    }

    static STATE: Mutex<Option<State>> = Mutex::new(None);

    pub(super) struct ResetState;

    impl Drop for ResetState {
        fn drop(&mut self) {
            *STATE.lock().expect("floor-item click test lock poisoned") = None;
        }
    }

    pub(super) fn configure(position: (i64, i64), description: &str) -> ResetState {
        *STATE.lock().expect("floor-item click test lock poisoned") = Some(State {
            position,
            description: description.to_owned(),
            prompt: None,
            refreshes: 0,
        });
        ResetState
    }

    pub(super) fn position_for_panel_row(row: i32) -> Option<(i64, i64)> {
        assert_eq!(row, 2);
        STATE
            .lock()
            .expect("floor-item click test lock poisoned")
            .as_ref()
            .map(|state| state.position)
    }

    pub(super) fn describe_at(y: i64, x: i64) -> Option<String> {
        let (position, description) = {
            let state = STATE.lock().expect("floor-item click test lock poisoned");
            let state = state.as_ref().expect("click test state was not configured");
            (state.position, state.description.clone())
        };
        assert_eq!((y, x), position);
        Some(description)
    }

    pub(super) fn show_prompt(description: &str) {
        STATE
            .lock()
            .expect("floor-item click test lock poisoned")
            .as_mut()
            .expect("click test state was not configured")
            .prompt = Some(description.to_owned());
    }

    pub(super) fn refresh() {
        STATE
            .lock()
            .expect("floor-item click test lock poisoned")
            .as_mut()
            .expect("click test state was not configured")
            .refreshes += 1;
    }

    pub(super) fn result() -> (Option<String>, usize) {
        let state = STATE.lock().expect("floor-item click test lock poisoned");
        let state = state.as_ref().expect("click test state was not configured");
        (state.prompt.clone(), state.refreshes)
    }
}

#[cfg(test)]
fn floor_item_position_for_panel_row(row: i32) -> Option<(i64, i64)> {
    test_adapters::position_for_panel_row(row)
}

#[cfg(not(test))]
fn floor_item_position_for_panel_row(row: i32) -> Option<(i64, i64)> {
    crate::user_interface::sidebar::current_floor_item_position_for_panel_row(row)
}

#[cfg(test)]
fn describe_at(y: i64, x: i64) -> Option<String> {
    test_adapters::describe_at(y, x)
}

#[cfg(not(test))]
fn describe_at(y: i64, x: i64) -> Option<String> {
    crate::player_action::describe_at_global(y, x)
}

#[cfg(test)]
fn show_prompt_overlay(description: &str) {
    test_adapters::show_prompt(description);
}

#[cfg(not(test))]
fn show_prompt_overlay(description: &str) {
    super::hover::show_prompt_overlay(description);
}

#[cfg(test)]
fn refresh() {
    test_adapters::refresh();
}

#[cfg(not(test))]
fn refresh() {
    crate::ncurses::refresh();
}

fn handle_click(event: MouseEvent, target: Option<MouseTarget>) {
    if let Some(description) = click_description(
        event,
        target,
        floor_item_position_for_panel_row,
        describe_at,
    ) {
        show_prompt_overlay(&description);
        refresh();
    }
}

pub(super) fn register() {
    super::register_handler(handle_click);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::compute_layout;
    use crate::user_interface::viewport::calculate_viewport;
    use serial_test::serial;

    struct ResetMouseState;

    impl Drop for ResetMouseState {
        fn drop(&mut self) {
            super::super::MOUSE_EVENTS
                .lock()
                .expect("mouse event queue lock poisoned")
                .clear();
            super::super::MOUSE_HANDLERS
                .lock()
                .expect("mouse handler lock poisoned")
                .clear();
        }
    }

    fn reset_mouse_state() -> ResetMouseState {
        let reset = ResetMouseState;
        super::super::MOUSE_EVENTS
            .lock()
            .expect("mouse event queue lock poisoned")
            .clear();
        super::super::MOUSE_HANDLERS
            .lock()
            .expect("mouse handler lock poisoned")
            .clear();
        reset
    }

    #[test]
    fn clicking_a_floor_item_entry_shows_its_full_look_description() {
        let event = MouseEvent {
            row: 32,
            col: 90,
            kind: MouseEventKind::Click(MouseButton::Left),
        };
        let description = click_description(
            event,
            Some(MouseTarget::Sidebar {
                panel: SidebarPanel::FloorItems,
                index: 2,
            }),
            |row| {
                assert_eq!(row, 2);
                Some((14, 23))
            },
            |y, x| {
                assert_eq!((y, x), (14, 23));
                Some("You see a long-sword (2d5) (+3,+4).".to_owned())
            },
        );

        assert_eq!(
            description.as_deref(),
            Some("You see a long-sword (2d5) (+3,+4).")
        );
    }

    #[test]
    fn separators_overflow_non_left_clicks_and_other_targets_are_ignored() {
        let event = MouseEvent {
            row: 30,
            col: 90,
            kind: MouseEventKind::Click(MouseButton::Left),
        };
        let target = |index| {
            Some(MouseTarget::Sidebar {
                panel: SidebarPanel::FloorItems,
                index,
            })
        };
        for index in [0, 1, 4] {
            assert_eq!(
                click_description(
                    event,
                    target(index),
                    |row| match row {
                        2 => Some((14, 23)),
                        _ => None,
                    },
                    |_, _| panic!("non-entry rows must not show item descriptions"),
                ),
                None
            );
        }
        assert_eq!(
            click_description(
                MouseEvent {
                    kind: MouseEventKind::Click(MouseButton::Right),
                    ..event
                },
                target(2),
                |_| panic!("non-left clicks must not resolve a row"),
                |_, _| panic!("non-left clicks must not describe an item"),
            ),
            None
        );
        assert_eq!(
            click_description(
                event,
                Some(MouseTarget::Sidebar {
                    panel: SidebarPanel::Inventory,
                    index: 2,
                }),
                |_| panic!("other panel clicks must not resolve a floor item"),
                |_, _| panic!("other panel clicks must not describe a floor item"),
            ),
            None
        );
    }

    #[test]
    #[serial]
    fn registered_click_dispatch_shows_a_prompt_without_adding_a_message() {
        let _reset = reset_mouse_state();
        let _test_state = test_adapters::configure((14, 23), "You see a long-sword (2d5) (+3,+4).");
        let _message_state = crate::message::tests::TestState::new();
        let messages = crate::message::capture_messages();

        super::super::register_item_click_handler();
        let layout = compute_layout(35, 150);
        let floor_items = layout.floor_items.unwrap();
        let viewport = calculate_viewport(layout.map.unwrap(), 0, 0, 66, 198);
        super::super::C_mouse_event_push(
            floor_items.row + 2,
            floor_items.col + 1,
            ncurses::BUTTON1_CLICKED as libc::c_ulong,
        );

        assert_eq!(super::super::dispatch_pending_events(layout, viewport), 1);
        assert_eq!(
            test_adapters::result(),
            (Some("You see a long-sword (2d5) (+3,+4).".to_owned()), 1)
        );
        assert!(
            messages.messages().is_empty(),
            "click-to-look must not append to message history"
        );
    }
}
