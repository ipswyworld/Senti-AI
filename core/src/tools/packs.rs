use super::schema::InstitutionPack;

pub struct PackInfo {
    pub pack: InstitutionPack,
    pub name: &'static str,
    pub description: &'static str,
    pub logo: &'static str,
    pub active: bool,
}

pub fn get_pack_info(pack: &InstitutionPack) -> PackInfo {
    match pack {
        InstitutionPack::Core => PackInfo {
            pack: InstitutionPack::Core,
            name: "Core Finance Pack",
            description: "Essential PAYE, VAT, TOT, and EMI calculators",
            logo: "shield-check",
            active: true,
        },
        InstitutionPack::Banking => PackInfo {
            pack: InstitutionPack::Banking,
            name: "Banking Institution Pack",
            description: "CAR, LCR, NIM, ECL (IFRS 9), and ALCO reporting tools",
            logo: "landmark",
            active: true,
        },
        InstitutionPack::Insurance => PackInfo {
            pack: InstitutionPack::Insurance,
            name: "Insurance Solvency Pack",
            description: "Loss ratio, combined ratio, claims development triangle, and solvency margin calculators",
            logo: "umbrella",
            active: true,
        },
        InstitutionPack::Sacco => PackInfo {
            pack: InstitutionPack::Sacco,
            name: "SACCO & Co-op Pack",
            description: "PAR aging, SASRA regulatory returns, dividend splitting, and member books",
            logo: "users-three",
            active: true,
        },
        InstitutionPack::Audit => PackInfo {
            pack: InstitutionPack::Audit,
            name: "Forensic Audit Pack",
            description: "Benford's Law analysis, duplicate payment scanner, and journal entry risk models",
            logo: "magnifying-glass-chart",
            active: true,
        },
        InstitutionPack::Corporate => PackInfo {
            pack: InstitutionPack::Corporate,
            name: "Enterprise Corporate Pack",
            description: "Business analytics, budget variance, and multi-currency cashflows",
            logo: "briefcase",
            active: true,
        },
        InstitutionPack::Personal => PackInfo {
            pack: InstitutionPack::Personal,
            name: "Personal Wealth Pack",
            description: "Budgeting and cash runway models for individuals",
            logo: "wallet",
            active: true,
        },
    }
}
