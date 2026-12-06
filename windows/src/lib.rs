//! **Bitig for Windows** (`bitig-windows`)
//!
//! Text Services Framework (TSF) text input processor that exposes the Rust
//! `bitig-core` engine as the system keyboard `Türkçe (Bitig)` on Windows 10/11.
//! Built as an in-process COM server (`bitig_tsf.dll`) registered with `regsvr32`.
#![cfg(windows)]
#![allow(non_snake_case)] // COM method names are dictated by the Windows SDK

mod candidate_window;
mod display_attribute;
mod dll;
mod edit_session;
mod globals;
mod langbar;
mod registration;
mod text_service;
