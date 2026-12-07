//! Onde Code as an embeddable [`ed_acp::Profile`]: its prompt and tools ([`profile::OndeCode`]),
//! and its Onde sign-in ([`auth::sign_in`]), the shared browser flow from `ed-acp`.
//! The `onde-code` binary serves it over stdio; an app can host it in process instead.

pub mod auth;
pub mod profile;

pub use profile::{INFO, OndeCode};
