# FEE Restructure Inventory

This document maps all original formulas from `fee/src/` to their new category locations under `fee/formulas/`, wrapping each in the structured `Formula` trait and documentation template.

| Original File | Formula Name / Description | Target New Path | Category |
|---|---|---|---|
| `paye.rs` | Progressive Pay As You Earn Tax (Kenya) | `fee/formulas/taxation/paye.rs` | `taxation` |
| `tot.rs` | Turnover Tax (Kenya) | `fee/formulas/taxation/tot.rs` | `taxation` |
| `vat.rs` | Value Added Tax (Kenya) | `fee/formulas/taxation/vat.rs` | `taxation` |
| `nssf.rs` | National Social Security Fund (Kenya) | `fee/formulas/payroll/nssf.rs` | `payroll` |
| `sha.rs` | Social Health Authority Deductions (Kenya) | `fee/formulas/payroll/sha.rs` | `payroll` |
| `emi.rs` | Reducing-Balance Loan Equated Monthly Installment | `fee/formulas/lending/emi.rs` | `lending` |
| `par.rs` | Portfolio at Risk (PAR) 30/90 | `fee/formulas/banking/par.rs` | `banking` |
| `budget.rs` | Corporate Budgeting & Burn Rate calculations | `fee/formulas/accounting/budget.rs` | `accounting` |
| `forex.rs` | Foreign Exchange (FX) conversion / rates | `fee/formulas/markets/forex.rs` | `markets` |
| `monte_carlo.rs` | Monte Carlo cash runaway and runway projection | `fee/formulas/quantitative_finance/monte_carlo.rs` | `quantitative_finance` |
| `graph_flow.rs` | Cash flow net present value (NPV) graphs | `fee/formulas/quantitative_finance/graph_flow.rs` | `quantitative_finance` |
