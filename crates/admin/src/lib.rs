//! Admin panels for Laravel for Rust apps, generated from their models and drawn with Atoll.
//! Preview: a design (docs/ADMIN.md) and a working skeleton.
//!
//! - [`schema`]: what the admin knows about a model ([`Resource`], [`Field`]).
//! - `scaffold` (feature `scaffold`): read `#[model]` structs, write handlers and routes.
//! - `screens` (feature `ui`, default): the Inertia pages `AdminIndex` and `AdminForm`.
//!
//! # Stability
//!
//! Experimental: may change in any release (docs/STABILITY.md).

pub mod schema;
pub use schema::{Field, FieldKind, Resource};

#[cfg(feature = "scaffold")]
pub mod scaffold;

#[cfg(feature = "ui")]
pub mod screens;
#[cfg(feature = "ui")]
pub use screens::{AdminForm, AdminIndex};
