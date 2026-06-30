# senti_ml/business/pos/clinic.py
# Clinic/Healthcare POS vertical — Kenya MPDC compliant

import uuid as _real_uuid
import logging, json
from datetime import date, datetime, timezone
from decimal import Decimal
from typing import Optional
import asyncpg

from ..gl.engine import GLEngine, d

class uuid:
    @staticmethod
    def UUID(val):
        if not val:
            return None
        if isinstance(val, _real_uuid.UUID):
            return val
        return _real_uuid.UUID(str(val))

    @staticmethod
    def uuid4():
        return _real_uuid.uuid4()

logger = logging.getLogger("clinic_engine")


class ClinicEngine:
    """
    Kenya clinic/healthcare POS vertical.
    Handles: patient registration, consultation workflow,
    vitals, ICD-10 diagnosis, lab requests/results,
    prescription generation (feeds pharmacy), NHIF billing.
    """

    def __init__(self, db: asyncpg.Pool, gl: GLEngine):
        self.db = db
        self.gl = gl

    # ── PATIENT MANAGEMENT ────────────────────────────────────────

    async def register_patient(self, tenant_id: str, patient: dict) -> str:
        patient_id     = str(uuid.uuid4())
        patient_number = await self._next_patient_number(tenant_id)

        await self.db.execute(
            """INSERT INTO clinic_patients
               (patient_id, tenant_id, patient_number, customer_id,
                first_name, last_name, date_of_birth, gender,
                national_id, nhif_number, nhif_scheme_id,
                blood_group, allergies, chronic_conditions,
                emergency_contact, phone, email)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13::jsonb,$14::jsonb,$15::jsonb,$16,$17)""",
            uuid.UUID(patient_id), tenant_id, patient_number,
            uuid.UUID(patient["customer_id"]) if patient.get("customer_id") else None,
            patient["first_name"], patient["last_name"],
            patient.get("date_of_birth"), patient.get("gender"),
            patient.get("national_id"), patient.get("nhif_number"),
            uuid.UUID(patient["nhif_scheme_id"]) if patient.get("nhif_scheme_id") else None,
            patient.get("blood_group"),
            json.dumps(patient.get("allergies", [])),
            json.dumps(patient.get("chronic_conditions", [])),
            json.dumps(patient.get("emergency_contact", {})),
            patient.get("phone"), patient.get("email"),
        )
        logger.info(f"Patient registered: {patient_number}")
        return patient_id

    async def get_patient(self, tenant_id: str, patient_id: str) -> Optional[dict]:
        row = await self.db.fetchrow(
            "SELECT * FROM clinic_patients WHERE patient_id = $1 AND tenant_id = $2",
            uuid.UUID(patient_id), tenant_id,
        )
        return dict(row) if row else None

    async def search_patients(self, tenant_id: str, query: str) -> list[dict]:
        rows = await self.db.fetch(
            """SELECT patient_id, patient_number, first_name, last_name,
                      date_of_birth, nhif_number, phone
               FROM clinic_patients
               WHERE tenant_id = $1
                 AND (
                     first_name ILIKE $2 OR last_name ILIKE $2 OR
                     patient_number ILIKE $2 OR nhif_number ILIKE $2 OR
                     national_id ILIKE $2 OR phone ILIKE $2
                 )
                 AND is_active = TRUE
               ORDER BY last_name, first_name LIMIT 20""",
            tenant_id, f"%{query}%",
        )
        return [dict(r) for r in rows]

    async def get_patient_history(self, tenant_id: str, patient_id: str) -> dict:
        """Full patient clinical history for consultation."""
        visits = await self.db.fetch(
            """SELECT visit_id, visit_number, visit_date, visit_type,
                      chief_complaint, diagnosis_primary, diagnosis_primary_desc,
                      status, doctor_id
               FROM clinic_visits
               WHERE patient_id = $1 AND tenant_id = $2
               ORDER BY visit_date DESC LIMIT 10""",
            uuid.UUID(patient_id), tenant_id,
        )
        vitals = await self.db.fetchrow(
            """SELECT * FROM clinic_vitals
               WHERE patient_id = $1 AND tenant_id = $2
               ORDER BY recorded_at DESC LIMIT 1""",
            uuid.UUID(patient_id), tenant_id,
        )
        lab_results = await self.db.fetch(
            """SELECT clr.*, clt.name as test_name
               FROM clinic_lab_results clr
               JOIN clinic_lab_tests clt ON clt.test_id = clr.test_id
               WHERE clr.patient_id = $1 AND clr.tenant_id = $2
               ORDER BY clr.resulted_at DESC LIMIT 20""",
            uuid.UUID(patient_id), tenant_id,
        )
        return {
            "visits":      [dict(v) for v in visits],
            "last_vitals": dict(vitals) if vitals else None,
            "lab_results": [dict(r) for r in lab_results],
        }

    # ── VISIT MANAGEMENT ──────────────────────────────────────────

    async def open_visit(
        self,
        tenant_id:    str,
        patient_id:   str,
        visit_type:   str = "outpatient",
        chief_complaint: str = "",
        doctor_id:    str = None,
        nurse_id:     str = None,
        consultation_fee: Decimal = Decimal("0.00"),
    ) -> str:
        visit_id     = str(uuid.uuid4())
        visit_number = await self._next_visit_number(tenant_id)

        await self.db.execute(
            """INSERT INTO clinic_visits
               (visit_id, tenant_id, visit_number, patient_id, doctor_id, nurse_id,
                visit_type, chief_complaint, consultation_fee, status)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,'in_progress')""",
            uuid.UUID(visit_id), tenant_id, visit_number,
            uuid.UUID(patient_id),
            uuid.UUID(doctor_id) if doctor_id else None,
            uuid.UUID(nurse_id)  if nurse_id  else None,
            visit_type, chief_complaint, float(consultation_fee),
        )
        return visit_id

    async def record_vitals(
        self,
        tenant_id:  str,
        visit_id:   str,
        patient_id: str,
        vitals:     dict,
        recorded_by: str = None,
    ) -> str:
        vitals_id = str(uuid.uuid4())
        await self.db.execute(
            """INSERT INTO clinic_vitals
               (vitals_id, tenant_id, visit_id, patient_id, recorded_by,
                weight_kg, height_cm, temperature_c, pulse_bpm,
                bp_systolic, bp_diastolic, respiratory_rate,
                oxygen_sat_pct, blood_glucose, pain_score, notes)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16)""",
            uuid.UUID(vitals_id), tenant_id,
            uuid.UUID(visit_id), uuid.UUID(patient_id),
            uuid.UUID(recorded_by) if recorded_by else None,
            vitals.get("weight_kg"), vitals.get("height_cm"),
            vitals.get("temperature_c"), vitals.get("pulse_bpm"),
            vitals.get("bp_systolic"), vitals.get("bp_diastolic"),
            vitals.get("respiratory_rate"), vitals.get("oxygen_sat_pct"),
            vitals.get("blood_glucose"), vitals.get("pain_score"),
            vitals.get("notes"),
        )
        return vitals_id

    async def update_consultation(
        self,
        tenant_id:              str,
        visit_id:               str,
        history:                str = None,
        examination:            str = None,
        diagnosis_primary:      str = None,    # ICD-10 code
        diagnosis_primary_desc: str = None,
        diagnosis_secondary:    list[str] = None,
        treatment_plan:         str = None,
        follow_up_date:         date = None,
        follow_up_notes:        str = None,
    ):
        await self.db.execute(
            """UPDATE clinic_visits SET
               history                = COALESCE($1, history),
               examination            = COALESCE($2, examination),
               diagnosis_primary      = COALESCE($3, diagnosis_primary),
               diagnosis_primary_desc = COALESCE($4, diagnosis_primary_desc),
               diagnosis_secondary    = COALESCE($5, diagnosis_secondary),
               treatment_plan         = COALESCE($6, treatment_plan),
               follow_up_date         = COALESCE($7, follow_up_date),
               follow_up_notes        = COALESCE($8, follow_up_notes),
               updated_at             = NOW()
               WHERE visit_id = $9 AND tenant_id = $10""",
            history, examination, diagnosis_primary, diagnosis_primary_desc,
            diagnosis_secondary, treatment_plan, follow_up_date, follow_up_notes,
            uuid.UUID(visit_id), tenant_id,
        )

    # ── LAB MANAGEMENT ────────────────────────────────────────────

    async def request_labs(
        self,
        tenant_id:      str,
        visit_id:       str,
        patient_id:     str,
        test_ids:       list[str],
        requested_by:   str,
        clinical_notes: str = None,
        priority:       str = "routine",
        nhif_number:    str = None,
        scheme_id:      str = None,
    ) -> str:
        request_id     = str(uuid.uuid4())
        request_number = await self._next_lab_number(tenant_id)

        # Fetch test prices
        tests = []
        total = Decimal("0.00")
        nhif  = Decimal("0.00")

        for test_id in test_ids:
            test = await self.db.fetchrow(
                "SELECT * FROM clinic_lab_tests WHERE test_id = $1",
                uuid.UUID(test_id),
            )
            if test:
                nhif_covered = test["nhif_covered"] and bool(nhif_number)
                nhif_rate    = d(test["nhif_rate"] or 0)
                nhif_amount  = min(d(test["unit_price"]), nhif_rate) if nhif_covered else Decimal("0.00")
                tests.append({
                    "test_id":      str(test["test_id"]),
                    "test_name":    test["name"],
                    "category":     test["category"],
                    "unit_price":   float(d(test["unit_price"])),
                    "nhif_covered": nhif_covered,
                    "nhif_amount":  float(nhif_amount),
                    "patient_amount": float(d(test["unit_price"]) - nhif_amount),
                    "turnaround_hrs": test["turnaround_hrs"],
                    "normal_range": test["normal_range"],
                })
                total += d(test["unit_price"])
                nhif  += nhif_amount

        patient_amount = total - nhif

        await self.db.execute(
            """INSERT INTO clinic_lab_requests
               (request_id, tenant_id, request_number, visit_id, patient_id,
                requested_by, clinical_notes, priority, tests,
                total_amount, nhif_amount, patient_amount)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9::jsonb,$10,$11,$12)""",
            uuid.UUID(request_id), tenant_id, request_number,
            uuid.UUID(visit_id), uuid.UUID(patient_id),
            uuid.UUID(requested_by) if requested_by else None,
            clinical_notes, priority, json.dumps(tests),
            float(total), float(nhif), float(patient_amount),
        )
        return request_id

    async def record_lab_result(
        self,
        tenant_id:     str,
        request_id:    str,
        visit_id:      str,
        patient_id:    str,
        test_id:       str,
        test_name:     str,
        result_value:  str,
        result_unit:   str = None,
        normal_range:  str = None,
        is_abnormal:   bool = False,
        is_critical:   bool = False,
        technician_id: str = None,
        verified_by:   str = None,
        notes:         str = None,
    ) -> str:
        result_id = str(uuid.uuid4())
        await self.db.execute(
            """INSERT INTO clinic_lab_results
               (result_id, tenant_id, request_id, visit_id, patient_id,
                test_id, test_name, result_value, result_unit, normal_range,
                is_abnormal, is_critical, technician_id, verified_by, notes)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15)""",
            uuid.UUID(result_id), tenant_id,
            uuid.UUID(request_id), uuid.UUID(visit_id), uuid.UUID(patient_id),
            uuid.UUID(test_id), test_name, result_value, result_unit,
            normal_range, is_abnormal, is_critical,
            uuid.UUID(technician_id) if technician_id else None,
            uuid.UUID(verified_by)   if verified_by   else None,
            notes,
        )

        # Auto-flag critical values
        if is_critical:
            logger.critical(
                f"CRITICAL LAB VALUE: patient={patient_id} test={test_name} value={result_value}"
            )

        # Check if all tests in request are resulted
        pending = await self.db.fetchval(
            """SELECT COUNT(*) FROM clinic_lab_requests clr
               WHERE clr.request_id = $1
               AND NOT EXISTS (
                   SELECT 1 FROM clinic_lab_results clres
                   WHERE clres.request_id = $1 AND clres.test_id = $2
               )""",
            uuid.UUID(request_id), uuid.UUID(test_id),
        )
        if not pending:
            await self.db.execute(
                "UPDATE clinic_lab_requests SET status = 'completed', completed_at = NOW() WHERE request_id = $1",
                uuid.UUID(request_id),
            )
        return result_id

    # ── BILLING + DISCHARGE ───────────────────────────────────────

    async def close_visit_and_bill(
        self,
        tenant_id:      str,
        visit_id:       str,
        session_id:     str,
        terminal_id:    str,
        payment_method: str = "cash",
        mpesa_receipt:  str = None,
        discharge_summary: str = None,
        nhif_number:    str = None,
        scheme_id:      str = None,
    ) -> dict:
        """
        Close a visit, generate bill, post GL.
        Aggregates: consultation fee + lab fees.
        Splits between NHIF and patient based on scheme.
        """
        visit = await self.db.fetchrow(
            "SELECT * FROM clinic_visits WHERE visit_id = $1 AND tenant_id = $2",
            uuid.UUID(visit_id), tenant_id,
        )
        if not visit:
            raise ValueError(f"Visit {visit_id} not found")

        # Get lab totals for this visit
        lab_totals = await self.db.fetchrow(
            """SELECT COALESCE(SUM(total_amount), 0) AS total,
                      COALESCE(SUM(nhif_amount), 0)  AS nhif,
                      COALESCE(SUM(patient_amount), 0) AS patient
               FROM clinic_lab_requests
               WHERE visit_id = $1 AND status = 'completed'""",
            uuid.UUID(visit_id),
        )

        consult_fee   = d(visit["consultation_fee"])
        lab_total     = d(lab_totals["total"]) if lab_totals else Decimal("0.00")
        lab_nhif      = d(lab_totals["nhif"])  if lab_totals else Decimal("0.00")
        lab_patient   = d(lab_totals["patient"]) if lab_totals else Decimal("0.00")

        # Consultation NHIF split (basic — scheme-dependent)
        consult_nhif    = Decimal("0.00")
        consult_patient = consult_fee
        if nhif_number and scheme_id:
            scheme = await self.db.fetchrow(
                "SELECT copay_percent FROM nhif_schemes WHERE scheme_id = $1",
                uuid.UUID(scheme_id),
            )
            if scheme:
                copay = d(scheme["copay_percent"]) / 100
                consult_nhif    = consult_fee * (1 - copay)
                consult_patient = consult_fee * copay

        total_gross   = consult_fee   + lab_total
        total_nhif    = consult_nhif  + lab_nhif
        total_patient = consult_patient + lab_patient

        # Create NHIF claim
        nhif_claim_id = None
        if total_nhif > Decimal("0.00") and nhif_number:
            claim_number = f"CLM-{uuid.uuid4().hex[:8].upper()}"
            claim_id     = str(uuid.uuid4())
            diagnoses    = [visit["diagnosis_primary"]] if visit["diagnosis_primary"] else []
            await self.db.execute(
                """INSERT INTO nhif_claims
                   (claim_id, tenant_id, claim_number, patient_id, scheme_id,
                    nhif_number, visit_date, claim_type, diagnosis_icd10,
                    gross_amount, nhif_amount, patient_amount)
                   VALUES ($1,$2,$3,$4,$5,$6,$7,'outpatient',$8,$9,$10,$11)""",
                uuid.UUID(claim_id), tenant_id, claim_number,
                uuid.UUID(str(visit["patient_id"])),
                uuid.UUID(scheme_id) if scheme_id else None,
                nhif_number, date.today(), diagnoses,
                float(total_gross), float(total_nhif), float(total_patient),
            )
            nhif_claim_id = claim_id

        # Post GL
        debit_account = {
            "cash":  "1010", "mpesa": "1020",
            "card":  "1030", "nhif":  "1040",
        }.get(payment_method, "1010")

        lines = [
            {"account_code": debit_account, "debit": float(total_patient), "credit": 0, "description": "Clinic patient payment"},
            {"account_code": "1040",        "debit": float(total_nhif),   "credit": 0, "description": "NHIF receivable"},
            {"account_code": "4020",        "debit": 0, "credit": float(consult_fee), "description": "Consultation fee"},
        ]
        if lab_total > Decimal("0.00"):
            lines.append(
                {"account_code": "4020", "debit": 0, "credit": float(lab_total), "description": "Lab services revenue"}
            )

        journal_id = await self.gl.post_journal_entry(
            tenant_id  = tenant_id,
            date_val   = date.today(),
            narration  = f"Clinic visit billing {visit['visit_number']}",
            lines      = lines,
            source     = "clinic",
            source_id  = visit_id,
        )

        # Update visit
        await self.db.execute(
            """UPDATE clinic_visits SET
               status            = 'completed',
               discharge_time    = NOW(),
               discharge_summary = $1,
               nhif_covered      = $2,
               nhif_claim_id     = $3,
               journal_id        = $4,
               updated_at        = NOW()
               WHERE visit_id = $5""",
            discharge_summary,
            total_nhif > Decimal("0.00"),
            uuid.UUID(nhif_claim_id) if nhif_claim_id else None,
            uuid.UUID(journal_id),
            uuid.UUID(visit_id),
        )

        return {
            "visit_id":      visit_id,
            "visit_number":  visit["visit_number"],
            "consultation_fee": float(consult_fee),
            "lab_total":     float(lab_total),
            "gross_total":   float(total_gross),
            "nhif_amount":   float(total_nhif),
            "patient_amount":float(total_patient),
            "nhif_claim_id": nhif_claim_id,
            "journal_id":    journal_id,
            "payment_method":payment_method,
            "mpesa_receipt": mpesa_receipt,
            "status":        "completed",
        }

    # ── HOSPITAL COMBINED MODE ────────────────────────────────────

    async def generate_prescription_for_pharmacy(
        self,
        tenant_id:       str,
        visit_id:        str,
        doctor_id:       str,
        drug_orders:     list[dict],
        # [{drug_id, dose, frequency, duration, quantity}]
    ) -> str:
        """
        Generate prescription from clinic visit → pharmacy.
        The clinic doctor creates it; the pharmacy fulfills it.
        Links the prescription to the visit for audit trail.
        """
        visit = await self.db.fetchrow(
            "SELECT * FROM clinic_visits WHERE visit_id = $1 AND tenant_id = $2",
            uuid.UUID(visit_id), tenant_id,
        )
        if not visit:
            raise ValueError(f"Visit {visit_id} not found")

        patient = await self.db.fetchrow(
            "SELECT * FROM clinic_patients WHERE patient_id = $1",
            visit["patient_id"],
        )
        doctor = await self.db.fetchrow(
            "SELECT first_name, last_name, mpdc_reg_number FROM clinic_staff WHERE staff_id = $1",
            uuid.UUID(doctor_id) if doctor_id else visit["doctor_id"],
        )

        rx_number = await self._next_rx_number_clinic(tenant_id)
        rx_id     = str(uuid.uuid4())

        from datetime import timedelta
        await self.db.execute(
            """INSERT INTO pharmacy_prescriptions
               (prescription_id, tenant_id, prescription_number, patient_id,
                patient_name, patient_nhif, prescriber_name, prescriber_reg,
                clinic_visit_id, diagnosis, diagnosis_icd10, items,
                valid_until, is_external)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12::jsonb,$13,FALSE)""",
            uuid.UUID(rx_id), tenant_id, rx_number,
            visit["patient_id"],
            f"{patient['first_name']} {patient['last_name']}" if patient else "Unknown",
            patient["nhif_number"] if patient else None,
            f"Dr. {doctor['first_name']} {doctor['last_name']}" if doctor else "Unknown",
            doctor["mpdc_reg_number"] if doctor else None,
            uuid.UUID(visit_id),
            visit["diagnosis_primary_desc"],
            visit["diagnosis_primary"],
            json.dumps(drug_orders),
            date.today() + timedelta(days=3),  # In-facility prescription valid 3 days
        )
        logger.info(f"Prescription {rx_number} generated from visit {visit_id}")
        return rx_id

    # ── HELPERS ───────────────────────────────────────────────────

    async def _next_patient_number(self, tenant_id: str) -> str:
        count = await self.db.fetchval(
            "SELECT COUNT(*) FROM clinic_patients WHERE tenant_id = $1", tenant_id
        )
        return f"PAT-{(count or 0) + 1:07d}"

    async def _next_visit_number(self, tenant_id: str) -> str:
        count = await self.db.fetchval(
            "SELECT COUNT(*) FROM clinic_visits WHERE tenant_id = $1", tenant_id
        )
        return f"VIS-{(count or 0) + 1:08d}"

    async def _next_lab_number(self, tenant_id: str) -> str:
        count = await self.db.fetchval(
            "SELECT COUNT(*) FROM clinic_lab_requests WHERE tenant_id = $1", tenant_id
        )
        return f"LAB-{(count or 0) + 1:07d}"

    async def _next_rx_number_clinic(self, tenant_id: str) -> str:
        count = await self.db.fetchval(
            "SELECT COUNT(*) FROM pharmacy_prescriptions WHERE tenant_id = $1", tenant_id
        )
        return f"RX-{(count or 0) + 1:07d}"
