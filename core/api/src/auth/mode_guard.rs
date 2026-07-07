use crate::error::AppError;
use senti_core::self_model::meta_state::UserTier;

/// Check that the user's tier allows access to the requested mode.
/// Called in each route handler before processing.
pub fn check_mode_access(
    user_tier:      &UserTier,
    required_mode:  &str,
) -> Result<(), AppError> {
    let allowed = match required_mode {
        "personal" => {
            // Personal endpoints: all tiers allowed
            // (business users can use personal features)
            true
        }
        "business" => {
            // Business endpoints: business + institutional only
            matches!(user_tier, UserTier::Business | UserTier::Institutional)
        }
        "institutional" => {
            // Institutional endpoints: institutional only
            matches!(user_tier, UserTier::Institutional)
        }
        _ => false,
    };

    if allowed {
        Ok(())
    } else {
        Err(AppError::Auth(format!(
            "Your account tier ({:?}) does not have access to {} endpoints. \
             Upgrade your account or contact your administrator.",
            user_tier, required_mode
        )))
    }
}
