//! Team coordination records shared by every Teams client.
//!
//! The record types live here once: the store (this crate, `store` feature),
//! the control-protocol wire, and the window all use the same definitions
//! instead of mirror types. Nothing here depends on a terminal backend, GPUI,
//! or a transport; `sheprd-core-client` joins in phase 3.

pub mod types;

pub use types::{
    Acknowledgement, Author, ConfidenceLevel, DeliveryState, Finding, Member, Post,
    RecipientStatus, SessionTarget, Task, TaskState, Team,
};
