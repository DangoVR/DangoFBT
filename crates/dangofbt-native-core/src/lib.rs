//! Shared process-wide native runtime substrate with zero `nsh-*` dependencies.
//!
//! All `ext/*` Native Shell modules (`dangofbt-native`, `dangofbt-viewport-nshm`,
//! `dangofbt-steamvr-nshm`, `dangofbt-devices-nshm`, `dangofbt-devtools-nshm`,
//! `dangofbt-desktop-nshm`) depend on this crate so they share one runtime singleton,
//! replay mailbox, Fluent i18n store, guide run clock, and platform hook registry without
//! circular dependencies or Cargo feature unification leakage.

#![cfg_attr(not(windows), forbid(unsafe_code))]

pub mod hooks;
pub mod i18n;
pub mod replay_mailbox;
pub mod runtime_singleton;
pub mod ui_prefs;
pub mod viewport_presenter;
pub mod wire_core;
