//! Dependency Injection Kernel
//!
//! Provides typed service registration and resolution.

mod container;
mod provider;
mod registry;
mod scope;

pub use container::ServiceContainer;
pub use scope::ServiceScope;
