// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The language a description, its records and a tool's messages write a condition in (`docs/CONDITIONS.md`): one
//! reader, one writer, and what a condition means within the states a mod's switches reach.
//!
//! ```
//! use stave_condition::{read, spell, Choices, Named};
//!
//! let mut choices = Choices::default();
//! choices.insert("hair", vec![("Short".into(), 0), ("Long".into(), 1)]);
//! choices.insert("hat", vec![("on".into(), 1), ("off".into(), 0)]);
//! let when = read("not (hair is Short or hat)", &choices, &Named::new()).unwrap();
//! assert_eq!(spell(&when, &choices).as_deref(), Some("hair is Long and not hat"));
//! ```

mod choices;
pub mod draw;
pub mod figure;
mod held;
mod look;
mod read;
pub mod record;
mod space;
mod spell;
pub mod words;

pub use choices::{choice_value, Choices};
pub use held::{ALTERNATIVES, TESTS, VARIABLES};
pub use read::{read, read_doubted, Fault, Named};
pub use space::{Space, Stepped};
pub use spell::{choices_respelled, renamed, spell};
