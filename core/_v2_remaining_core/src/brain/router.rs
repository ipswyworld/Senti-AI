use crate::brain::classifier::RequestClass;
use crate::types::Intent;

/// Routes a classified request to the correct execution path.
/// Called after classification, before FEE or ML.
pub enum Route {
    /// Run FEE immediately, skip swarm + ML
    DirectFee,
    /// Load memory, skip swarm
    MemoryLookup,
    /// Full swarm + ML path
    Advisory,
    /// Session only, minimal memory
    Conversational,
}

pub fn determine(class: &RequestClass, intent: &Intent) -> Route {
    match class {
        RequestClass::Simple => {
            if intent.requires_fee() {
                Route::DirectFee
            } else {
                Route::Conversational
            }
        }
        RequestClass::Memory      => Route::MemoryLookup,
        RequestClass::Advisory    => Route::Advisory,
        RequestClass::Conversational => Route::Conversational,
    }
}
