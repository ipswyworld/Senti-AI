# senti_ml/business/pos/test_pos_verticals.py
# Integration test for SentiBusiness POS pharmacy and clinic verticals

import asyncio
import os
import uuid
from datetime import date, datetime, timedelta
from decimal import Decimal
import asyncpg
from dotenv import load_dotenv

load_dotenv()

from senti_ml.business.gl.engine import GLEngine
from senti_ml.business.pos.pharmacy import PharmacyEngine
from senti_ml.business.pos.clinic import ClinicEngine

DATABASE_URL = os.getenv("DATABASE_URL", "postgres://senti:senti_dev_password@127.0.0.1:5432/senti_db?sslmode=disable")
TENANT_ID = "test_tenant_pos"


async def setup_test_data(db: asyncpg.Pool):
    print("Setting up test tenant and GL accounts...")
    
    # 1. Clean up old data for clean execution
    await db.execute("DELETE FROM pharmacy_controlled_log WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM pharmacy_dispensing WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM pharmacy_prescriptions WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM pharmacy_inventory WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM pharmacy_drugs WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM clinic_lab_results WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM clinic_lab_requests WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM clinic_vitals WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM clinic_visits WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM clinic_staff WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM clinic_patients WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM nhif_claims WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM pos_sessions WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM pos_terminals WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM gl_journal_lines WHERE journal_id IN (SELECT journal_id FROM gl_journal_entries WHERE tenant_id = $1)", TENANT_ID)
    await db.execute("DELETE FROM gl_journal_entries WHERE tenant_id = $1", TENANT_ID)
    await db.execute("DELETE FROM gl_account_balances WHERE account_id IN (SELECT account_id FROM gl_accounts WHERE tenant_id = $1)", TENANT_ID)
    await db.execute("DELETE FROM gl_accounts WHERE tenant_id = $1", TENANT_ID)

    # 2. Insert GL Accounts
    accounts = [
        ("1010", "Cash on Hand", "asset", "cash", "debit"),
        ("1020", "M-Pesa Cash", "asset", "cash", "debit"),
        ("1030", "Card Payments", "asset", "cash", "debit"),
        ("1040", "NHIF Receivables", "asset", "receivable", "debit"),
        ("1050", "Drug Inventory", "asset", "inventory", "debit"),
        ("4010", "Pharmacy Dispensing Revenue", "revenue", "revenue", "credit"),
        ("4020", "Clinic Consultation/Lab Revenue", "revenue", "revenue", "credit"),
        ("5010", "Cost of Drugs Dispensed", "expense", "cogs", "debit"),
    ]
    for code, name, acc_type, sub_type, normal in accounts:
        await db.execute(
            """INSERT INTO gl_accounts 
               (tenant_id, code, name, account_type, account_subtype, normal_balance, is_system, currency)
               VALUES ($1, $2, $3, $4, $5, $6, TRUE, 'KES')
               ON CONFLICT (tenant_id, code) DO NOTHING""",
            TENANT_ID, code, name, acc_type, sub_type, normal
        )

    # 3. Create POS Terminal and POS Session
    terminal_id = uuid.uuid4()
    await db.execute(
        """INSERT INTO pos_terminals (terminal_id, tenant_id, name, vertical, status)
           VALUES ($1, $2, $3, $4, $5)""",
        terminal_id, TENANT_ID, "Pharma-Clinic Main Terminal", "generic", "active"
    )
    
    session_id = uuid.uuid4()
    await db.execute(
        """INSERT INTO pos_sessions (session_id, terminal_id, tenant_id, cashier_id, opening_float, status)
           VALUES ($1, $2, $3, $4, $5, 'open')""",
        session_id, terminal_id, TENANT_ID, "cashier_001", 1000.00
    )
    
    # 4. Create Clinic Staff (Doctor)
    doctor_id = uuid.uuid4()
    await db.execute(
        """INSERT INTO clinic_staff (staff_id, tenant_id, first_name, last_name, role, mpdc_reg_number)
           VALUES ($1, $2, $3, $4, $5, $6)""",
        doctor_id, TENANT_ID, "John", "Musa", "doctor", "MPDC-4321"
    )

    # 5. Set nhif_rate for system lab tests to match unit_price
    await db.execute("UPDATE clinic_lab_tests SET nhif_rate = unit_price WHERE tenant_id = 'system'")

    print("Setup completed successfully.")
    return terminal_id, session_id, doctor_id


async def run_integration_test():
    print(f"Connecting to database at {DATABASE_URL}...")
    pool = await asyncpg.create_pool(DATABASE_URL)
    
    gl_engine = GLEngine(pool)
    pharmacy_engine = PharmacyEngine(pool, gl_engine)
    clinic_engine = ClinicEngine(pool, gl_engine)

    try:
        terminal_id, session_id, doctor_id = await setup_test_data(pool)

        # 1. Fetch System Categories & Schemes & Lab Tests
        schemes = await pool.fetch("SELECT scheme_id, scheme_code FROM nhif_schemes WHERE tenant_id = 'system'")
        civil_scheme = [s for s in schemes if s["scheme_code"] == "NHIF-CIVIL"][0]
        
        categories = await pool.fetch("SELECT category_id, name FROM pharmacy_drug_categories WHERE tenant_id = 'system'")
        pom_cat = [c for c in categories if "Prescription" in c["name"]][0]
        controlled_cat = [c for c in categories if "Schedule II" in c["name"]][0]
        
        lab_tests = await pool.fetch("SELECT test_id, code FROM clinic_lab_tests WHERE tenant_id = 'system'")
        fbc_test = [t for t in lab_tests if t["code"] == "FBC"][0]
        malaria_test = [t for t in lab_tests if t["code"] == "MALARIA"][0]

        # 2. Register Patient
        patient_payload = {
            "customer_id": None,
            "first_name": "Jane",
            "last_name": "Doe",
            "date_of_birth": date(1995, 8, 12),
            "gender": "female",
            "national_id": "98765432",
            "nhif_number": "NHIF-JANE-999",
            "nhif_scheme_id": civil_scheme["scheme_id"],
            "blood_group": "O+",
            "allergies": ["Penicillin"],
            "chronic_conditions": [],
            "emergency_contact": {"name": "Bob Doe", "phone": "0712345678"},
            "phone": "0722334455",
            "email": "jane.doe@example.com"
        }
        patient_id = await clinic_engine.register_patient(TENANT_ID, patient_payload)
        print(f"Registered patient, ID: {patient_id}")

        # Validate retrieval
        patient = await clinic_engine.get_patient(TENANT_ID, patient_id)
        assert patient["first_name"] == "Jane"
        assert patient["last_name"] == "Doe"

        # 3. Open Clinic Visit
        visit_id = await clinic_engine.open_visit(
            tenant_id=TENANT_ID,
            patient_id=patient_id,
            visit_type="outpatient",
            chief_complaint="Persistent fever and lower back pain",
            doctor_id=str(doctor_id),
            consultation_fee=Decimal("1500.00")
        )
        print(f"Opened clinic visit, ID: {visit_id}")

        # 4. Record Vitals
        vitals_payload = {
            "weight_kg": 58.5,
            "height_cm": 162.0,
            "temperature_c": 38.2,
            "pulse_bpm": 85,
            "bp_systolic": 120,
            "bp_diastolic": 80,
            "respiratory_rate": 18,
            "oxygen_sat_pct": 98.0,
            "blood_glucose": 5.4,
            "pain_score": 6,
            "notes": "Patient is slightly dehydrated"
        }
        vitals_id = await clinic_engine.record_vitals(
            tenant_id=TENANT_ID,
            visit_id=visit_id,
            patient_id=patient_id,
            vitals=vitals_payload,
            recorded_by=str(doctor_id)
        )
        print(f"Recorded vitals, ID: {vitals_id}")

        # 5. Request Labs
        lab_request_id = await clinic_engine.request_labs(
            tenant_id=TENANT_ID,
            visit_id=visit_id,
            patient_id=patient_id,
            test_ids=[str(fbc_test["test_id"]), str(malaria_test["test_id"])],
            requested_by=str(doctor_id),
            clinical_notes="Rule out malaria",
            priority="routine",
            nhif_number="NHIF-JANE-999",
            scheme_id=str(civil_scheme["scheme_id"])
        )
        print(f"Requested lab tests, request ID: {lab_request_id}")

        # 6. Record Lab Results
        res1_id = await clinic_engine.record_lab_result(
            tenant_id=TENANT_ID,
            request_id=lab_request_id,
            visit_id=visit_id,
            patient_id=patient_id,
            test_id=str(fbc_test["test_id"]),
            test_name="Full Blood Count",
            result_value="Normal",
            technician_id=str(doctor_id)
        )
        res2_id = await clinic_engine.record_lab_result(
            tenant_id=TENANT_ID,
            request_id=lab_request_id,
            visit_id=visit_id,
            patient_id=patient_id,
            test_id=str(malaria_test["test_id"]),
            test_name="Malaria RDT",
            result_value="Positive",
            is_abnormal=True,
            technician_id=str(doctor_id)
        )
        print(f"Recorded lab results: FBC ({res1_id}), Malaria RDT ({res2_id})")

        # 7. Update Consultation details
        await clinic_engine.update_consultation(
            tenant_id=TENANT_ID,
            visit_id=visit_id,
            history="Fever for 3 days, body aches",
            examination="Mild splenomegaly detected",
            diagnosis_primary="B54", # Malaria
            diagnosis_primary_desc="Unspecified malaria",
            treatment_plan="Start AL 20/120 immediately",
        )
        print("Updated consultation with primary diagnosis and treatment plan.")

        # 8. Close visit and bill (Civil servants scheme has 0% copay -> NHIF covers all)
        billing_res = await clinic_engine.close_visit_and_bill(
            tenant_id=TENANT_ID,
            visit_id=visit_id,
            session_id=str(session_id),
            terminal_id=str(terminal_id),
            payment_method="nhif",
            discharge_summary="Diagnosed with Malaria, prescribed AL.",
            nhif_number="NHIF-JANE-999",
            scheme_id=str(civil_scheme["scheme_id"])
        )
        print("Closed visit and billed successfully:")
        print(f"  Gross Total: KES {billing_res['gross_total']}")
        print(f"  NHIF Covered: KES {billing_res['nhif_amount']}")
        print(f"  Patient Copay: KES {billing_res['patient_amount']}")
        print(f"  Journal ID: {billing_res['journal_id']}")

        # Assert correct NHIF and patient splits
        # FBC (500) + Malaria (300) + Consultation (1500) = 2300 gross.
        # Civil scheme copay_percent = 0.0 -> NHIF covers 2300.00, Patient covers 0.00.
        assert billing_res["gross_total"] == 2300.00
        assert billing_res["nhif_amount"] == 2300.00
        assert billing_res["patient_amount"] == 0.00

        # Verify GL Balance for Clinic Consult/Lab Revenue (Account 4020)
        bal_4020 = await gl_engine.get_account_balance(
            str((await gl_engine.get_account_by_code(TENANT_ID, "4020"))["account_id"])
        )
        # Normal balance of revenue is credit. get_account_balance returns debit - credit.
        # So credit posting of 2300.00 gives balance -2300.00
        assert bal_4020 == Decimal("-2300.00")

        # 9. Generate prescription from clinic visit
        drug_orders = [
            {"drug_id": None, "drug_name": "Artemether-Lumefantrine", "dose": "1 tab", "frequency": "BD", "duration": "3 days", "quantity": 6}
        ]
        # First, add drugs to the pharmacy registry so we can map them
        al_drug_payload = {
            "category_id": str(pom_cat["category_id"]),
            "generic_name": "Artemether-Lumefantrine",
            "brand_name": "Coartem",
            "dosage_form": "tablet",
            "strength": "20/120mg",
            "pack_size": "24 tabs",
            "unit_price": 50.00,
            "unit_cost": 30.00,
            "nhif_covered": True,
            "nhif_rate": 50.00,
            "ppb_reg_number": "PPB-DRUG-888"
        }
        al_drug_id = await pharmacy_engine.add_drug(TENANT_ID, al_drug_payload)
        drug_orders[0]["drug_id"] = al_drug_id
        print(f"Added Coartem drug to pharmacy, ID: {al_drug_id}")

        # Also let's add a controlled substance to verify controlled logs work
        morphine_payload = {
            "category_id": str(controlled_cat["category_id"]),
            "generic_name": "Morphine Sulphate",
            "brand_name": "MST Continus",
            "dosage_form": "tablet",
            "strength": "10mg",
            "pack_size": "30 tabs",
            "unit_price": 200.00,
            "unit_cost": 120.00,
            "nhif_covered": False,
            "ppb_reg_number": "PPB-CTRL-777"
        }
        morphine_id = await pharmacy_engine.add_drug(TENANT_ID, morphine_payload)
        print(f"Added Controlled drug (Morphine) to pharmacy, ID: {morphine_id}")

        # Generate prescription
        rx_id = await clinic_engine.generate_prescription_for_pharmacy(
            tenant_id=TENANT_ID,
            visit_id=visit_id,
            doctor_id=str(doctor_id),
            drug_orders=drug_orders
        )
        print(f"Generated prescription, ID: {rx_id}")

        # 10. Validate prescription
        val_res = await pharmacy_engine.validate_prescription(rx_id, TENANT_ID)
        assert val_res["valid"] is True
        print("Prescription validation passed.")

        # 11. Receive Stock
        al_inv_id = await pharmacy_engine.receive_stock(
            tenant_id=TENANT_ID,
            drug_id=al_drug_id,
            batch_number="BATCH-AL-01",
            quantity=Decimal("100"),
            unit_cost=Decimal("30.00"),
            expiry_date=date.today() + timedelta(days=365),
            supplier="Kenya Medical Supplies Authority (KEMSA)",
            grn_number="GRN-AL-999"
        )
        # Receive controlled stock
        morphine_inv_id = await pharmacy_engine.receive_stock(
            tenant_id=TENANT_ID,
            drug_id=morphine_id,
            batch_number="BATCH-MPH-02",
            quantity=Decimal("20"),
            unit_cost=Decimal("120.00"),
            expiry_date=date.today() + timedelta(days=730),
            supplier="KEMSA",
            grn_number="GRN-MPH-888"
        )
        print(f"Received stock. Coartem stock ID: {al_inv_id}, Morphine stock ID: {morphine_inv_id}")

        # Verify controlled balance and log for Morphine receipt
        morphine_bal = await pool.fetchval(
            "SELECT balance_after FROM pharmacy_controlled_log WHERE drug_id = $1 AND batch_number = 'BATCH-MPH-02'",
            uuid.UUID(morphine_id)
        )
        assert morphine_bal == 20.00
        print("Controlled substances register logged receipt correctly.")

        # 12. Dispense Prescription
        dispense_payload = [
            {
                "drug_id": al_drug_id,
                "batch_number": "BATCH-AL-01",
                "quantity": 6,
                "dosage_instructions": "1 tab twice daily for 3 days",
                "unit_price": 50.00,
                "nhif_covered": True,
                "nhif_rate": 50.00
            }
        ]
        
        dispense_res = await pharmacy_engine.dispense(
            tenant_id=TENANT_ID,
            session_id=str(session_id),
            terminal_id=str(terminal_id),
            patient_name="Jane Doe",
            items=dispense_payload,
            dispensed_by="pharmacist_001",
            payment_method="nhif",
            prescription_id=rx_id,
            patient_id=patient_id,
            patient_nhif="NHIF-JANE-999",
            scheme_id=str(civil_scheme["scheme_id"])
        )
        print("Dispensed Coartem prescription successfully:")
        print(f"  Subtotal: KES {dispense_res['subtotal']}")
        print(f"  NHIF Covered: KES {dispense_res['nhif_amount']}")
        print(f"  Patient Copay: KES {dispense_res['patient_amount']}")
        print(f"  Journal ID: {dispense_res['journal_id']}")

        # AL price = 50.00 * 6 = 300.00 gross.
        # Civil servants scheme NHIF covers 100% -> NHIF amount = 300.00, Patient = 0.00
        assert dispense_res["subtotal"] == 300.00
        assert dispense_res["nhif_amount"] == 300.00
        assert dispense_res["patient_amount"] == 0.00

        # Verify stock was deducted: 100 - 6 = 94
        al_qty = await pool.fetchval(
            "SELECT quantity FROM pharmacy_inventory WHERE drug_id = $1 AND batch_number = 'BATCH-AL-01'",
            uuid.UUID(al_drug_id)
        )
        assert al_qty == 94.00
        print("Stock successfully deducted from pharmacy inventory.")

        # Let's dispense controlled Morphine to make sure controlled log is populated on dispensing
        ctrl_disp_payload = [
            {
                "drug_id": morphine_id,
                "batch_number": "BATCH-MPH-02",
                "quantity": 2,
                "dosage_instructions": "1 tab daily",
                "unit_price": 200.00
            }
        ]
        ctrl_dispense_res = await pharmacy_engine.dispense(
            tenant_id=TENANT_ID,
            session_id=str(session_id),
            terminal_id=str(terminal_id),
            patient_name="Jane Doe",
            items=ctrl_disp_payload,
            dispensed_by="pharmacist_001",
            payment_method="cash",
            patient_id=patient_id
        )
        print("Dispensed Morphine (Controlled) successfully.")
        
        # Verify Morphine stock was deducted: 20 - 2 = 18
        morphine_qty = await pool.fetchval(
            "SELECT quantity FROM pharmacy_inventory WHERE drug_id = $1 AND batch_number = 'BATCH-MPH-02'",
            uuid.UUID(morphine_id)
        )
        assert morphine_qty == 18.00

        # Verify controlled balance and log for Morphine dispensing
        morphine_logs = await pool.fetch(
            "SELECT movement_type, quantity, balance_after FROM pharmacy_controlled_log WHERE drug_id = $1 ORDER BY created_at ASC",
            uuid.UUID(morphine_id)
        )
        assert len(morphine_logs) == 2
        assert morphine_logs[0]["movement_type"] == "receipt"
        assert morphine_logs[0]["quantity"] == 20.00
        assert morphine_logs[0]["balance_after"] == 20.00
        
        assert morphine_logs[1]["movement_type"] == "dispensing"
        assert morphine_logs[1]["quantity"] == -2.00
        assert morphine_logs[1]["balance_after"] == 18.00
        print("Controlled substances register logged dispensing correctly.")

        # Verify prescription status is updated to 'dispensed'
        rx_status = await pool.fetchval(
            "SELECT status FROM pharmacy_prescriptions WHERE prescription_id = $1",
            uuid.UUID(rx_id)
        )
        assert rx_status == "dispensed"

        print("\nINTEGRATION TESTS PASSED SUCCESSFULLY!")
        
    except Exception as e:
        print(f"\nTEST FAILED WITH ERROR: {e}")
        import traceback
        traceback.print_exc()
        raise e
    finally:
        await pool.close()


if __name__ == "__main__":
    asyncio.run(run_integration_test())
