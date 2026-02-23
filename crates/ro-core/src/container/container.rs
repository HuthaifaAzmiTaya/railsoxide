use std::any::{Any, TypeId};
use std::sync::Arc;

use super::provider::{SingletonProvider, TransientProvider};
use super::registry::ServiceRegistry;
use super::scope::ServiceScope;

/// Central Dependency Injection container.
///
/// Owned by Application kernel.
pub struct ServiceContainer {
    registry: Arc<ServiceRegistry>,
}

impl ServiceContainer {
    pub fn new() -> Self {
        Self {
            registry: Arc::new(ServiceRegistry::new()),
        }
    }

    /// Register singleton service
    pub fn register_singleton<T, F>(&self, factory: F)
    where
        T: Send + Sync + 'static,
        F: Fn(&ServiceScope) -> T + Send + Sync + 'static,
    {
        let provider = SingletonProvider::new(move |scope| {
            Arc::new(factory(scope)) as Arc<dyn Any + Send + Sync>
        });

        self.registry.insert(
            TypeId::of::<T>(),
            Arc::new(provider),
        );
    }

    /// Register transient service
    pub fn register_transient<T, F>(&self, factory: F)
    where
        T: Send + Sync + 'static,
        F: Fn(&ServiceScope) -> T + Send + Sync + 'static,
    {
        let provider = TransientProvider::new(move |scope| {
            Arc::new(factory(scope)) as Arc<dyn Any + Send + Sync>
        });

        self.registry.insert(
            TypeId::of::<T>(),
            Arc::new(provider),
        );
    }

    /// Root scope
    pub fn scope(&self) -> ServiceScope {
        ServiceScope::root(self.registry.clone())
    }
}
