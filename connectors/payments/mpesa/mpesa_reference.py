# connectors/payments/mpesa/mpesa_reference.py
#
# Layer 19, Part 3: was an empty pre-scaffolded folder. Real backend
# lives elsewhere, not duplicated here - core/api/src/api/handlers/
# momo.rs is the real, hardened (Track 1 #41) M-Pesa integration:
# STK push initiation, callback verification, transaction status
# polling, all registered under core/api's real route table. This is a
# thin pointer, same convention as Layer 12/13's root-level reference
# files.

REAL_BACKEND = "core/api/src/api/handlers/momo.rs"
REAL_ENTRY_POINTS = [
    "STK push initiation (M-Pesa Daraja API)",
    "Callback verification (signature-checked, Track 1 hardened)",
    "Transaction status polling",
]

if __name__ == "__main__":
    print(f"[connectors/payments/mpesa] real backend: {REAL_BACKEND}")
    for e in REAL_ENTRY_POINTS:
        print(f"[connectors/payments/mpesa]  - {e}")
