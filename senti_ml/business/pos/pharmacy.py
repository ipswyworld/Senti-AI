# senti_ml/business/pos/pharmacy.py
# Pharmacy POS vertical — Kenya PPB compliant

import uuid as _real_uuid
import logging, re
from datetime import date, datetime, timezone, timedelta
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

logger = logging.getLogger("pharmacy_engine")

KENYA_VAT = Decimal("0.16")  # VAT on non-essential items
# Note: Most drugs in Kenya are VAT-exempt per Finance Act


class PharmacyEngine:
    """
    Kenya-compliant pharmacy POS vertical.
    Handles: dispensing, prescription validation, NHIF billing,
    controlled substances register, expiry tracking, PPB compliance.
    FEE engine is authoritative for all financial calculations.
    """

    def __init__(self, db: asyncpg.Pool, gl: GLEngine):
        self.db = db
        self.gl = gl

    # ── DRUG MANAGEMENT ───────────────────────────────────────────

    async def add_drug(self, tenant_id: str, drug: dict) -> str:
        drug_id = str(uuid.uuid4())
        await self.db.execute(
            """INSERT INTO pharmacy_drugs
               (drug_id, tenant_id, category_id, generic_name, brand_name,
                dosage_form, strength, pack_size, unit_of_measure,
                ppb_reg_number, manufacturer, atc_code, barcode,
                unit_price, unit_cost, nhif_covered, nhif_rate,
                requires_cold_chain)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)""",
            uuid.UUID(drug_id), tenant_id,
            uuid.UUID(drug["category_id"]) if drug.get("category_id") else None,
            drug["generic_name"], drug.get("brand_name"),
            drug["dosage_form"], drug["strength"],
            drug.get("pack_size", "1"), drug.get("unit_of_measure", "unit"),
            drug.get("ppb_reg_number"), drug.get("manufacturer"),
            drug.get("atc_code"), drug.get("barcode"),
            float(d(drug.get("unit_price", 0))),
            float(d(drug.get("unit_cost", 0))),
            drug.get("nhif_covered", False),
            float(d(drug.get("nhif_rate", 0))) if drug.get("nhif_rate") else None,
            drug.get("requires_cold_chain", False),
        )
        return drug_id

    async def receive_stock(
        self,
        tenant_id:    str,
        drug_id:      str,
        batch_number: str,
        quantity:     Decimal,
        unit_cost:    Decimal,
        expiry_date:  date,
        supplier:     str = None,
        grn_number:   str = None,
        location:     str = "main",
    ) -> str:
        """Receive drug stock. Auto-logs controlled substances."""
        inventory_id = str(uuid.uuid4())
        await self.db.execute(
            """INSERT INTO pharmacy_inventory
               (inventory_id, tenant_id, drug_id, location, batch_number,
                quantity, unit_cost, expiry_date, supplier, grn_number)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
               ON CONFLICT (drug_id, batch_number, location) DO UPDATE SET
                   quantity    = pharmacy_inventory.quantity + EXCLUDED.quantity,
                   unit_cost   = EXCLUDED.unit_cost,
                   updated_at  = NOW()""",
            uuid.UUID(inventory_id), tenant_id, uuid.UUID(drug_id),
            location, batch_number, float(quantity), float(unit_cost),
            expiry_date, supplier, grn_number,
        )

        # Check if controlled — log to controlled substances register
        drug = await self.db.fetchrow(
            """SELECT pd.*, pdc.is_controlled, pdc.ppb_schedule
               FROM pharmacy_drugs pd
               LEFT JOIN pharmacy_drug_categories pdc ON pdc.category_id = pd.category_id
               WHERE pd.drug_id = $1""",
            uuid.UUID(drug_id),
        )
        if drug and drug["is_controlled"]:
            current_balance = await self._controlled_balance(tenant_id, drug_id, batch_number)
            await self._log_controlled(
                tenant_id, drug_id, batch_number, "receipt",
                float(quantity), float(current_balance + quantity),
                grn_number, recorded_by="system",
            )

        logger.info(f"Stock received: drug={drug_id} batch={batch_number} qty={quantity}")
        return inventory_id

    async def check_near_expiry(self, tenant_id: str, days: int = 90) -> list[dict]:
        """List drugs expiring within n days — regulatory requirement."""
        rows = await self.db.fetch(
            """SELECT pi.*, pd.generic_name, pd.brand_name, pd.dosage_form, pd.strength
               FROM pharmacy_inventory pi
               JOIN pharmacy_drugs pd ON pd.drug_id = pi.drug_id
               WHERE pi.tenant_id = $1
                 AND pi.quantity > 0
                 AND pi.expiry_date <= CURRENT_DATE + INTERVAL '%s days'
                 AND pi.is_quarantined = FALSE
               ORDER BY pi.expiry_date ASC""",
            tenant_id, days,
        )
        return [dict(r) for r in rows]

    # ── PRESCRIPTION MANAGEMENT ───────────────────────────────────

    async def create_prescription(
        self,
        tenant_id:       str,
        patient_id:      str,
        patient_name:    str,
        prescriber_name: str,
        prescriber_reg:  str,
        items:           list[dict],  # [{drug_id, dose, frequency, duration, quantity}]
        diagnosis:       str = None,
        diagnosis_icd10: str = None,
        clinic_visit_id: str = None,
        patient_nhif:    str = None,
        valid_days:      int = 30,
        is_external:     bool = False,
    ) -> str:
        rx_id     = str(uuid.uuid4())
        rx_number = await self._next_rx_number(tenant_id)
        valid_until = date.today() + timedelta(days=valid_days)

        # Enrich items with drug names
        enriched = []
        for item in items:
            drug = await self.db.fetchrow(
                "SELECT generic_name, brand_name, dosage_form, strength FROM pharmacy_drugs WHERE drug_id = $1",
                uuid.UUID(item["drug_id"]),
            )
            enriched.append({
                **item,
                "drug_name": f"{drug['generic_name']} {drug['strength']}" if drug else item.get("drug_name", ""),
            })

        import json
        await self.db.execute(
            """INSERT INTO pharmacy_prescriptions
               (prescription_id, tenant_id, prescription_number, patient_id, patient_name,
                patient_nhif, prescriber_name, prescriber_reg, clinic_visit_id,
                valid_until, diagnosis, diagnosis_icd10, items, is_external)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13::jsonb,$14)""",
            uuid.UUID(rx_id), tenant_id, rx_number,
            uuid.UUID(patient_id) if patient_id else None,
            patient_name, patient_nhif, prescriber_name, prescriber_reg,
            uuid.UUID(clinic_visit_id) if clinic_visit_id else None,
            valid_until, diagnosis, diagnosis_icd10,
            json.dumps(enriched), is_external,
        )
        return rx_id

    async def validate_prescription(self, prescription_id: str, tenant_id: str) -> dict:
        """Validate prescription before dispensing."""
        rx = await self.db.fetchrow(
            "SELECT * FROM pharmacy_prescriptions WHERE prescription_id = $1 AND tenant_id = $2",
            uuid.UUID(prescription_id), tenant_id,
        )
        if not rx:
            return {"valid": False, "reason": "Prescription not found"}
        if rx["status"] == "dispensed":
            return {"valid": False, "reason": "Prescription already fully dispensed"}
        if rx["status"] == "expired":
            return {"valid": False, "reason": "Prescription has expired"}
        if rx["valid_until"] and rx["valid_until"] < date.today():
            return {"valid": False, "reason": f"Prescription expired on {rx['valid_until']}"}
        return {"valid": True, "prescription": dict(rx)}

    # ── DISPENSING ────────────────────────────────────────────────

    async def dispense(
        self,
        tenant_id:       str,
        session_id:      str,
        terminal_id:     str,
        patient_name:    str,
        items:           list[dict],
        # [{drug_id, batch_number, quantity, dosage_instructions,
        #   unit_price, nhif_covered, nhif_rate}]
        dispensed_by:    str,
        payment_method:  str = "cash",
        mpesa_receipt:   str = None,
        prescription_id: str = None,
        patient_id:      str = None,
        patient_nhif:    str = None,
        scheme_id:       str = None,
    ) -> dict:
        """
        Dispense drugs.
        Automatically:
        - Validates stock availability and expiry
        - Calculates NHIF vs patient split
        - Deducts inventory
        - Logs controlled substances
        - Posts GL entry (Drugs Revenue + Inventory COGS)
        - Links to NHIF claim if applicable
        """
        # Validate and price each item
        priced_items  = []
        total         = Decimal("0.00")
        nhif_total    = Decimal("0.00")
        patient_total = Decimal("0.00")

        for item in items:
            stock = await self.db.fetchrow(
                """SELECT pi.*, pd.generic_name, pd.brand_name, pd.strength,
                          pd.dosage_form, pd.requires_cold_chain,
                          pdc.is_controlled, pdc.ppb_schedule
                   FROM pharmacy_inventory pi
                   JOIN pharmacy_drugs pd ON pd.drug_id = pi.drug_id
                   LEFT JOIN pharmacy_drug_categories pdc ON pdc.category_id = pd.category_id
                   WHERE pi.drug_id = $1
                     AND pi.batch_number = $2
                     AND pi.location = 'main'
                     AND pi.is_quarantined = FALSE""",
                uuid.UUID(item["drug_id"]), item["batch_number"],
            )
            if not stock:
                raise ValueError(f"Drug {item['drug_id']} batch {item['batch_number']} not found in stock")

            qty = d(item["quantity"])
            if d(stock["available_qty"]) < qty:
                raise ValueError(
                    f"{stock['generic_name']} {stock['strength']}: "
                    f"requested {qty} but only {stock['available_qty']} available"
                )

            if stock["expiry_date"] <= date.today():
                raise ValueError(
                    f"{stock['generic_name']} {stock['strength']}: "
                    f"batch {item['batch_number']} expired on {stock['expiry_date']}"
                )

            unit_price   = d(item.get("unit_price") or stock["unit_cost"] * Decimal("1.3"))
            line_total   = qty * unit_price
            nhif_covered = item.get("nhif_covered", False) and bool(patient_nhif)
            nhif_rate    = d(item.get("nhif_rate", 0))
            nhif_amount  = min(line_total, qty * nhif_rate) if nhif_covered else Decimal("0.00")
            patient_amount = line_total - nhif_amount

            priced_items.append({
                **item,
                "drug_name":          f"{stock['generic_name']} {stock['strength']}",
                "dosage_form":        stock["dosage_form"],
                "unit_price":         float(unit_price),
                "line_total":         float(line_total),
                "nhif_amount":        float(nhif_amount),
                "patient_amount":     float(patient_amount),
                "unit_cost":          float(d(stock["unit_cost"])),
                "is_controlled":      stock["is_controlled"],
                "ppb_schedule":       stock["ppb_schedule"],
            })
            total         += line_total
            nhif_total    += nhif_amount
            patient_total += patient_amount

        # Create dispensing record
        dispensing_id     = str(uuid.uuid4())
        dispensing_number = await self._next_dispensing_number(tenant_id)

        import json
        await self.db.execute(
            """INSERT INTO pharmacy_dispensing
               (dispensing_id, tenant_id, dispensing_number, prescription_id,
                session_id, terminal_id, patient_id, patient_name, patient_nhif,
                dispensed_by, items, subtotal, nhif_amount, patient_amount,
                payment_method, mpesa_receipt)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11::jsonb,$12,$13,$14,$15,$16)""",
            uuid.UUID(dispensing_id), tenant_id, dispensing_number,
            uuid.UUID(prescription_id) if prescription_id else None,
            uuid.UUID(session_id), uuid.UUID(terminal_id),
            uuid.UUID(patient_id) if patient_id else None,
            patient_name, patient_nhif, dispensed_by,
            json.dumps(priced_items),
            float(total), float(nhif_total), float(patient_total),
            payment_method, mpesa_receipt,
        )

        # Deduct inventory + log controlled substances
        for item in priced_items:
            await self._deduct_pharmacy_stock(
                tenant_id, item["drug_id"], item["batch_number"],
                d(item["quantity"]), dispensing_id,
            )
            if item.get("is_controlled"):
                rx = await self.db.fetchrow(
                    "SELECT prescriber_name, prescriber_reg FROM pharmacy_prescriptions WHERE prescription_id = $1",
                    uuid.UUID(prescription_id),
                ) if prescription_id else None

                balance = await self._controlled_balance(tenant_id, item["drug_id"], item["batch_number"])
                await self._log_controlled(
                    tenant_id, item["drug_id"], item["batch_number"],
                    "dispensing", -float(d(item["quantity"])), float(balance - d(item["quantity"])),
                    dispensing_id, patient_name=patient_name,
                    prescriber_name=rx["prescriber_name"] if rx else None,
                    prescriber_reg=rx["prescriber_reg"] if rx else None,
                    recorded_by=dispensed_by,
                )

        # Create NHIF claim if applicable
        nhif_claim_id = None
        if nhif_total > Decimal("0.00") and patient_nhif:
            nhif_claim_id = await self._create_nhif_claim(
                tenant_id, patient_id, patient_nhif, scheme_id,
                "pharmacy", priced_items, float(total),
                float(nhif_total), float(patient_total),
            )
            await self.db.execute(
                "UPDATE pharmacy_dispensing SET nhif_claim_id = $1 WHERE dispensing_id = $2",
                uuid.UUID(nhif_claim_id), uuid.UUID(dispensing_id),
            )

        # Update prescription status
        if prescription_id:
            await self.db.execute(
                "UPDATE pharmacy_prescriptions SET status = 'dispensed', dispensed_by = $1, dispensed_at = NOW() WHERE prescription_id = $2",
                dispensed_by, uuid.UUID(prescription_id),
            )

        # Post GL entry
        journal_id = await self._post_dispensing_gl(
            tenant_id, dispensing_id, total, nhif_total,
            patient_total, payment_method, priced_items,
        )
        await self.db.execute(
            "UPDATE pharmacy_dispensing SET journal_id = $1 WHERE dispensing_id = $2",
            uuid.UUID(journal_id), uuid.UUID(dispensing_id),
        )

        return {
            "dispensing_id":     dispensing_id,
            "dispensing_number": dispensing_number,
            "items":             priced_items,
            "subtotal":          float(total),
            "nhif_amount":       float(nhif_total),
            "patient_amount":    float(patient_total),
            "nhif_claim_id":     nhif_claim_id,
            "journal_id":        journal_id,
            "payment_method":    payment_method,
            "mpesa_receipt":     mpesa_receipt,
        }

    # ── GL POSTING ────────────────────────────────────────────────

    async def _post_dispensing_gl(
        self,
        tenant_id:      str,
        source_id:      str,
        total:          Decimal,
        nhif_amount:    Decimal,
        patient_amount: Decimal,
        payment_method: str,
        items:          list[dict],
    ) -> str:
        cogs = sum(
            d(i["unit_cost"]) * d(i["quantity"]) for i in items
        )
        debit_account = {
            "cash":   "1010",
            "mpesa":  "1020",
            "card":   "1030",
            "credit": "1040",
            "nhif":   "1040",
        }.get(payment_method, "1010")

        lines = [
            {"account_code": debit_account, "debit": float(patient_amount), "credit": 0, "description": "Pharmacy cash/patient"},
            {"account_code": "1040",        "debit": float(nhif_amount),    "credit": 0, "description": "NHIF receivable"},
            {"account_code": "4010",        "debit": 0, "credit": float(total), "description": "Pharmacy dispensing revenue"},
            {"account_code": "5010",        "debit": float(cogs), "credit": 0,  "description": "Cost of drugs dispensed"},
            {"account_code": "1050",        "debit": 0, "credit": float(cogs),  "description": "Inventory reduction"},
        ]
        return await self.gl.post_journal_entry(
            tenant_id = tenant_id,
            date_val  = date.today(),
            narration = f"Pharmacy dispensing {source_id[:8]}",
            lines     = lines,
            source    = "pharmacy",
            source_id = source_id,
        )

    # ── HELPERS ───────────────────────────────────────────────────

    async def _deduct_pharmacy_stock(
        self, tenant_id: str, drug_id: str, batch_number: str,
        qty: Decimal, source_id: str,
    ):
        row = await self.db.fetchrow(
            "SELECT quantity FROM pharmacy_inventory WHERE drug_id = $1 AND batch_number = $2 AND location = 'main'",
            uuid.UUID(drug_id), batch_number,
        )
        new_qty = max(Decimal("0.0000"), d(row["quantity"]) - qty) if row else Decimal("0.0000")
        await self.db.execute(
            "UPDATE pharmacy_inventory SET quantity = $1, updated_at = NOW() WHERE drug_id = $2 AND batch_number = $3 AND location = 'main'",
            float(new_qty), uuid.UUID(drug_id), batch_number,
        )

    async def _controlled_balance(self, tenant_id: str, drug_id: str, batch_number: str) -> Decimal:
        row = await self.db.fetchrow(
            "SELECT balance_after FROM pharmacy_controlled_log WHERE drug_id = $1 AND batch_number = $2 ORDER BY created_at DESC LIMIT 1",
            uuid.UUID(drug_id), batch_number,
        )
        return d(row["balance_after"]) if row else Decimal("0.00")

    async def _log_controlled(
        self, tenant_id: str, drug_id: str, batch_number: str,
        movement_type: str, quantity: float, balance_after: float,
        reference_id: str = None, patient_name: str = None,
        prescriber_name: str = None, prescriber_reg: str = None,
        witnessed_by: str = None, recorded_by: str = "system",
        notes: str = None,
    ):
        await self.db.execute(
            """INSERT INTO pharmacy_controlled_log
               (tenant_id, drug_id, batch_number, movement_type, quantity, balance_after,
                reference_id, patient_name, prescriber_name, prescriber_reg,
                witnessed_by, recorded_by, notes)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)""",
            tenant_id, uuid.UUID(drug_id), batch_number, movement_type,
            quantity, balance_after, reference_id, patient_name,
            prescriber_name, prescriber_reg, witnessed_by, recorded_by, notes,
        )

    async def _create_nhif_claim(
        self, tenant_id: str, patient_id: str, nhif_number: str,
        scheme_id: str, claim_type: str, items: list, gross: float,
        nhif_amount: float, patient_amount: float,
    ) -> str:
        import json
        claim_id     = str(uuid.uuid4())
        claim_number = f"CLM-{claim_id[:8].upper()}"
        await self.db.execute(
            """INSERT INTO nhif_claims
               (claim_id, tenant_id, claim_number, patient_id, scheme_id,
                nhif_number, visit_date, claim_type, items,
                gross_amount, nhif_amount, patient_amount)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9::jsonb,$10,$11,$12)""",
            uuid.UUID(claim_id), tenant_id, claim_number,
            uuid.UUID(patient_id) if patient_id else None,
            uuid.UUID(scheme_id) if scheme_id else None,
            nhif_number, date.today(), claim_type,
            json.dumps(items), gross, nhif_amount, patient_amount,
        )
        return claim_id

    async def _next_rx_number(self, tenant_id: str) -> str:
        count = await self.db.fetchval(
            "SELECT COUNT(*) FROM pharmacy_prescriptions WHERE tenant_id = $1", tenant_id
        )
        return f"RX-{(count or 0) + 1:07d}"

    async def _next_dispensing_number(self, tenant_id: str) -> str:
        count = await self.db.fetchval(
            "SELECT COUNT(*) FROM pharmacy_dispensing WHERE tenant_id = $1", tenant_id
        )
        return f"DSP-{(count or 0) + 1:08d}"
