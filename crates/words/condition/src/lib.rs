// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Parse conditions with [`read`] and write a canonical expression with [`spell`].
//! [`Choices`] maps names to values. [`Space`] describes the states the switches can reach.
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

pub use choices::{choice_value, folded, Choices};
pub use held::{ALTERNATIVES, TESTS, VARIABLES};
pub use read::{check, read, read_doubted, Fault, Named};
pub use space::{Space, Stepped};
pub use spell::{choices_respelled, renamed, spell};
