#!/usr/bin/env python3
"""Lost-update proof for POS stock, pharmacy stock and SACCO loan balances (P0-8 / audit P0-C).

Drives the REAL engine code (models/senti_ml/business/pos/engine.py and pharmacy.py) against a real Postgres with N
simultaneous callers, and runs the OLD read-then-write pattern against the same kind of row for contrast.

  POS stock      : start 100, N sales of 1     -> must end at 100 - N
  pharmacy stock : start 100, N dispenses of 1 -> must end at 100 - N
  loan balance   : start 10,000, N repayments of 100 -> must end at 10,000 - 100 N, and settle at 0, never below
  tenant scope   : the same product id under another tenant is never touched

Usage:
  DATABASE_URL=postgres://postgres:test@localhost:5544/senti python tests/concurrency/pos_stock_loan_race.py
Exit 1 if the new code loses any update or touches another tenant's row.
"""
import asyncio
import os
import sys
import uuid
from decimal import Decimal
from pathlib import Path

import asyncpg

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from models.senti_ml.business.pos.engine import POSEngine  # noqa: E402
from models.senti_ml.business.pos.pharmacy import PharmacyEngine  # noqa: E402

DSN = os.environ.get("DATABASE_URL", "postgres://postgres:test@localhost:5544/senti")
N = 40


async def make_product(pool, tenant: str, qty: int) -> uuid.UUID:
    pid = uuid.uuid4()
    await pool.execute("INSERT INTO inventory_products (product_id, tenant_id, sku, name) VALUES ($1, $2, $3, 'race')",
                       pid, tenant, f"SKU-{pid.hex[:8]}")
    await pool.execute("INSERT INTO inventory_stock (tenant_id, product_id, location, quantity) VALUES ($1, $2, 'main', $3)",
                       tenant, pid, qty)
    return pid


async def stock_of(pool, pid) -> Decimal:
    return await pool.fetchval("SELECT quantity FROM inventory_stock WHERE product_id = $1", pid)


async def old_pattern_deduct(pool, pid):
    async with pool.acquire() as conn:
        q = await conn.fetchval("SELECT quantity FROM inventory_stock WHERE product_id = $1", pid)
        await asyncio.sleep(0)   # the gap between read and write that concurrent requests fall into
        await conn.execute("UPDATE inventory_stock SET quantity = $1 WHERE product_id = $2", q - 1, pid)


async def main() -> int:
    pool = await asyncpg.create_pool(DSN, min_size=N, max_size=N)
    pos = POSEngine(pool, gl=None)
    pharm = PharmacyEngine(pool, gl=None)
    tenant, other = f"race-{uuid.uuid4().hex[:8]}", f"race-{uuid.uuid4().hex[:8]}"
    problems = []

    # -- POS stock: old pattern (shows the bug) and the real engine (must be exact)
    old_pid = await make_product(pool, tenant, 100)
    await asyncio.gather(*(old_pattern_deduct(pool, old_pid) for _ in range(N)))
    old_final = await stock_of(pool, old_pid)

    pid = await make_product(pool, tenant, 100)

    async def sell():
        async with pool.acquire() as conn:
            await pos._deduct_inventory(conn, tenant, str(pid), Decimal("1"), Decimal("10"), str(uuid.uuid4()))

    await asyncio.gather(*(sell() for _ in range(N)))
    new_final = await stock_of(pool, pid)
    if new_final != 100 - N:
        problems.append(f"POS stock: expected {100 - N}, got {new_final}")

    # tenant scope: a deduction under another tenant must not touch this tenant's stock
    async with pool.acquire() as conn:
        await pos._deduct_inventory(conn, other, str(pid), Decimal("5"), Decimal("10"), str(uuid.uuid4()))
    if await stock_of(pool, pid) != 100 - N:
        problems.append("POS stock: a deduction under another tenant changed this tenant's stock")

    # -- pharmacy stock
    drug = uuid.uuid4()
    await pool.execute("INSERT INTO pharmacy_drugs (drug_id, tenant_id, generic_name, dosage_form, strength) "
                       "VALUES ($1, $2, 'paracetamol', 'tablet', '500mg')", drug, tenant)
    await pool.execute("INSERT INTO pharmacy_inventory (tenant_id, drug_id, batch_number, expiry_date, location, quantity) "
                       "VALUES ($1, $2, 'B1', CURRENT_DATE + 365, 'main', 100)", tenant, drug)
    await asyncio.gather(*(pharm._deduct_pharmacy_stock(tenant, str(drug), "B1", Decimal("1"), "x") for _ in range(N)))
    ph_final = await pool.fetchval("SELECT quantity FROM pharmacy_inventory WHERE drug_id = $1", drug)
    if ph_final != 100 - N:
        problems.append(f"pharmacy stock: expected {100 - N}, got {ph_final}")

    # -- SACCO loan balance
    member = uuid.uuid4()
    await pool.execute("INSERT INTO sacco_members (member_id, tenant_id, member_number) VALUES ($1, $2, $3)",
                       member, tenant, f"M-{member.hex[:8]}")
    loan = uuid.uuid4()
    await pool.execute("INSERT INTO sacco_loans (loan_id, tenant_id, member_id, loan_number, principal, interest_rate, "
                       "term_months, balance, status) VALUES ($1, $2, $3, $4, 10000, 0.12, 12, 10000, 'active')",
                       loan, tenant, member, f"L-{loan.hex[:8]}")
    await asyncio.gather(*(pos._apply_loan_repayment(tenant, str(loan), Decimal("100")) for _ in range(N)))
    bal = await pool.fetchval("SELECT balance FROM sacco_loans WHERE loan_id = $1", loan)
    if bal != 10000 - 100 * N:
        problems.append(f"loan balance: expected {10000 - 100 * N}, got {bal}")
    # overpaying settles at 0 and never goes negative
    await asyncio.gather(*(pos._apply_loan_repayment(tenant, str(loan), Decimal("1000")) for _ in range(N)))
    row = await pool.fetchrow("SELECT balance, status FROM sacco_loans WHERE loan_id = $1", loan)
    if row["balance"] != 0 or row["status"] != "settled":
        problems.append(f"loan settle: expected 0/settled, got {row['balance']}/{row['status']}")

    await pool.close()
    print(f"old read-then-write pattern: stock 100 - {N} sales ended at {old_final} (lost {old_final - (100 - N)} updates)")
    print(f"new atomic code: POS stock {new_final}, pharmacy {ph_final}, loan balance {bal} -> settled {row['status']}")
    if problems:
        print("FAIL:\n  " + "\n  ".join(problems))
        return 1
    print(f"OK: no lost updates across {N} concurrent callers on each path; other tenant untouched.")
    return 0


if __name__ == "__main__":
    raise SystemExit(asyncio.run(main()))
