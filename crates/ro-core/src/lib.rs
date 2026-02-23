//! RailsOxide Core Kernel
//!
//! This crate provides the application kernel powering
//! lifecycle, configuration, dependency injection,
//! and runtime management.

pub mod prelude;

pub use application::Application;

mod application;

// future modules
// mod config;
// mod container;
// mod lifecycle;
// mod runtime;
// mod plugin;
// mod environment;
// mod error;

mod internal {}
