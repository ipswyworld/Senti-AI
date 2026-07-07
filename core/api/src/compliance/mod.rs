pub mod watchlist;
pub mod evidence;
pub mod handlers;

pub use handlers::{
    record_consent, get_user_consent, create_legal_hold,
    set_retention_policy, get_retention_policy,
};
