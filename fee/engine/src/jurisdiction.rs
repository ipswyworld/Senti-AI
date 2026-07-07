use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Jurisdiction {
    Global,
    Kenya,
    Uganda,
    Tanzania,
    Rwanda,
    Ethiopia,
    Nigeria,
    SouthAfrica,
}

impl Jurisdiction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Global => "Global",
            Self::Kenya => "Kenya",
            Self::Uganda => "Uganda",
            Self::Tanzania => "Tanzania",
            Self::Rwanda => "Rwanda",
            Self::Ethiopia => "Ethiopia",
            Self::Nigeria => "Nigeria",
            Self::SouthAfrica => "South Africa",
        }
    }
}
