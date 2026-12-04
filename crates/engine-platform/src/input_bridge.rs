//! The only place translating Starfish events into engine input state.
use engine_input::{InputState, Key, MouseButton as Mouse};
use starfish_we::{Event, KeyCode, MouseButton};
fn key(k: KeyCode) -> Option<Key> {
    Some(match k {
        KeyCode::KeyW => Key::W,
        KeyCode::KeyA => Key::A,
        KeyCode::KeyS => Key::S,
        KeyCode::KeyD => Key::D,
        KeyCode::KeyQ => Key::Q,
        KeyCode::KeyE => Key::E,
        KeyCode::ArrowUp => Key::Up,
        KeyCode::ArrowDown => Key::Down,
        KeyCode::ArrowLeft => Key::Left,
        KeyCode::ArrowRight => Key::Right,
        KeyCode::Space => Key::Space,
        KeyCode::Escape => Key::Escape,
        _ => return None,
    })
}
fn mouse(b: MouseButton) -> Option<Mouse> {
    Some(match b {
        MouseButton::Left => Mouse::Left,
        MouseButton::Right => Mouse::Right,
        MouseButton::Middle => Mouse::Middle,
        MouseButton::Back => Mouse::Back,
        MouseButton::Forward => Mouse::Forward,
        _ => return None,
    })
}
pub fn apply_input_event(input: &mut InputState, event: &Event) {
    match event {
        Event::KeyDown { key: k, .. } => {
            if let Some(k) = key(*k) {
                input.set_key(k, true);
            }
        }
        Event::KeyUp { key: k, .. } => {
            if let Some(k) = key(*k) {
                input.set_key(k, false);
            }
        }
        Event::MouseDown { button } => {
            if let Some(b) = mouse(*button) {
                input.set_mouse(b, true);
            }
        }
        Event::MouseUp { button } => {
            if let Some(b) = mouse(*button) {
                input.set_mouse(b, false);
            }
        }
        Event::MouseMoved { x, y } => input.move_cursor(*x, *y),
        Event::MouseWheel { delta_x, delta_y } => input.scroll(*delta_x, *delta_y),
        Event::FocusLost => input.set_focus(false),
        Event::FocusGained => input.set_focus(true),
        _ => {}
    }
}
