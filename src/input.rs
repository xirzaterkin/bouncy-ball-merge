//! Turns mouse and touch into one kind of event, so the rest of the game
//! does not need to know which one is used.

use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pointer {
    Press(Vec2),
    Move(Vec2),
    Release(Vec2),
    Cancel,
}

impl Pointer {
    /// The same event with its position changed by `f`.
    pub fn map(self, f: impl Fn(Vec2) -> Vec2) -> Self {
        match self {
            Pointer::Press(p) => Pointer::Press(f(p)),
            Pointer::Move(p) => Pointer::Move(f(p)),
            Pointer::Release(p) => Pointer::Release(f(p)),
            Pointer::Cancel => Pointer::Cancel,
        }
    }
}

#[derive(Default)]
pub struct Input {
    /// The finger we follow. Other fingers are ignored.
    finger: Option<u64>,
    /// Fingers that were already down in the last frame, used to spot new ones.
    known: Vec<u64>,
    /// A press and its release came in the same frame: the press is reported
    /// first and the release waits here for the next frame.
    late_release: Option<Vec2>,
}

impl Input {
    pub fn new() -> Self {
        // We read touches ourselves, so macroquad must not also turn them into mouse events.
        simulate_mouse_with_touch(false);
        Self::default()
    }

    /// The pointer event of this frame, in screen coordinates.
    pub fn poll(&mut self) -> Option<Pointer> {
        if let Some(pos) = self.late_release.take() {
            return Some(Pointer::Release(pos));
        }
        let touches = touches();
        let new_touch = self.find_new_touch(&touches);
        if let Some(id) = self.finger {
            Some(self.follow(id, &touches))
        } else if let Some(touch) = new_touch {
            if touch.phase == TouchPhase::Ended {
                self.late_release = Some(touch.position);
            } else {
                self.finger = Some(touch.id);
            }
            Some(Pointer::Press(touch.position))
        } else {
            mouse_event()
        }
    }

    /// On phones a press may share a frame with the move or release right after it, and
    /// then only the later one is visible. So a press is "a finger we have not seen yet",
    /// not "a touch in the Started phase".
    fn find_new_touch(&mut self, touches: &[Touch]) -> Option<Touch> {
        let new =
            touches.iter().find(|t| !self.known.contains(&t.id) && t.phase != TouchPhase::Cancelled).cloned();
        self.known = touches
            .iter()
            .filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))
            .map(|t| t.id)
            .collect();
        new
    }

    fn follow(&mut self, id: u64, touches: &[Touch]) -> Pointer {
        let event = match touches.iter().find(|t| t.id == id) {
            None => Pointer::Cancel,
            Some(t) => match t.phase {
                TouchPhase::Ended => Pointer::Release(t.position),
                TouchPhase::Cancelled => Pointer::Cancel,
                _ => Pointer::Move(t.position),
            },
        };
        if !matches!(event, Pointer::Move(_)) {
            self.finger = None;
        }
        event
    }
}

fn mouse_event() -> Option<Pointer> {
    let pos = Vec2::from(mouse_position());
    if is_mouse_button_pressed(MouseButton::Left) {
        Some(Pointer::Press(pos))
    } else if is_mouse_button_released(MouseButton::Left) {
        Some(Pointer::Release(pos))
    } else if is_mouse_button_down(MouseButton::Left) {
        Some(Pointer::Move(pos))
    } else {
        None
    }
}
