use std::sync::Arc;

use super::builder::ApplicationBuilder;
use super::state::ApplicationState;

/// Core framework kernel.
///
/// Owns runtime + global state.
/// Everything boots through this.
pub struct Application {
    state: Arc<ApplicationState>,
}

impl Application {
    /// Entry point.
    pub fn builder() -> ApplicationBuilder {
        ApplicationBuilder::new()
    }

    pub(crate) fn new(state: ApplicationState) -> Self {
        Self {
            state: Arc::new(state),
        }
    }

    /// Access shared application state.
    pub fn state(&self) -> Arc<ApplicationState> {
        Arc::clone(&self.state)
    }

    /// Boot and run application runtime.
    ///
    /// Temporary minimal runtime.
    /// Later delegated to lifecycle/runtime modules.
    pub fn run(self) {
        self.start_runtime();
    }

    fn start_runtime(self) {
        // Runtime abstraction boundary.
        //
        // Later:
        // lifecycle::bootstrap()
        // plugin initialization
        // http server
        // worker systems

        println!(
            "RailsOxide starting in {:?} mode...",
            self.state.environment()
        );

        // placeholder event loop
        std::thread::park();
    }
}
