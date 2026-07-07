# Chronos Subsystem Integrations Status

This document tracks the integration of the centralized time intelligence engine (`senti-chronos`) across all subsystems.

## 1. Core Rust Subsystems (100% Wired)
- **FEE (Accrued Interest / DayCount)**: Wired and verified.
- **FEE (Loan Engine / BusinessDayConvention)**: Wired and verified.
- **Audit Logging (audit_chain.rs)**: Wired to use `Chronos.utc_now()`.
- **Session Authentication (jwt.rs / extractor.rs / session_auth.rs)**: Wired to use mockable clock.
- **Security Step-Up (step_up.rs)**: Wired to use mockable clock.
- **Administrative Scheduler (admin.rs / Recurrence)**: Wired and verified.

## 2. Secondary Subsystems (100% Wired)
The following secondary subsystems have been refactored to utilize the mockable clock model using python-chronos wrappers:
- **Markets & Trading**: Wired in `global_data_worker.py` and `markets_main.py`.
- **Data Lineage**: Wired in `data_lineage.py`.
- **Platform Sandbox**: Wired in `sandbox.py`.
- **Webhook Simulator**: Wired in `webhook_simulator.py`.
- **Subscriptions & Billing**: Wired in `detector.py`.

