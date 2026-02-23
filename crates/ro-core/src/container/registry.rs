use std::any::TypeId;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use super::provider::ServiceFactory;

pub(crate) struct ServiceRegistry {
    providers: RwLock<HashMap<TypeId, Arc<dyn ServiceFactory>>>,
}

impl ServiceRegistry {
    pub fn new() -> Self {
        Self {
            providers: RwLock::new(HashMap::new()),
        }
    }

    pub fn insert(
        &self,
        id: TypeId,
        provider: Arc<dyn ServiceFactory>,
    ) {
        self.providers.write().unwrap().insert(id, provider);
    }

    pub fn get(
        &self,
        id: &TypeId,
    ) -> Option<Arc<dyn ServiceFactory>> {
        self.providers.read().unwrap().get(id).cloned()
    }
}
