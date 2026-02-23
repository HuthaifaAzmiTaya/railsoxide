use std::any::Any;
use std::sync::{Arc, RwLock};

use super::scope::ServiceScope;

/// Factory trait (sealed internally)
pub(crate) trait ServiceFactory: Send + Sync {
    fn provide(&self, scope: &ServiceScope) -> Arc<dyn Any + Send + Sync>;
}

/// Singleton provider
pub(crate) struct SingletonProvider {
    instance: RwLock<Option<Arc<dyn Any + Send + Sync>>>,
    factory: Arc<dyn Fn(&ServiceScope) -> Arc<dyn Any + Send + Sync> + Send + Sync>,
}

impl SingletonProvider {
    pub fn new<F>(factory: F) -> Self
    where
        F: Fn(&ServiceScope) -> Arc<dyn Any + Send + Sync>
        + Send
        + Sync
        + 'static,
    {
        Self {
            instance: RwLock::new(None),
            factory: Arc::new(factory),
        }
    }
}

impl ServiceFactory for SingletonProvider {
    fn provide(&self, scope: &ServiceScope) -> Arc<dyn Any + Send + Sync> {
        {
            let read = self.instance.read().unwrap();
            if let Some(instance) = &*read {
                return instance.clone();
            }
        }

        let mut write = self.instance.write().unwrap();

        if let Some(instance) = &*write {
            return instance.clone();
        }

        let created = (self.factory)(scope);
        *write = Some(created.clone());

        created
    }
}

/// Transient provider
pub(crate) struct TransientProvider {
    factory: Arc<dyn Fn(&ServiceScope) -> Arc<dyn Any + Send + Sync> + Send + Sync>,
}

impl TransientProvider {
    pub fn new<F>(factory: F) -> Self
    where
        F: Fn(&ServiceScope) -> Arc<dyn Any + Send + Sync>
        + Send
        + Sync
        + 'static,
    {
        Self {
            factory: Arc::new(factory),
        }
    }
}

impl ServiceFactory for TransientProvider {
    fn provide(&self, scope: &ServiceScope) -> Arc<dyn Any + Send + Sync> {
        (self.factory)(scope)
    }
}
