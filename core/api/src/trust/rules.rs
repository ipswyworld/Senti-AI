// core/api/src/trust/rules.rs
//
// Trust score decisions as pure functions: what a signal is worth, which band a score falls in, what a band may do.

use serde::Serialize;

pub const START_SCORE: i32 = 50;
/// Sign-ups from one coarse device in a day before it counts as a signal.
pub const SHARED_DEVICE_ACCOUNTS: i64 = 5;
/// Two countries within this many hours is faster than people normally travel.
pub const TRAVEL_WINDOW_HOURS: i64 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signal {
    BusinessEmail,
    DisposableEmail,
    RoleEmail,
    SharedDevice,
    ImpossibleTravel,
    KycCompleted,
    GoodMonth,
}

impl Signal {
    pub fn name(self) -> &'static str {
        match self {
            Signal::BusinessEmail => "business_email",
            Signal::DisposableEmail => "disposable_email",
            Signal::RoleEmail => "role_email",
            Signal::SharedDevice => "shared_device",
            Signal::ImpossibleTravel => "impossible_travel",
            Signal::KycCompleted => "kyc_completed",
            Signal::GoodMonth => "good_month",
        }
    }

    /// Points. SharedDevice is worth far less than the design note's -60: the fingerprint is browser family plus
    /// /24 network, and Kenyan mobile carriers put thousands of unrelated customers behind one such network.
    pub fn delta(self) -> i32 {
        match self {
            Signal::BusinessEmail => 10,
            Signal::DisposableEmail => -50,
            Signal::RoleEmail => -5,
            Signal::SharedDevice => -15,
            Signal::ImpossibleTravel => -15,
            Signal::KycCompleted => 40,
            Signal::GoodMonth => 2,
        }
    }
}

pub fn score(deltas_total: i64) -> i32 {
    (START_SCORE as i64 + deltas_total).clamp(0, 100) as i32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Band {
    /// Below 20: a person should look at it. Nothing suspends an account automatically.
    Review,
    /// 20 to 39: must pass a human check at sign-up, smaller AI allowance.
    Low,
    Normal,
    Trusted,
}

pub fn band(score: i32) -> Band {
    match score {
        i32::MIN..=19 => Band::Review,
        20..=39 => Band::Low,
        40..=69 => Band::Normal,
        _ => Band::Trusted,
    }
}

pub fn needs_challenge(b: Band) -> bool {
    matches!(b, Band::Review | Band::Low)
}

/// AI requests a day for a band, from the configured allowance for a normal account.
pub fn daily_ai_limit(b: Band, normal_limit: i64) -> i64 {
    match b {
        Band::Trusted => normal_limit * 2,
        Band::Normal => normal_limit,
        Band::Low => (normal_limit / 5).max(1),
        Band::Review => (normal_limit / 25).max(1),
    }
}

const DISPOSABLE_DOMAINS: &[&str] = &[
    "10minutemail.com", "10minutemail.net", "20minutemail.com", "burnermail.io", "discard.email", "dispostable.com",
    "dropmail.me", "emailondeck.com", "fakeinbox.com", "fakemail.net", "getairmail.com", "getnada.com",
    "grr.la", "guerrillamail.com", "guerrillamail.net", "guerrillamail.org", "guerrillamailblock.com",
    "inboxkitten.com", "mail-temp.com", "mailcatch.com", "maildrop.cc", "mailinator.com", "mailnesia.com",
    "mailsac.com", "minutemail.com", "mintemail.com", "mohmal.com", "moakt.com", "mytemp.email", "sharklasers.com",
    "spam4.me", "spamgourmet.com", "temp-mail.io", "temp-mail.org", "tempail.com", "tempmail.com", "tempmail.net",
    "tempmailo.com", "tempr.email", "throwawaymail.com", "trashmail.com", "trashmail.net", "yopmail.com",
    "yopmail.fr", "yopmail.net",
];
const PUBLIC_DOMAINS: &[&str] = &[
    "gmail.com", "googlemail.com", "yahoo.com", "yahoo.co.uk", "ymail.com", "hotmail.com", "outlook.com", "live.com",
    "msn.com", "icloud.com", "me.com", "aol.com", "proton.me", "protonmail.com", "gmx.com", "zoho.com", "mail.com",
];
const ROLE_NAMES: &[&str] = &["admin", "info", "sales", "support", "contact", "office", "hello", "noreply", "no-reply", "test"];

/// What an email address says about a sign-up. A free mailbox is neutral: most small businesses here use one.
pub fn email_signals(email: &str) -> Vec<Signal> {
    let email = email.trim().to_ascii_lowercase();
    let Some((local, domain)) = email.rsplit_once('@') else { return Vec::new() };
    if local.is_empty() || !domain.contains('.') {
        return Vec::new();
    }
    // A subdomain of a disposable provider (x.mailinator.com) is the same provider.
    let is_in = |list: &[&str]| list.iter().any(|d| domain == *d || domain.ends_with(&format!(".{d}")));
    if is_in(DISPOSABLE_DOMAINS) {
        return vec![Signal::DisposableEmail];
    }
    let mut out = Vec::new();
    if !is_in(PUBLIC_DOMAINS) {
        out.push(Signal::BusinessEmail);
    }
    if ROLE_NAMES.contains(&local.split('+').next().unwrap_or(local)) {
        out.push(Signal::RoleEmail);
    }
    out
}

pub fn impossible_travel(previous: Option<&str>, minutes_since: i64, current: &str) -> bool {
    previous.is_some_and(|p| !p.eq_ignore_ascii_case(current)) && (0..TRAVEL_WINDOW_HOURS * 60).contains(&minutes_since)
}

/// A two-letter country from a CDN header. "XX" (unknown) and "T1" (Tor) are not places.
pub fn country(value: &str) -> Option<String> {
    let v = value.trim().to_ascii_uppercase();
    (v.len() == 2 && v.chars().all(|c| c.is_ascii_alphabetic()) && v != "XX").then_some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_stays_in_range() {
        assert_eq!(score(0), 50);
        assert_eq!(score(-500), 0);
        assert_eq!(score(500), 100);
    }

    #[test]
    fn bands_at_their_edges() {
        assert_eq!(band(0), Band::Review);
        assert_eq!(band(19), Band::Review);
        assert_eq!(band(20), Band::Low);
        assert_eq!(band(39), Band::Low);
        assert_eq!(band(40), Band::Normal);
        assert_eq!(band(69), Band::Normal);
        assert_eq!(band(70), Band::Trusted);
    }

    #[test]
    fn emails() {
        assert_eq!(email_signals("jane@acme.co.ke"), vec![Signal::BusinessEmail]);
        assert_eq!(email_signals("jane@gmail.com"), vec![]);
        assert_eq!(email_signals("x@Mailinator.com"), vec![Signal::DisposableEmail]);
        assert_eq!(email_signals("x@eu.mailinator.com"), vec![Signal::DisposableEmail]);
        assert_eq!(email_signals("info@acme.co.ke"), vec![Signal::BusinessEmail, Signal::RoleEmail]);
        assert_eq!(email_signals("notmailinator.com"), vec![]);
        // A look-alike ending is not the provider.
        assert_eq!(email_signals("a@mymailinator.com"), vec![Signal::BusinessEmail]);
    }

    #[test]
    fn a_shared_network_alone_never_triggers_a_challenge() {
        let s = score(i64::from(Signal::SharedDevice.delta()) + i64::from(Signal::BusinessEmail.delta()));
        assert!(!needs_challenge(band(s)));
        assert!(needs_challenge(band(score(i64::from(Signal::DisposableEmail.delta())))));
    }

    #[test]
    fn travel() {
        assert!(impossible_travel(Some("KE"), 30, "US"));
        assert!(!impossible_travel(Some("KE"), 30, "ke"));
        assert!(!impossible_travel(Some("KE"), 600, "US"));
        assert!(!impossible_travel(None, 5, "US"));
    }

    #[test]
    fn countries() {
        assert_eq!(country("ke").as_deref(), Some("KE"));
        assert_eq!(country("XX"), None);
        assert_eq!(country("T1"), None);
        assert_eq!(country("Kenya"), None);
    }

    #[test]
    fn allowances_never_reach_zero() {
        assert_eq!(daily_ai_limit(Band::Normal, 500), 500);
        assert_eq!(daily_ai_limit(Band::Trusted, 500), 1000);
        assert_eq!(daily_ai_limit(Band::Low, 500), 100);
        assert_eq!(daily_ai_limit(Band::Review, 10), 1);
    }
}
