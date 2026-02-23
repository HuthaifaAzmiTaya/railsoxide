use super::app::Application;
use super::state::{ApplicationState, Environment};

/// Builder responsible for constructing
/// the RailsOxide application kernel.
pub struct ApplicationBuilder {
    environment: Environment,
}

impl Default for ApplicationBuilder {
    fn default() -> Self {
        Self {
            environment: Environment::Development,
        }
    }
}

impl ApplicationBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Select runtime environment.
    pub fn environment(mut self, env: Environment) -> Self {
        self.environment = env;
        self
    }

    /// Finalize boot process.
    pub fn build(self) -> Application {
        let state = ApplicationState::new(self.environment);

        Application::new(state)
    }
}
