# senti_ml/business/payroll/engine.py
# Kenya payroll engine — all statutory calculations delegated to FEE engine

import uuid, logging
from datetime import date
from decimal import Decimal
from typing import Optional
import asyncpg, httpx

from ..gl.engine import GLEngine, d

logger = logging.getLogger("payroll_engine")

FEE_ENGINE_URL = "http://localhost:8300"


class PayrollEngine:
    """
    Kenya payroll engine.
    Statutory deductions (PAYE, NHIF, NSSF, Housing Levy, NITA)
    are computed exclusively by the FEE engine.
    No in-line tax math in this file.
    """

    def __init__(self, db: asyncpg.Pool, gl: GLEngine):
        self.db  = db
        self.gl  = gl
        self.fee = httpx.AsyncClient(base_url=FEE_ENGINE_URL, timeout=10)

    async def calculate_slip(self, employee: dict, period: str) -> dict:
        """
        Calculate a single payslip using the FEE engine for all Kenya statutory math.
        Returns full slip breakdown.
        """
        basic_salary = d(employee.get("basic_salary", 0))

        # Allowances
        allowances = employee.get("allowances", [])
        total_allowances = sum(d(a["amount"]) for a in allowances)
        gross_pay        = basic_salary + total_allowances

        # Delegate all statutory calculations to FEE engine
        fee_payload = {
            "formula":     "kenya_payroll_full",
            "gross_salary": float(gross_pay),
            "period":       period,
            "employee": {
                "kra_pin":    employee.get("kra_pin"),
                "employment_type": employee.get("employment_type", "permanent"),
            },
        }

        try:
            fee_resp = await self.fee.post("/calculate", json=fee_payload)
            fee_data = fee_resp.json()
        except Exception as e:
            logger.error(f"FEE engine call failed for payroll: {e}")
            raise RuntimeError(f"FEE engine unavailable — payroll cannot be processed: {e}")

        calc = fee_data.get("result", {})

        paye                   = d(calc.get("paye", 0))
        nhif_employee          = d(calc.get("nhif_employee", 0))
        nssf_employee          = d(calc.get("nssf_employee", 0))
        housing_levy_employee  = d(calc.get("housing_levy_employee", 0))
        nhif_employer          = d(calc.get("nhif_employer", 0))
        nssf_employer          = d(calc.get("nssf_employer", 0))
        housing_levy_employer  = d(calc.get("housing_levy_employer", 0))
        nita_levy              = d(calc.get("nita_levy", 0))
        personal_relief        = d(calc.get("personal_relief", 2400))
        insurance_relief       = d(calc.get("insurance_relief", 0))

        # Other deductions (loans, advances, etc.)
        other_deductions     = employee.get("deductions", [])
        total_other          = sum(d(dd["amount"]) for dd in other_deductions)

        total_statutory = paye + nhif_employee + nssf_employee + housing_levy_employee
        total_deductions = total_statutory + total_other
        net_pay          = gross_pay - total_deductions

        return {
            "employee_id":          employee.get("employee_id"),
            "period":               period,
            "basic_salary":         float(basic_salary),
            "allowances":           allowances,
            "gross_pay":            float(gross_pay),
            "paye":                 float(paye),
            "nhif_employee":        float(nhif_employee),
            "nssf_employee":        float(nssf_employee),
            "housing_levy_employee":float(housing_levy_employee),
            "nhif_employer":        float(nhif_employer),
            "nssf_employer":        float(nssf_employer),
            "housing_levy_employer":float(housing_levy_employer),
            "nita_levy":            float(nita_levy),
            "personal_relief":      float(personal_relief),
            "insurance_relief":     float(insurance_relief),
            "other_deductions":     other_deductions,
            "total_deductions":     float(total_deductions),
            "net_pay":              float(net_pay),
            "fee_calculation":      calc,
        }

    async def create_payroll_run(
        self,
        tenant_id:   str,
        period:      str,
        pay_date:    date,
        employee_ids: list[str] = None,
        created_by:  str = None,
    ) -> str:
        """
        Create and calculate a payroll run for all active employees (or specified subset).
        Does not post GL — use approve_and_post() for that.
        """
        employees = await self._load_employees(tenant_id, employee_ids)
        if not employees:
            raise ValueError(f"No active employees found for tenant {tenant_id}")

        run_id     = str(uuid.uuid4())
        run_number = await self._next_run_number(tenant_id)

        await self.db.execute(
            """INSERT INTO payroll_runs
               (run_id, tenant_id, period, run_number, pay_date, status)
               VALUES ($1, $2, $3, $4, $5, 'draft')""",
            uuid.UUID(run_id), tenant_id, period, run_number, pay_date,
        )

        totals = {
            "gross_payroll": Decimal("0.00"),
            "total_paye":    Decimal("0.00"),
            "total_nhif":    Decimal("0.00"),
            "total_nssf":    Decimal("0.00"),
            "total_housing": Decimal("0.00"),
            "total_nita":    Decimal("0.00"),
            "total_deductions": Decimal("0.00"),
            "net_payroll":   Decimal("0.00"),
        }

        for emp in employees:
            slip = await self.calculate_slip(dict(emp), period)

            await self.db.execute(
                """INSERT INTO payroll_slips
                   (slip_id, tenant_id, run_id, employee_id, period,
                    basic_salary, allowances, gross_pay,
                    paye, nhif_employee, nssf_employee, housing_levy_employee,
                    nhif_employer, nssf_employer, housing_levy_employer, nita_levy,
                    other_deductions, total_deductions, net_pay,
                    personal_relief, insurance_relief, fee_calculation)
                   VALUES ($1,$2,$3,$4,$5,$6,$7::jsonb,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17::jsonb,$18,$19,$20,$21,$22::jsonb)""",
                uuid.UUID(str(uuid.uuid4())), tenant_id, uuid.UUID(run_id),
                uuid.UUID(slip["employee_id"]), period,
                slip["basic_salary"],
                str(slip["allowances"]).replace("'", '"'),
                slip["gross_pay"],
                slip["paye"], slip["nhif_employee"], slip["nssf_employee"], slip["housing_levy_employee"],
                slip["nhif_employer"], slip["nssf_employer"], slip["housing_levy_employer"], slip["nita_levy"],
                str(slip["other_deductions"]).replace("'", '"'),
                slip["total_deductions"], slip["net_pay"],
                slip["personal_relief"], slip["insurance_relief"],
                str(slip["fee_calculation"]).replace("'", '"'),
            )

            totals["gross_payroll"] += d(slip["gross_pay"])
            totals["total_paye"]    += d(slip["paye"])
            totals["total_nhif"]    += d(slip["nhif_employee"])
            totals["total_nssf"]    += d(slip["nssf_employee"])
            totals["total_housing"] += d(slip["housing_levy_employee"])
            totals["total_nita"]    += d(slip["nita_levy"])
            totals["total_deductions"] += d(slip["total_deductions"])
            totals["net_payroll"]   += d(slip["net_pay"])

        await self.db.execute(
            """UPDATE payroll_runs SET
               employee_count   = $1,
               gross_payroll    = $2,
               total_paye       = $3,
               total_nhif       = $4,
               total_nssf       = $5,
               total_housing    = $6,
               total_nita       = $7,
               total_deductions = $8,
               net_payroll      = $9
               WHERE run_id = $10""",
            len(employees),
            float(totals["gross_payroll"]), float(totals["total_paye"]),
            float(totals["total_nhif"]),   float(totals["total_nssf"]),
            float(totals["total_housing"]),float(totals["total_nita"]),
            float(totals["total_deductions"]), float(totals["net_payroll"]),
            uuid.UUID(run_id),
        )

        logger.info(f"Payroll run {run_number} created: {len(employees)} employees, gross={totals['gross_payroll']}")
        return run_id

    async def approve_and_post(self, run_id: str, approved_by: str) -> str:
        """
        Approve payroll run and post comprehensive GL entry.

        GL entry:
        DR  Salaries and Wages Expense        (gross payroll)
        DR  NSSF Employer Contribution        (employer NSSF)
        DR  NHIF Employer Contribution        (employer NHIF)
        DR  Housing Levy Employer             (employer housing levy)
        DR  NITA Levy Expense                 (NITA)
        CR  PAYE Payable                      (employee PAYE)
        CR  NHIF Payable                      (both employee + employer)
        CR  NSSF Payable                      (both employee + employer)
        CR  Housing Levy Payable              (both)
        CR  NITA Payable                      (NITA)
        CR  Net Salaries Payable / Bank       (net pay)
        """
        # P0-8: two concurrent approvals both read status = 'draft' and both posted the full payroll journal to the
        # GL (double expense, double PAYE/NSSF/levy liabilities). The run row is now locked for the whole approval:
        # a second approval waits, then finds the run no longer 'draft' and is refused. The journal is posted over
        # HTTP (the ledger route), so it is not part of this transaction; if that call fails, the transaction rolls
        # back and the run stays 'draft' for a retry.
        async with self.db.acquire() as conn:
            async with conn.transaction():
                run = await conn.fetchrow(
                    "SELECT * FROM payroll_runs WHERE run_id = $1 AND status = 'draft' FOR UPDATE",
                    uuid.UUID(run_id),
                )
                if not run:
                    raise ValueError(f"Payroll run {run_id} not found or not in draft status")
                journal_id = await self._post_payroll_journal(conn, run, run_id)
                await conn.execute(
                    """UPDATE payroll_runs SET
                       status = 'approved', approved_by = $1, approved_at = NOW(), journal_id = $2
                       WHERE run_id = $3""",
                    approved_by, uuid.UUID(journal_id), uuid.UUID(run_id),
                )
        return journal_id

    async def _post_payroll_journal(self, conn, run, run_id: str) -> str:
        """Posts the approved run's GL entry (see approve_and_post); called with the run row locked."""

        gross      = d(run["gross_payroll"])
        paye       = d(run["total_paye"])
        nhif_ee    = d(run["total_nhif"])
        nssf_ee    = d(run["total_nssf"])
        housing_ee = d(run["total_housing"])
        nita       = d(run["total_nita"])
        net        = d(run["net_payroll"])

        # Fetch employer contributions from slips
        employer_totals = await conn.fetchrow(
            """SELECT
               COALESCE(SUM(nhif_employer), 0)          AS nhif_er,
               COALESCE(SUM(nssf_employer), 0)          AS nssf_er,
               COALESCE(SUM(housing_levy_employer), 0)  AS housing_er
               FROM payroll_slips WHERE run_id = $1""",
            uuid.UUID(run_id),
        )
        nhif_er    = d(employer_totals["nhif_er"])
        nssf_er    = d(employer_totals["nssf_er"])
        housing_er = d(employer_totals["housing_er"])

        total_nhif    = nhif_ee + nhif_er
        total_nssf    = nssf_ee + nssf_er
        total_housing = housing_ee + housing_er

        journal_id = await self.gl.post_journal_entry(
            tenant_id  = run["tenant_id"],
            date_val   = run["pay_date"],
            narration  = f"Payroll — {run['period']} ({run['employee_count']} employees)",
            lines      = [
                # Debits (expenses)
                {"account_code": "5110", "debit": float(gross),      "credit": 0, "description": "Gross salaries"},
                {"account_code": "5111", "debit": float(nssf_er),    "credit": 0, "description": "NSSF employer"},
                {"account_code": "5112", "debit": float(nhif_er),    "credit": 0, "description": "NHIF employer"},
                {"account_code": "5113", "debit": float(housing_er), "credit": 0, "description": "Housing levy employer"},
                # Credits (liabilities)
                {"account_code": "2030", "debit": 0, "credit": float(paye),         "description": "PAYE payable"},
                {"account_code": "2031", "debit": 0, "credit": float(total_nhif),   "description": "NHIF payable"},
                {"account_code": "2032", "debit": 0, "credit": float(total_nssf),   "description": "NSSF payable"},
                {"account_code": "2033", "debit": 0, "credit": float(total_housing),"description": "Housing levy payable"},
                {"account_code": "2034", "debit": 0, "credit": float(nita),         "description": "NITA levy payable"},
                {"account_code": "2010", "debit": 0, "credit": float(net),          "description": "Net salaries payable"},
            ],
            source     = "payroll",
            source_id  = run_id,
        )
        return journal_id

    async def _load_employees(self, tenant_id: str, employee_ids: list[str] = None):
        if employee_ids:
            return await self.db.fetch(
                "SELECT * FROM employees WHERE tenant_id = $1 AND employee_id = ANY($2) AND status = 'active'",
                tenant_id, [uuid.UUID(e) for e in employee_ids],
            )
        return await self.db.fetch(
            "SELECT * FROM employees WHERE tenant_id = $1 AND status = 'active'", tenant_id
        )

    async def _next_run_number(self, tenant_id: str) -> str:
        count = await self.db.fetchval(
            "SELECT COUNT(*) FROM payroll_runs WHERE tenant_id = $1", tenant_id
        )
        return f"PR-{(count or 0) + 1:05d}"
