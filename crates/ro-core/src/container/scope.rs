use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use super::registry::ServiceRegistry;

#[derive(Clone)]
pub struct ServiceScope {
    registry: Arc<ServiceRegistry>,
    scoped_instances: Arc<RwLock<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>>,
}

impl ServiceScope {
    pub(crate) fn root(registry: Arc<ServiceRegistry>) -> Self {
        Self {
            registry,
            scoped_instances: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create child scope (request scope later)
    pub fn child(&self) -> Self {
        Self {
            registry: self.registry.clone(),
            scoped_instances: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn resolve<T>(&self) -> Arc<T>
    where
        T: Send + Sync + 'static,
    {
        let type_id = TypeId::of::<T>();

        let provider = self
            .registry
            .get(&type_id)
            .unwrap_or_else(|| panic!("Service not registered"));

        let instance = provider.provide(self);

        instance
            .downcast::<T>()
            .unwrap_or_else(|_| panic!("Service type mismatch"))
    }
}
