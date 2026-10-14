use crate::model::{AppRole, CatalogUser};
use crate::store::StoreError;

pub fn can_mutate(user: &CatalogUser) -> bool {
    matches!(user.role, AppRole::Owner | AppRole::Operator)
}

pub fn can_delete_project(user: &CatalogUser) -> bool {
    user.role == AppRole::Owner
}

pub fn require_mutate(user: &CatalogUser) -> Result<(), StoreError> {
    if can_mutate(user) {
        Ok(())
    } else {
        Err(StoreError::Conflict("viewer cannot mutate".into()))
    }
}

pub fn require_delete(user: &CatalogUser) -> Result<(), StoreError> {
    if can_delete_project(user) {
        Ok(())
    } else {
        Err(StoreError::Conflict("only owner can delete projects".into()))
    }
}
