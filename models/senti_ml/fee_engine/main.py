# senti_ml/fee_engine/main.py
# Port: 8300 — Fee Engine (deterministic financial calculations)
#
# AUDIT REMEDIATION (SENTI_V2_MULTI_PERSONA_AUDIT_2026-08-06.md, Parts I/J/K):
# The Dockerfile.fee CMD points uvicorn at `senti_ml.fee_engine.main:app`, but
# this module never existed — only capital_adequacy.py lived here. The service
# therefore crash-looped on every `docker compose up`, and the gateway's
# /api/v2/financial/* routes always returned 502 downstream_unavailable. The
# tax MATH was correct and property-tested (Part J: PAYE/NSSF verified against
# KRA 2024) but was wired to nothing. This file is the missing entrypoint: a
# FastAPI app that dispatches the endpoints the Rust gateway (core/api/src/api/
# proxy.rs, FEE_ENGINE_URL) already proxies to, into the real SentiCalculator.
#
# Endpoints match proxy.rs exactly:
#   POST /api/v2/fee/{paye,emi,par,vat,tot,nhif,nssf,housing-levy,payroll}
# (capital-adequacy is proxied to business_engine, not here.)

import logging
from typing import Any, Dict

from fastapi import FastAPI, HTTPException
from pydantic import BaseModel

logger = logging.getLogger("fee_engine")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

# Dual-path import: in-container Dockerfile.fee copies tools/formulas/ to
# senti_ml/core_formulas/; local dev has it at models/senti_ml/tools/formulas/.
# Same try/except pattern knowledge_worker/main.py uses.
try:
    from senti_ml.core_formulas.financial_calculator import calculator  # container
except ModuleNotFoundError:
    import sys
    from pathlib import Path
    tools_dir = Path(__file__).resolve().parents[1] / "tools"
    sys.path.insert(0, str(tools_dir))
    from formulas.financial_calculator import calculator  # local dev

app = FastAPI(title="Senti Fee Engine", version="1.0.0")


class FeeRequest(BaseModel):
    # Deliberately permissive: the gateway forwards whatever JSON the frontend
    # sends. We accept arbitrary keys and pass them as kwargs to the calculator,
    # which validates argument names itself and returns {"error": ...} on bad
    # input (see SentiCalculator.run). This mirrors proxy_post's opaque forward.
    class Config:
        extra = "allow"


def _run(name: str, payload: Dict[str, Any]) -> Dict[str, Any]:
    result = calculator.run(name, **payload)
    if isinstance(result, dict) and "error" in result:
        # 422: the math module rejected the arguments (wrong/missing fields).
        raise HTTPException(status_code=422, detail=result["error"])
    return result


def _payload(req: FeeRequest) -> Dict[str, Any]:
    return req.model_dump(exclude_unset=True)


@app.get("/health")
async def health():
    return {
        "status": "ok",
        "service": "Senti Fee Engine",
        "calculators_registered": len(calculator.dispatch),
    }


@app.post("/api/v2/fee/paye")
async def paye(req: FeeRequest):
    return _run("paye", _payload(req))


@app.post("/api/v2/fee/vat")
async def vat(req: FeeRequest):
    return _run("vat_kenya", _payload(req))


@app.post("/api/v2/fee/tot")
async def turnover_tax(req: FeeRequest):
    return _run("turnover_tax_kenya", _payload(req))


@app.post("/api/v2/fee/nssf")
async def nssf(req: FeeRequest):
    return _run("nssf", _payload(req))


@app.post("/api/v2/fee/housing-levy")
async def housing_levy(req: FeeRequest):
    return _run("housing_levy", _payload(req))


@app.post("/api/v2/fee/nhif")
async def nhif(req: FeeRequest):
    # NHIF was replaced by SHIF (Social Health Insurance Fund) in Oct 2024.
    # The route name is kept for gateway/back-compat; the computation is SHIF.
    result = _run("shif_deduction", _payload(req))
    result["note"] = "NHIF was replaced by SHIF (2.75% of gross) effective Oct 2024; this is the SHIF deduction."
    return result


@app.post("/api/v2/fee/emi")
async def emi(req: FeeRequest):
    return _run("loan_emi", _payload(req))


@app.post("/api/v2/fee/par")
async def par(req: FeeRequest):
    return _run("portfolio_at_risk", _payload(req))


@app.post("/api/v2/fee/payroll")
async def payroll(req: FeeRequest):
    """Full monthly payslip — the net-pay orchestrator that Part J flagged as
    missing. Chains the individual (correct) statutory calculators in the
    Kenyan order: NSSF, SHIF and the Housing Levy are allowable deductions,
    and PAYE is computed on taxable pay (gross minus those allowable
    deductions), then personal relief is applied inside paye().
    """
    payload = _payload(req)
    gross = payload.get("monthly_salary") or payload.get("gross")
    if gross is None:
        raise HTTPException(status_code=422, detail="payroll requires 'monthly_salary'")
    gross = float(gross)

    nssf_r = calculator.run("nssf", monthly_salary=gross)
    shif_r = calculator.run("shif_deduction", monthly_salary=gross)
    housing_r = calculator.run("housing_levy", monthly_salary=gross)

    nssf_emp = float(nssf_r.get("total_employee_deduction", 0.0))
    shif_ded = float(shif_r.get("shif_deduction", 0.0))
    housing_emp = float(housing_r.get("employee_deduction", 0.0))

    # Allowable deductions before PAYE (KRA rules, post-2024).
    taxable_pay = max(0.0, gross - nssf_emp - shif_ded - housing_emp)
    paye_r = calculator.run("paye", monthly_salary=taxable_pay)
    paye_net = float(paye_r.get("net_tax", 0.0))

    total_deductions = paye_net + nssf_emp + shif_ded + housing_emp
    net_pay = round(gross - total_deductions, 2)

    return {
        "gross_salary": gross,
        "taxable_pay": round(taxable_pay, 2),
        "paye": paye_net,
        "nssf_employee": round(nssf_emp, 2),
        "shif": round(shif_ded, 2),
        "housing_levy_employee": round(housing_emp, 2),
        "total_deductions": round(total_deductions, 2),
        "net_pay": net_pay,
        "method": "PAYE computed on taxable pay = gross - NSSF - SHIF - Housing Levy (KRA allowable deductions)",
        "components": {"paye": paye_r, "nssf": nssf_r, "shif": shif_r, "housing_levy": housing_r},
    }


if __name__ == "__main__":
    import os
    import uvicorn
    uvicorn.run("senti_ml.fee_engine.main:app", host="0.0.0.0", port=int(os.getenv("PORT", "8300")))
