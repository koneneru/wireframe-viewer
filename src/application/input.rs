use winit::{
    event::{
        ElementState, MouseButton, MouseScrollDelta,
        WindowEvent::{self, CursorMoved},
    },
    keyboard::{KeyCode, PhysicalKey},
};

const PIXELS_PER_SCROLL_STEP: f64 = 120.0;
const MAX_SCROLL_STEPS: f32 = 20.0;

/// A semantic input operation independent of the windowing backend.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum InputCommand {
    Orbit { dx: f32, dy: f32 },
    Pan { dx: f32, dy: f32 },
    Zoom { steps: f32 },
    ToggleProjection,
    ResetView,
}

/// Track pointer buttons, modifiers, and cursor movement.
#[derive(Debug, Default)]
pub(super) struct InputState {
    cursor_position: Option<(f64, f64)>,

    left_pressed: bool,
    middle_pressed: bool,
    shift_pressed: bool,
}

impl InputState {
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// Clears transient input state after focust or lifecycle changes.
    pub(super) fn reset(&mut self) {
        *self = Self::default();
    }

    /// Transleates an operating system invents into a semantic command.
    pub(super) fn handle_event(&mut self, event: &WindowEvent) -> Option<InputCommand> {
        match event {
            WindowEvent::CursorMoved { position, .. } => self.cursor_moved(position.x, position.y),

            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = *state == ElementState::Pressed;

                match button {
                    MouseButton::Left => {
                        self.left_pressed = pressed;
                    }
                    MouseButton::Middle => {
                        self.middle_pressed = pressed;
                    }
                    _ => {}
                }

                None
            }

            WindowEvent::ModifiersChanged(modifiers) => {
                self.shift_pressed = modifiers.state().shift_key();

                None
            }

            WindowEvent::MouseWheel { delta, .. } => Self::scroll_command(delta),

            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::KeyP) => Some(InputCommand::ToggleProjection),
                    PhysicalKey::Code(KeyCode::KeyR) => Some(InputCommand::ResetView),
                    _ => None,
                }
            }

            WindowEvent::Focused(false) => {
                self.reset();
                None
            }

            WindowEvent::CursorLeft { .. } => {
                self.reset();
                None
            }

            _ => None,
        }
    }

    /// Converts absolute cursor coordinates into a drag operation.
    fn cursor_moved(&mut self, x: f64, y: f64) -> Option<InputCommand> {
        if !x.is_finite() || !y.is_finite() {
            self.cursor_position = None;
            return None;
        }

        let (previous_x, previous_y) = self.cursor_position.replace((x, y))?;

        let dx = (x - previous_x) as f32;
        let dy = (y - previous_y) as f32;

        if !dx.is_finite() || !dy.is_finite() || (dx == 0.0 && dy == 0.0) {
            return None;
        }

        if self.middle_pressed || (self.left_pressed && self.shift_pressed) {
            return Some(InputCommand::Pan { dx, dy });
        }

        if self.left_pressed {
            return Some(InputCommand::Orbit { dx, dy });
        }

        None
    }

    /// Normalizes line-based and pixel-based scrolling.
    fn scroll_command(delta: &MouseScrollDelta) -> Option<InputCommand> {
        let steps = match delta {
            MouseScrollDelta::LineDelta(_, y) => *y,

            MouseScrollDelta::PixelDelta(position) => (position.y / PIXELS_PER_SCROLL_STEP) as f32,
        };

        if !steps.is_finite() || steps == 0.0 {
            return None;
        }

        Some(InputCommand::Zoom {
            steps: steps.clamp(-MAX_SCROLL_STEPS, MAX_SCROLL_STEPS),
        })
    }
}
