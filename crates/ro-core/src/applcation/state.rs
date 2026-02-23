use std::sync::Arc;

/// Shared immutable application state.
///
/// Accessible across all framework layers.
/// Once created, this MUST never mutate.
#[derive(Clone)]
pub struct ApplicationState {
    inner: Arc<InnerState>,
}

struct InnerState {
    pub environment: Environment,
}

#[derive(Debug, Clone, Copy)]
pub enum Environment {
    Development,
    Test,
    Production,
}

impl ApplicationState {
    pub(crate) fn new(environment: Environment) -> Self {
        Self {
            inner: Arc::new(InnerState { environment }),
        }
    }

    pub fn environment(&self) -> Environment {
        self.inner.environment
    }
}
