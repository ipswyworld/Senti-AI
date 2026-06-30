-- migrations/20250101000014_pharmacy_clinic_verticals.sql

-- ═══════════════════════════════════════════════════════════════
-- NHIF SCHEMES + BILLING FRAMEWORK
-- Shared by both pharmacy and clinic verticals
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS nhif_schemes (
    scheme_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    scheme_code     TEXT        NOT NULL,
    scheme_name     TEXT        NOT NULL,
    coverage_type   TEXT        NOT NULL DEFAULT 'inpatient', -- inpatient|outpatient|both
    copay_percent   NUMERIC(5,2) NOT NULL DEFAULT 0,
    max_annual      NUMERIC(18,2),
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, scheme_code)
);

INSERT INTO nhif_schemes (tenant_id, scheme_code, scheme_name, coverage_type, copay_percent) VALUES
    ('system', 'NHIF-STD',    'NHIF Standard',          'both',       20.0),
    ('system', 'NHIF-ENH',    'NHIF Enhanced',           'both',       10.0),
    ('system', 'NHIF-CIVIL',  'Civil Servants Scheme',   'both',        0.0),
    ('system', 'NHIF-POLICE', 'National Police Scheme',  'both',        0.0),
    ('system', 'NHIF-PRISON', 'Prisons Scheme',          'both',        0.0),
    ('system', 'NHIF-TECH',   'Teachers Scheme',         'both',        5.0),
    ('system', 'CASH',        'Cash/Self-Pay',           'both',      100.0)
ON CONFLICT DO NOTHING;

CREATE TABLE IF NOT EXISTS nhif_claims (
    claim_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    claim_number    TEXT        NOT NULL,
    patient_id      UUID,
    scheme_id       UUID        REFERENCES nhif_schemes(scheme_id),
    nhif_number     TEXT        NOT NULL,
    visit_date      DATE        NOT NULL,
    claim_type      TEXT        NOT NULL, -- outpatient|inpatient|pharmacy|lab
    diagnosis_icd10 TEXT[],
    items           JSONB       NOT NULL DEFAULT '[]',
    gross_amount    NUMERIC(18,2) NOT NULL DEFAULT 0,
    nhif_amount     NUMERIC(18,2) NOT NULL DEFAULT 0,
    patient_amount  NUMERIC(18,2) NOT NULL DEFAULT 0,
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|submitted|approved|rejected|paid
    submitted_at    TIMESTAMPTZ,
    approved_at     TIMESTAMPTZ,
    rejection_reason TEXT,
    reference_number TEXT,       -- NHIF approval reference
    journal_id      UUID        REFERENCES gl_journal_entries(journal_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, claim_number)
);
CREATE INDEX idx_nhif_claims_tenant  ON nhif_claims(tenant_id, status);
CREATE INDEX idx_nhif_claims_patient ON nhif_claims(patient_id);
CREATE INDEX idx_nhif_claims_date    ON nhif_claims(visit_date DESC);

-- ═══════════════════════════════════════════════════════════════
-- PHARMACY VERTICAL
-- Kenya PPB (Pharmacy and Poisons Board) compliance
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS pharmacy_drug_categories (
    category_id     UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    code            TEXT,
    requires_prescription BOOLEAN NOT NULL DEFAULT FALSE,
    is_controlled   BOOLEAN     NOT NULL DEFAULT FALSE,
    ppb_schedule    TEXT,        -- Schedule I-VI (Kenya PPB controlled substances)
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Seed Kenya PPB schedules
INSERT INTO pharmacy_drug_categories (tenant_id, name, code, requires_prescription, is_controlled, ppb_schedule) VALUES
    ('system', 'Over The Counter (OTC)',    'OTC',    FALSE, FALSE, NULL),
    ('system', 'Prescription Only Medicine','POM',    TRUE,  FALSE, NULL),
    ('system', 'Pharmacy Medicine',         'P',      FALSE, FALSE, NULL),
    ('system', 'Controlled — Schedule I',   'CI',     TRUE,  TRUE,  'I'),
    ('system', 'Controlled — Schedule II',  'CII',    TRUE,  TRUE,  'II'),
    ('system', 'Controlled — Schedule III', 'CIII',   TRUE,  TRUE,  'III'),
    ('system', 'Controlled — Schedule IV',  'CIV',    TRUE,  TRUE,  'IV'),
    ('system', 'Controlled — Schedule V',   'CV',     TRUE,  TRUE,  'V'),
    ('system', 'Controlled — Schedule VI',  'CVI',    TRUE,  TRUE,  'VI')
ON CONFLICT DO NOTHING;

CREATE TABLE IF NOT EXISTS pharmacy_drugs (
    drug_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    category_id     UUID        REFERENCES pharmacy_drug_categories(category_id),
    generic_name    TEXT        NOT NULL,
    brand_name      TEXT,
    dosage_form     TEXT        NOT NULL, -- tablet|capsule|syrup|injection|cream|drops|inhaler|suppository|patch
    strength        TEXT        NOT NULL, -- e.g. "500mg", "5mg/5ml"
    pack_size       TEXT        NOT NULL DEFAULT '1', -- e.g. "30 tablets", "100ml"
    unit_of_measure TEXT        NOT NULL DEFAULT 'unit',
    ppb_reg_number  TEXT,        -- PPB registration number (mandatory for Kenya)
    manufacturer    TEXT,
    country_of_origin TEXT,
    atc_code        TEXT,        -- WHO ATC classification
    barcode         TEXT,
    unit_price      NUMERIC(18,2) NOT NULL DEFAULT 0,
    unit_cost       NUMERIC(18,2) NOT NULL DEFAULT 0,
    nhif_covered    BOOLEAN     NOT NULL DEFAULT FALSE,
    nhif_rate       NUMERIC(18,2),  -- NHIF reimbursement rate per unit
    requires_cold_chain BOOLEAN NOT NULL DEFAULT FALSE,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, generic_name, dosage_form, strength)
);
CREATE INDEX idx_drug_tenant    ON pharmacy_drugs(tenant_id, is_active);
CREATE INDEX idx_drug_category  ON pharmacy_drugs(category_id);
CREATE INDEX idx_drug_ppb       ON pharmacy_drugs(ppb_reg_number) WHERE ppb_reg_number IS NOT NULL;

CREATE TABLE IF NOT EXISTS pharmacy_inventory (
    inventory_id    UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    drug_id         UUID        NOT NULL REFERENCES pharmacy_drugs(drug_id),
    location        TEXT        NOT NULL DEFAULT 'main',
    batch_number    TEXT        NOT NULL,
    quantity        NUMERIC(18,4) NOT NULL DEFAULT 0,
    reserved_qty    NUMERIC(18,4) NOT NULL DEFAULT 0,
    available_qty   NUMERIC(18,4) GENERATED ALWAYS AS (quantity - reserved_qty) STORED,
    unit_cost       NUMERIC(18,2) NOT NULL DEFAULT 0,
    expiry_date     DATE        NOT NULL,
    manufactured_date DATE,
    supplier        TEXT,
    grn_number      TEXT,        -- Goods Received Note
    is_quarantined  BOOLEAN     NOT NULL DEFAULT FALSE,
    quarantine_reason TEXT,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(drug_id, batch_number, location)
);
CREATE INDEX idx_pharma_inv_tenant  ON pharmacy_inventory(tenant_id);
CREATE INDEX idx_pharma_inv_drug    ON pharmacy_inventory(drug_id);
CREATE INDEX idx_pharma_inv_expiry  ON pharmacy_inventory(expiry_date);

CREATE TABLE IF NOT EXISTS pharmacy_prescriptions (
    prescription_id UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    prescription_number TEXT    NOT NULL,
    patient_id      UUID,        -- references clinic_patients or canonical_customers
    patient_name    TEXT        NOT NULL,
    patient_nhif    TEXT,
    prescriber_name TEXT        NOT NULL,
    prescriber_reg  TEXT,        -- Medical Board registration number
    clinic_visit_id UUID,        -- if from clinic module
    prescribed_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    valid_until     DATE,
    diagnosis       TEXT,
    diagnosis_icd10 TEXT,
    items           JSONB       NOT NULL DEFAULT '[]', -- [{drug_id, drug_name, dose, frequency, duration, quantity}]
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|partially_dispensed|dispensed|expired|cancelled
    dispensed_by    TEXT,
    dispensed_at    TIMESTAMPTZ,
    notes           TEXT,
    is_external     BOOLEAN     NOT NULL DEFAULT FALSE, -- prescription from outside
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, prescription_number)
);
CREATE INDEX idx_rx_tenant  ON pharmacy_prescriptions(tenant_id, status);
CREATE INDEX idx_rx_patient ON pharmacy_prescriptions(patient_id);
CREATE INDEX idx_rx_visit   ON pharmacy_prescriptions(clinic_visit_id);

CREATE TABLE IF NOT EXISTS pharmacy_dispensing (
    dispensing_id   UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    dispensing_number TEXT      NOT NULL,
    prescription_id UUID        REFERENCES pharmacy_prescriptions(prescription_id),
    session_id      UUID        REFERENCES pos_sessions(session_id),
    terminal_id     UUID        REFERENCES pos_terminals(terminal_id),
    patient_id      UUID,
    patient_name    TEXT        NOT NULL,
    patient_nhif    TEXT,
    dispensed_by    TEXT        NOT NULL,
    items           JSONB       NOT NULL DEFAULT '[]',
    -- [{drug_id, drug_name, batch_number, quantity, unit_price, unit_cost,
    --   nhif_covered, nhif_amount, patient_amount, dosage_instructions}]
    subtotal        NUMERIC(18,2) NOT NULL DEFAULT 0,
    nhif_amount     NUMERIC(18,2) NOT NULL DEFAULT 0,
    patient_amount  NUMERIC(18,2) NOT NULL DEFAULT 0,
    payment_method  TEXT        NOT NULL DEFAULT 'cash',
    mpesa_receipt   TEXT,
    nhif_claim_id   UUID        REFERENCES nhif_claims(claim_id),
    transaction_id  UUID        REFERENCES pos_transactions(transaction_id),
    journal_id      UUID        REFERENCES gl_journal_entries(journal_id),
    status          TEXT        NOT NULL DEFAULT 'completed',
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, dispensing_number)
);
CREATE INDEX idx_dispensing_tenant ON pharmacy_dispensing(tenant_id, created_at DESC);
CREATE INDEX idx_dispensing_rx     ON pharmacy_dispensing(prescription_id);

-- Controlled substances register (mandatory Kenya PPB log)
CREATE TABLE IF NOT EXISTS pharmacy_controlled_log (
    log_id          UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    drug_id         UUID        NOT NULL REFERENCES pharmacy_drugs(drug_id),
    batch_number    TEXT        NOT NULL,
    movement_type   TEXT        NOT NULL, -- receipt|dispensing|return|destruction|transfer
    quantity        NUMERIC(18,4) NOT NULL,
    balance_after   NUMERIC(18,4) NOT NULL,
    reference_id    TEXT,        -- dispensing_id or receipt number
    patient_name    TEXT,
    prescriber_name TEXT,
    prescriber_reg  TEXT,
    witnessed_by    TEXT,        -- mandatory for Schedule I-III
    recorded_by     TEXT        NOT NULL,
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_ctrl_log_tenant ON pharmacy_controlled_log(tenant_id, created_at DESC);
CREATE INDEX idx_ctrl_log_drug   ON pharmacy_controlled_log(drug_id, created_at DESC);

-- ═══════════════════════════════════════════════════════════════
-- CLINIC / HEALTHCARE VERTICAL
-- Kenya Medical Practitioners and Dentists Council compliance
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS clinic_patients (
    patient_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    patient_number  TEXT        NOT NULL,
    customer_id     UUID        REFERENCES canonical_customers(canonical_id),
    first_name      TEXT        NOT NULL,
    last_name       TEXT        NOT NULL,
    date_of_birth   DATE,
    gender          TEXT,        -- male|female|other
    national_id     TEXT,
    nhif_number     TEXT,
    nhif_scheme_id  UUID        REFERENCES nhif_schemes(scheme_id),
    blood_group     TEXT,
    allergies       JSONB       NOT NULL DEFAULT '[]',
    chronic_conditions JSONB    NOT NULL DEFAULT '[]',
    emergency_contact JSONB     NOT NULL DEFAULT '{}',
    phone           TEXT,
    email           TEXT,
    address         JSONB       NOT NULL DEFAULT '{}',
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, patient_number)
);
CREATE INDEX idx_patient_tenant ON clinic_patients(tenant_id, is_active);
CREATE INDEX idx_patient_nhif   ON clinic_patients(nhif_number) WHERE nhif_number IS NOT NULL;

CREATE TABLE IF NOT EXISTS clinic_staff (
    staff_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    employee_id     UUID        REFERENCES employees(employee_id),
    first_name      TEXT        NOT NULL,
    last_name       TEXT        NOT NULL,
    role            TEXT        NOT NULL, -- doctor|nurse|pharmacist|lab_tech|receptionist|admin
    specialization  TEXT,
    mpdc_reg_number TEXT,        -- Medical Practitioners and Dentists Council
    ncpk_reg_number TEXT,        -- Nursing Council of Kenya
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, mpdc_reg_number)
);

CREATE TABLE IF NOT EXISTS clinic_visits (
    visit_id        UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    visit_number    TEXT        NOT NULL,
    patient_id      UUID        NOT NULL REFERENCES clinic_patients(patient_id),
    doctor_id       UUID        REFERENCES clinic_staff(staff_id),
    nurse_id        UUID        REFERENCES clinic_staff(staff_id),
    visit_type      TEXT        NOT NULL DEFAULT 'outpatient', -- outpatient|inpatient|emergency|follow_up|teleconsult
    visit_date      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    chief_complaint TEXT        NOT NULL,
    history         TEXT,
    examination     TEXT,
    -- Diagnoses (ICD-10 codes)
    diagnosis_primary TEXT,      -- ICD-10 code
    diagnosis_primary_desc TEXT,
    diagnosis_secondary TEXT[],
    -- Plan
    treatment_plan  TEXT,
    follow_up_date  DATE,
    follow_up_notes TEXT,
    -- Status
    status          TEXT        NOT NULL DEFAULT 'in_progress', -- scheduled|in_progress|completed|cancelled|no_show
    discharge_time  TIMESTAMPTZ,
    discharge_summary TEXT,
    -- Billing
    consultation_fee NUMERIC(18,2) NOT NULL DEFAULT 0,
    nhif_covered    BOOLEAN     NOT NULL DEFAULT FALSE,
    nhif_claim_id   UUID        REFERENCES nhif_claims(claim_id),
    transaction_id  UUID        REFERENCES pos_transactions(transaction_id),
    journal_id      UUID        REFERENCES gl_journal_entries(journal_id),
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, visit_number)
);
CREATE INDEX idx_visit_tenant  ON clinic_visits(tenant_id, visit_date DESC);
CREATE INDEX idx_visit_patient ON clinic_visits(patient_id, visit_date DESC);
CREATE INDEX idx_visit_doctor  ON clinic_visits(doctor_id, visit_date DESC);
CREATE INDEX idx_visit_status  ON clinic_visits(tenant_id, status);

CREATE TABLE IF NOT EXISTS clinic_vitals (
    vitals_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    visit_id        UUID        NOT NULL REFERENCES clinic_visits(visit_id) ON DELETE CASCADE,
    patient_id      UUID        NOT NULL REFERENCES clinic_patients(patient_id),
    recorded_by     UUID        REFERENCES clinic_staff(staff_id),
    recorded_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    -- Measurements
    weight_kg       NUMERIC(6,2),
    height_cm       NUMERIC(6,2),
    bmi             NUMERIC(5,2) GENERATED ALWAYS AS (
                        CASE WHEN height_cm > 0 AND weight_kg > 0
                        THEN weight_kg / ((height_cm / 100) * (height_cm / 100))
                        ELSE NULL END
                    ) STORED,
    temperature_c   NUMERIC(5,2),
    pulse_bpm       INT,
    bp_systolic     INT,
    bp_diastolic    INT,
    respiratory_rate INT,
    oxygen_sat_pct  NUMERIC(5,2),
    blood_glucose   NUMERIC(6,2), -- mmol/L
    pain_score      INT,          -- 0-10
    notes           TEXT
);
CREATE INDEX idx_vitals_visit   ON clinic_vitals(visit_id);
CREATE INDEX idx_vitals_patient ON clinic_vitals(patient_id, recorded_at DESC);

CREATE TABLE IF NOT EXISTS clinic_lab_tests (
    test_id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    code            TEXT        NOT NULL,
    name            TEXT        NOT NULL,
    category        TEXT        NOT NULL, -- haematology|biochemistry|microbiology|serology|urinalysis|imaging|other
    unit_price      NUMERIC(18,2) NOT NULL DEFAULT 0,
    nhif_covered    BOOLEAN     NOT NULL DEFAULT FALSE,
    nhif_rate       NUMERIC(18,2),
    normal_range    TEXT,
    turnaround_hrs  INT         NOT NULL DEFAULT 24,
    is_active       BOOLEAN     NOT NULL DEFAULT TRUE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, code)
);

-- Seed common Kenya lab tests
INSERT INTO clinic_lab_tests (tenant_id, code, name, category, unit_price, nhif_covered, normal_range, turnaround_hrs) VALUES
    ('system','FBC',    'Full Blood Count',                   'haematology',  500,  TRUE,  NULL, 4),
    ('system','RFT',    'Renal Function Tests',               'biochemistry', 800,  TRUE,  NULL, 4),
    ('system','LFT',    'Liver Function Tests',               'biochemistry', 800,  TRUE,  NULL, 4),
    ('system','FBS',    'Fasting Blood Sugar',                'biochemistry', 200,  TRUE,  '3.9-5.6 mmol/L', 1),
    ('system','RBS',    'Random Blood Sugar',                 'biochemistry', 200,  TRUE,  '<7.8 mmol/L', 1),
    ('system','HBA1C',  'HbA1c (Glycated Haemoglobin)',      'biochemistry', 1200, TRUE,  '<5.7%', 24),
    ('system','LIPIDS', 'Lipid Profile',                      'biochemistry', 1000, TRUE,  NULL, 4),
    ('system','MALARIA','Malaria RDT',                        'serology',     300,  TRUE,  'Negative', 1),
    ('system','URINE',  'Urinalysis (routine)',               'urinalysis',   300,  TRUE,  NULL, 2),
    ('system','UFEME',  'Urine Full Examination + Culture',   'urinalysis',   600,  TRUE,  NULL, 48),
    ('system','VDRL',   'VDRL (Syphilis)',                    'serology',     400,  TRUE,  'Non-reactive', 4),
    ('system','HIV',    'HIV Rapid Test',                     'serology',     200,  TRUE,  'Negative', 1),
    ('system','HEPB',   'Hepatitis B Surface Antigen',        'serology',     500,  TRUE,  'Negative', 4),
    ('system','PREG',   'Pregnancy Test (urine)',             'serology',     200,  TRUE,  NULL, 1),
    ('system','WIDAL',  'Widal Test (Typhoid)',               'serology',     500,  FALSE, NULL, 4),
    ('system','XRAY',   'Chest X-Ray',                        'imaging',      2000, TRUE,  NULL, 2),
    ('system','USS',    'Ultrasound Scan (abdomen)',          'imaging',      3000, TRUE,  NULL, 2),
    ('system','ECG',    'Electrocardiogram',                  'imaging',      1500, TRUE,  NULL, 1)
ON CONFLICT DO NOTHING;

CREATE TABLE IF NOT EXISTS clinic_lab_requests (
    request_id      UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    request_number  TEXT        NOT NULL,
    visit_id        UUID        NOT NULL REFERENCES clinic_visits(visit_id),
    patient_id      UUID        NOT NULL REFERENCES clinic_patients(patient_id),
    requested_by    UUID        REFERENCES clinic_staff(staff_id),
    requested_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    clinical_notes  TEXT,
    priority        TEXT        NOT NULL DEFAULT 'routine', -- routine|urgent|stat
    tests           JSONB       NOT NULL DEFAULT '[]', -- [{test_id, test_name, unit_price, nhif_covered}]
    total_amount    NUMERIC(18,2) NOT NULL DEFAULT 0,
    nhif_amount     NUMERIC(18,2) NOT NULL DEFAULT 0,
    patient_amount  NUMERIC(18,2) NOT NULL DEFAULT 0,
    status          TEXT        NOT NULL DEFAULT 'pending', -- pending|in_progress|completed|cancelled
    completed_at    TIMESTAMPTZ,
    nhif_claim_id   UUID        REFERENCES nhif_claims(claim_id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, request_number)
);
CREATE INDEX idx_lab_req_tenant  ON clinic_lab_requests(tenant_id, status);
CREATE INDEX idx_lab_req_visit   ON clinic_lab_requests(visit_id);
CREATE INDEX idx_lab_req_patient ON clinic_lab_requests(patient_id, requested_at DESC);

CREATE TABLE IF NOT EXISTS clinic_lab_results (
    result_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    request_id      UUID        NOT NULL REFERENCES clinic_lab_requests(request_id),
    visit_id        UUID        NOT NULL REFERENCES clinic_visits(visit_id),
    patient_id      UUID        NOT NULL REFERENCES clinic_patients(patient_id),
    test_id         UUID        NOT NULL REFERENCES clinic_lab_tests(test_id),
    test_name       TEXT        NOT NULL,
    result_value    TEXT        NOT NULL,
    result_unit     TEXT,
    normal_range    TEXT,
    is_abnormal     BOOLEAN     NOT NULL DEFAULT FALSE,
    is_critical     BOOLEAN     NOT NULL DEFAULT FALSE,  -- critical value — must notify immediately
    technician_id   UUID        REFERENCES clinic_staff(staff_id),
    verified_by     UUID        REFERENCES clinic_staff(staff_id),
    resulted_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    notes           TEXT
);
CREATE INDEX idx_lab_res_request ON clinic_lab_results(request_id);
CREATE INDEX idx_lab_res_patient ON clinic_lab_results(patient_id, resulted_at DESC);
CREATE INDEX idx_lab_res_critical ON clinic_lab_results(tenant_id, is_critical) WHERE is_critical = TRUE;

-- ═══════════════════════════════════════════════════════════════
-- ESG METRICS
-- ═══════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS esg_reports (
    report_id       UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       TEXT        NOT NULL,
    period_year     INT         NOT NULL,
    period_type     TEXT        NOT NULL DEFAULT 'annual', -- annual|semi-annual|quarterly
    status          TEXT        NOT NULL DEFAULT 'draft', -- draft|published|filed
    -- Environmental
    energy_kwh      NUMERIC(18,2),  -- total energy consumption kWh
    renewable_pct   NUMERIC(5,2),   -- % from renewable sources
    carbon_tonnes   NUMERIC(18,4),  -- CO2 equivalent tonnes
    water_m3        NUMERIC(18,2),  -- water consumption m3
    waste_tonnes    NUMERIC(18,4),  -- total waste generated
    recycled_pct    NUMERIC(5,2),   -- % waste recycled
    -- Social
    total_employees INT,
    female_pct      NUMERIC(5,2),   -- % female employees
    local_hire_pct  NUMERIC(5,2),   -- % Kenya nationals
    training_hrs    NUMERIC(18,2),  -- total training hours
    community_kes   NUMERIC(18,2),  -- community investment KES
    lost_time_injuries INT,
    -- Governance
    board_size      INT,
    independent_directors_pct NUMERIC(5,2),
    female_board_pct NUMERIC(5,2),
    audit_committee BOOLEAN     NOT NULL DEFAULT FALSE,
    whistleblower   BOOLEAN     NOT NULL DEFAULT FALSE,
    anti_corruption BOOLEAN     NOT NULL DEFAULT FALSE,
    iso_certifications TEXT[]   NOT NULL DEFAULT '{}',
    -- GRI + UN SDG
    gri_standards   TEXT[]      NOT NULL DEFAULT '{}',  -- e.g. ['GRI 302','GRI 305']
    sdg_alignment   INT[]       NOT NULL DEFAULT '{}',  -- UN SDG numbers 1-17
    narrative       JSONB       NOT NULL DEFAULT '{}',  -- {environmental, social, governance, ceo_message}
    -- Meta
    assurance_provider TEXT,
    published_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, period_year, period_type)
);
CREATE INDEX idx_esg_tenant ON esg_reports(tenant_id, period_year DESC);
