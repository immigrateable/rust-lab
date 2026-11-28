//! Prove 2.2 (variant b)
//!
//! - For every T: `new() -> Stack<T>`, `push(&mut self, x: T)`, `pop(&mut self) -> Option<T>`,
//!   `peek(&self) -> Option<&T>`, `len(&self) -> usize`, `is_empty(&self) -> bool`.
//! - Only for T: Display: `render(&self) -> String`, bottom to top joined by " > ".
//!   An empty stack renders as "".

pub struct Stack<T> {
    items: Vec<T>,
}
