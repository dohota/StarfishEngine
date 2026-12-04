//! Platform-independent input state. Input transitions live for one outer frame.
use bevy_app::{App, Plugin};
use bevy_ecs::prelude::Resource;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Key {
    W,
    A,
    S,
    D,
    Q,
    E,
    Up,
    Down,
    Left,
    Right,
    Space,
    Escape,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

#[derive(Default, Debug)]
struct Buttons {
    held: u64,
    pressed: u64,
    released: u64,
}
impl Buttons {
    fn set(&mut self, bit: u8, down: bool) {
        let mask = 1u64 << bit;
        let old = self.held & mask != 0;
        if down && !old {
            self.held |= mask;
            self.pressed |= mask;
        }
        if !down && old {
            self.held &= !mask;
            self.released |= mask;
        }
    }
    fn begin_frame(&mut self) {
        self.pressed = 0;
        self.released = 0;
    }
    fn release_all(&mut self) {
        self.released |= self.held;
        self.held = 0;
    }
}

#[derive(Resource, Debug)]
pub struct InputState {
    keys: Buttons,
    mouse: Buttons,
    pub focused: bool,
    /// Physical pixels, origin at top left. None before the first event.
    pub cursor: Option<[f64; 2]>,
    pub cursor_delta: [f64; 2],
    pub wheel: [f64; 2],
}
impl Default for InputState {
    fn default() -> Self {
        Self {
            keys: Buttons::default(),
            mouse: Buttons::default(),
            focused: true,
            cursor: None,
            cursor_delta: [0.0; 2],
            wheel: [0.0; 2],
        }
    }
}
impl InputState {
    pub fn begin_frame(&mut self) {
        self.keys.begin_frame();
        self.mouse.begin_frame();
        self.cursor_delta = [0.0; 2];
        self.wheel = [0.0; 2];
    }
    pub fn set_key(&mut self, key: Key, down: bool) {
        if self.focused || !down {
            self.keys.set(key as u8, down);
        }
    }
    pub fn set_mouse(&mut self, button: MouseButton, down: bool) {
        if self.focused || !down {
            self.mouse.set(button as u8, down);
        }
    }
    pub fn set_focus(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.keys.release_all();
            self.mouse.release_all();
            self.cursor = None;
            self.cursor_delta = [0.0; 2];
            self.wheel = [0.0; 2];
        }
    }
    pub fn move_cursor(&mut self, x: f64, y: f64) {
        if let Some([old_x, old_y]) = self.cursor {
            self.cursor_delta[0] += x - old_x;
            self.cursor_delta[1] += y - old_y;
        }
        self.cursor = Some([x, y]);
    }
    pub fn scroll(&mut self, x: f64, y: f64) {
        self.wheel[0] += x;
        self.wheel[1] += y;
    }
    pub fn pressed(&self, key: Key) -> bool {
        self.keys.held & (1 << key as u8) != 0
    }
    pub fn just_pressed(&self, key: Key) -> bool {
        self.keys.pressed & (1 << key as u8) != 0
    }
    pub fn just_released(&self, key: Key) -> bool {
        self.keys.released & (1 << key as u8) != 0
    }
    pub fn mouse_pressed(&self, b: MouseButton) -> bool {
        self.mouse.held & (1 << b as u8) != 0
    }
    pub fn mouse_just_pressed(&self, b: MouseButton) -> bool {
        self.mouse.pressed & (1 << b as u8) != 0
    }
    pub fn mouse_just_released(&self, b: MouseButton) -> bool {
        self.mouse.released & (1 << b as u8) != 0
    }
    pub fn axis(&self, negative: Key, positive: Key) -> f32 {
        self.pressed(positive) as u8 as f32 - self.pressed(negative) as u8 as f32
    }
}
pub struct InputPlugin;
impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InputState>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeat_and_frame_edges() {
        let mut i = InputState::default();
        i.set_key(Key::W, true);
        assert!(i.just_pressed(Key::W));
        i.begin_frame();
        i.set_key(Key::W, true);
        assert!(i.pressed(Key::W));
        assert!(!i.just_pressed(Key::W));
        i.set_key(Key::W, false);
        assert!(i.just_released(Key::W));
        assert!(!i.pressed(Key::W));
    }
    #[test]
    fn press_release_same_frame_and_focus() {
        let mut i = InputState::default();
        i.set_key(Key::W, true);
        i.set_key(Key::W, false);
        assert!(i.just_pressed(Key::W) && i.just_released(Key::W));
        i.set_key(Key::A, true);
        i.set_mouse(MouseButton::Left, true);
        i.set_focus(false);
        assert!(!i.pressed(Key::A) && i.just_released(Key::A));
        assert!(i.mouse_just_released(MouseButton::Left));
        i.set_key(Key::D, true);
        assert!(!i.pressed(Key::D));
    }
    #[test]
    fn cursor_and_wheel_accumulate() {
        let mut i = InputState::default();
        i.move_cursor(10., 20.);
        i.move_cursor(13., 24.);
        i.move_cursor(15., 21.);
        assert_eq!(i.cursor_delta, [5., 1.]);
        i.scroll(0., 1.);
        i.scroll(0., 2.);
        assert_eq!(i.wheel, [0., 3.]);
        i.begin_frame();
        assert_eq!(i.cursor_delta, [0.; 2]);
        assert_eq!(i.wheel, [0.; 2]);
    }
}
