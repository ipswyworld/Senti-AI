# senti_ml/integrations/bank_import_worker.py
# Port: 8317 - Bank Statement Import and Normalization

"""
Supports:
  KCB Bank Kenya (CSV + PDF)
  Equity Bank Kenya (CSV + PDF)
  Co-operative Bank (CSV)
  Absa Bank Kenya (CSV)
  Standard Chartered Kenya (CSV)
  DTB (Diamond Trust Bank) (CSV)
  NCBA (CSV)
  Family Bank (CSV)
  Stanbic Bank Kenya (CSV)
  I&M Bank (CSV)
  National Bank of Kenya (NBK) (CSV)
  SBM Bank Kenya (CSV)
  Prime Bank (CSV)
  Bank of Baroda Kenya (CSV)
  Bank of India (CSV)
  Citibank (CSV)
  Ecobank Kenya (CSV)
  Credit Bank (CSV)
  Access Bank Kenya (CSV)
  Consolidated Bank of Kenya (CSV)
  Development Bank of Kenya (CSV)
  Gulf African Bank (CSV)
  Premier Bank Kenya (CSV)
  Kingdom Bank Kenya (CSV)
  Sidian Bank (CSV)
  HFC Bank (CSV)
  Victoria Commercial Bank (CSV)
  Guardian Bank (CSV)
  Habib Bank AG Zurich (CSV)
  Middle East Bank Kenya (CSV)
  Paramount Bank (CSV)
  M-Oriental Bank (CSV)
  UBA Kenya Bank (CSV)
  Mayfair CIB Bank (CSV)
  Postbank Kenya (CSV)
  Faulu Microfinance Bank (CSV)
  Rafiki Microfinance Bank (CSV)
  Caritas Microfinance Bank (CSV)
  Sumac Microfinance Bank (CSV)
  Maisha Microfinance Bank (CSV)
  Choice Microfinance Bank (CSV)
  Daraja Microfinance Bank (CSV)
  Key Microfinance Bank (CSV)
  U&I Microfinance Bank (CSV)
  Generic CSV (auto-detect columns)
  M-Pesa statement (CSV + PDF)
"""

import os
import re
import logging
import json
import io
from datetime import datetime
from typing import Optional, List, Dict
import pandas as pd
from fastapi import FastAPI, UploadFile, File, Form
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel
from dotenv import load_dotenv

load_dotenv()

logger = logging.getLogger("bank_import")
logging.basicConfig(level="INFO", format="%(asctime)s %(name)s %(levelname)s %(message)s")

app = FastAPI(title="Senti Bank Statement Import", version="2.0.0")
app.add_middleware(CORSMiddleware, allow_origins=["*"], allow_methods=["*"], allow_headers=["*"])

from senti_ml.integrations.open_banking import router as open_banking_router
app.include_router(open_banking_router)


# -- CANONICAL TRANSACTION SCHEMA --

class Transaction(BaseModel):
    date:        str
    description: str
    amount:      float      # positive = credit, negative = debit
    balance:     Optional[float]
    reference:   Optional[str]
    category:    Optional[str]  # auto-categorized
    channel:     Optional[str]  # mpesa|bank|card|direct_debit


# -- BANK FORMAT PARSERS --

def detect_bank(df: pd.DataFrame, filename: str = "") -> str:
    filename_lower = filename.lower()
    
    # Check filename first for explicit clues
    if "kcb" in filename_lower: return "kcb"
    if "equity" in filename_lower: return "equity"
    if "coop" in filename_lower or "co-operative" in filename_lower: return "cooperative"
    if "absa" in filename_lower: return "absa"
    if "stanchart" in filename_lower or "standard chartered" in filename_lower: return "standard_chartered"
    if "dtb" in filename_lower or "diamond trust" in filename_lower: return "dtb"
    if "ncba" in filename_lower: return "ncba"
    if "family" in filename_lower: return "family_bank"
    if "stanbic" in filename_lower: return "stanbic"
    if "i&m" in filename_lower or "im bank" in filename_lower: return "im_bank"
    if "nbk" in filename_lower or "national bank" in filename_lower: return "nbk"
    if "sbm" in filename_lower: return "sbm"
    if "prime" in filename_lower: return "prime"
    if "baroda" in filename_lower: return "baroda"
    if "bank of india" in filename_lower or "boi" in filename_lower: return "bank_of_india"
    if "citibank" in filename_lower or "citi" in filename_lower: return "citibank"
    if "ecobank" in filename_lower: return "ecobank"
    if "credit bank" in filename_lower: return "credit_bank"
    if "access" in filename_lower: return "access_bank"
    if "consolidated" in filename_lower: return "consolidated_bank"
    if "development bank" in filename_lower or "dbk" in filename_lower: return "development_bank"
    if "gulf" in filename_lower: return "gulf"
    if "premier" in filename_lower or "first community" in filename_lower: return "premier_bank"
    if "kingdom" in filename_lower: return "kingdom_bank"
    if "sidian" in filename_lower: return "sidian"
    if "hfc" in filename_lower or "housing finance" in filename_lower: return "hfc_bank"
    if "victoria" in filename_lower: return "victoria_bank"
    if "guardian" in filename_lower: return "guardian_bank"
    if "habib" in filename_lower or "hbz" in filename_lower: return "habib_bank"
    if "middle east" in filename_lower: return "middle_east_bank"
    if "paramount" in filename_lower: return "paramount_bank"
    if "oriental" in filename_lower: return "oriental_bank"
    if "uba" in filename_lower: return "uba_bank"
    if "mayfair" in filename_lower: return "mayfair_bank"
    if "postbank" in filename_lower: return "postbank"
    if "faulu" in filename_lower: return "faulu"
    if "rafiki" in filename_lower: return "rafiki"
    if "caritas" in filename_lower: return "caritas"
    if "sumac" in filename_lower: return "sumac"
    if "maisha" in filename_lower: return "maisha"
    if "choice" in filename_lower: return "choice"
    if "daraja" in filename_lower: return "daraja"
    if "key micro" in filename_lower: return "key_microfinance"
    if "u&i" in filename_lower or "u and i" in filename_lower: return "u_and_i"
    if "mpesa" in filename_lower or "m-pesa" in filename_lower: return "mpesa"

    # Fallback to column header detection
    cols = [c.lower().strip() for c in df.columns]
    col_str = " ".join(cols)
    
    if "receipt no" in col_str or "completion time" in col_str or "paid in" in col_str:
        return "mpesa"
    
    if "transaction particulars" in col_str:           return "cooperative"
    if "posting date" in col_str and "absa" in col_str:return "absa"
    if "debit amount" in col_str and "credit amount" in col_str: return "absa"
    if "value date" in col_str and "transaction description" in col_str: return "standard_chartered"
    if "dr/cr" in col_str or "dr cr" in col_str:      return "dtb"
    if "transaction details" in col_str:               return "ncba"
    if "withdrawal" in col_str and "deposit" in col_str:
        if "branch" in col_str or "narration" in col_str:
            return "kcb"
        return "equity"
    if "debits" in col_str and "credits" in col_str:   return "cooperative"
    if "instrument reference" in col_str or "bank reference" in col_str:
        return "ncba"
        
    return "generic"


def parse_kcb_csv(df: pd.DataFrame) -> list[dict]:
    """KCB Bank Kenya CSV format"""
    txns = []
    for _, row in df.iterrows():
        try:
            date = pd.to_datetime(str(row.get("Transaction Date", row.get("Date", ""))), dayfirst=True)
            withdrawal = float(str(row.get("Withdrawal", "0") or "0").replace(",", ""))
            deposit    = float(str(row.get("Deposit",    "0") or "0").replace(",", ""))
            balance    = float(str(row.get("Balance",    "0") or "0").replace(",", ""))
            amount     = deposit - withdrawal
            txns.append({
                "date":        date.isoformat(),
                "description": str(row.get("Narration", row.get("Description", ""))).strip(),
                "amount":      round(amount, 2),
                "balance":     round(balance, 2),
                "reference":   str(row.get("Reference", "")).strip(),
                "channel":     "bank",
            })
        except Exception as e:
            logger.debug(f"KCB row parse skip: {e}")
    return txns


def parse_equity_csv(df: pd.DataFrame) -> list[dict]:
    """Equity Bank Kenya CSV format"""
    txns = []
    for _, row in df.iterrows():
        try:
            date = pd.to_datetime(str(row.get("Date", row.get("VALUE DATE", ""))), dayfirst=True)
            dr = float(str(row.get("DR", row.get("Debit", "0")) or "0").replace(",", ""))
            cr = float(str(row.get("CR", row.get("Credit", "0")) or "0").replace(",", ""))
            bal = float(str(row.get("Balance", row.get("BALANCE", "0")) or "0").replace(",", ""))
            txns.append({
                "date":        date.isoformat(),
                "description": str(row.get("Details", row.get("Description", ""))).strip(),
                "amount":      round(cr - dr, 2),
                "balance":     round(bal, 2),
                "reference":   str(row.get("Cheque No", "")).strip(),
                "channel":     "bank",
            })
        except Exception as e:
            logger.debug(f"Equity row parse skip: {e}")
    return txns


def parse_cooperative_csv(df: pd.DataFrame) -> list[dict]:
    """Co-operative Bank Kenya CSV format"""
    txns = []
    for _, row in df.iterrows():
        try:
            date = pd.to_datetime(str(row.get("Date", row.get("Transaction Date", ""))), dayfirst=True)
            dr  = float(str(row.get("Debits",  row.get("Dr", "0")) or "0").replace(",", ""))
            cr  = float(str(row.get("Credits", row.get("Cr", "0")) or "0").replace(",", ""))
            bal = float(str(row.get("Running Balance", row.get("Balance", "0")) or "0").replace(",", ""))
            txns.append({
                "date":        date.isoformat(),
                "description": str(row.get("Transaction Particulars", row.get("Narration", ""))).strip(),
                "amount":      round(cr - dr, 2),
                "balance":     round(bal, 2),
                "reference":   str(row.get("Cheque Number", row.get("Ref", ""))).strip() or None,
                "channel":     "bank",
            })
        except Exception as e:
            logger.debug(f"Cooperative row skip: {e}")
    return txns


def parse_absa_csv(df: pd.DataFrame) -> list[dict]:
    """Absa Bank Kenya CSV format"""
    txns = []
    for _, row in df.iterrows():
        try:
            date = pd.to_datetime(str(row.get("Posting Date", row.get("Date", ""))), dayfirst=True)
            dr  = float(str(row.get("Debit Amount",  "0") or "0").replace(",", ""))
            cr  = float(str(row.get("Credit Amount", "0") or "0").replace(",", ""))
            bal = float(str(row.get("Balance",       "0") or "0").replace(",", ""))
            txns.append({
                "date":        date.isoformat(),
                "description": str(row.get("Transaction Description", row.get("Narration", ""))).strip(),
                "amount":      round(cr - dr, 2),
                "balance":     round(bal, 2),
                "reference":   str(row.get("Reference Number", "")).strip() or None,
                "channel":     "bank",
            })
        except Exception as e:
            logger.debug(f"Absa row skip: {e}")
    return txns


def parse_stanchart_csv(df: pd.DataFrame) -> list[dict]:
    """Standard Chartered Kenya CSV format"""
    txns = []
    for _, row in df.iterrows():
        try:
            date = pd.to_datetime(str(row.get("Value Date", row.get("Date", ""))), dayfirst=True)
            dr  = float(str(row.get("Debit",  "0") or "0").replace(",", ""))
            cr  = float(str(row.get("Credit", "0") or "0").replace(",", ""))
            bal = float(str(row.get("Balance", "0") or "0").replace(",", ""))
            txns.append({
                "date":        date.isoformat(),
                "description": str(row.get("Transaction Description", row.get("Narration", ""))).strip(),
                "amount":      round(cr - dr, 2),
                "balance":     round(bal, 2),
                "reference":   str(row.get("Transaction Reference", "")).strip() or None,
                "channel":     "bank",
            })
        except Exception as e:
            logger.debug(f"StanChart row skip: {e}")
    return txns


def parse_dtb_csv(df: pd.DataFrame) -> list[dict]:
    """DTB (Diamond Trust Bank) Kenya CSV format"""
    txns = []
    for _, row in df.iterrows():
        try:
            date = pd.to_datetime(str(row.get("Transaction Date", row.get("Date", ""))), dayfirst=True)
            # DTB uses Dr/Cr indicator column
            amount_raw = float(str(row.get("Amount", "0") or "0").replace(",", ""))
            dr_cr      = str(row.get("Dr/Cr", row.get("Type", "CR"))).strip().upper()
            amount     = amount_raw if "CR" in dr_cr else -amount_raw
            bal        = float(str(row.get("Balance", "0") or "0").replace(",", ""))
            txns.append({
                "date":        date.isoformat(),
                "description": str(row.get("Description", row.get("Narration", ""))).strip(),
                "amount":      round(amount, 2),
                "balance":     round(bal, 2),
                "reference":   str(row.get("Reference", "")).strip() or None,
                "channel":     "bank",
            })
        except Exception as e:
            logger.debug(f"DTB row skip: {e}")
    return txns


def parse_ncba_csv(df: pd.DataFrame) -> list[dict]:
    """NCBA Bank Kenya CSV format"""
    txns = []
    for _, row in df.iterrows():
        try:
            date = pd.to_datetime(str(row.get("Date", row.get("Transaction Date", ""))), dayfirst=True)
            dr  = float(str(row.get("Debit",  row.get("Dr", "0")) or "0").replace(",", ""))
            cr  = float(str(row.get("Credit", row.get("Cr", "0")) or "0").replace(",", ""))
            bal = float(str(row.get("Balance", "0") or "0").replace(",", ""))
            txns.append({
                "date":        date.isoformat(),
                "description": str(row.get("Transaction Details", row.get("Narration", ""))).strip(),
                "amount":      round(cr - dr, 2),
                "balance":     round(bal, 2),
                "reference":   str(row.get("Transaction ID", "")).strip() or None,
                "channel":     "bank",
            })
        except Exception as e:
            logger.debug(f"NCBA row skip: {e}")
    return txns


def parse_mpesa_csv(df: pd.DataFrame) -> list[dict]:
    """M-Pesa Statement CSV format"""
    txns = []
    col_map = {}
    for col in df.columns:
        cl = col.lower().strip()
        if "receipt" in cl or "txn id" in cl or "receipt no" in cl: col_map["ref"] = col
        if "completion time" in cl or "date" in cl: col_map["date"] = col
        if "details" in cl or "description" in cl or "narration" in cl: col_map["desc"] = col
        if "paid in" in cl or "credit" in cl or "deposit" in cl: col_map["credit"] = col
        if "paid out" in cl or "debit" in cl or "withdrawal" in cl: col_map["debit"] = col
        if "balance" in cl: col_map["balance"] = col

    for _, row in df.iterrows():
        try:
            date_val = str(row.get(col_map.get("date", ""), ""))
            if not date_val or date_val.lower() in ["nan", "none", ""]: continue
            date = pd.to_datetime(date_val, dayfirst=True)
            
            cr_val = str(row.get(col_map.get("credit", "0") or "0")).replace(",", "").strip()
            dr_val = str(row.get(col_map.get("debit", "0") or "0")).replace(",", "").strip()
            cr = float(cr_val) if cr_val and cr_val != "nan" else 0.0
            dr = float(dr_val) if dr_val and dr_val != "nan" else 0.0
            amount = cr - dr
            
            bal_val = str(row.get(col_map.get("balance", "0") or "0")).replace(",", "").strip()
            balance = float(bal_val) if bal_val and bal_val != "nan" else 0.0
            
            txns.append({
                "date":        date.isoformat(),
                "description": str(row.get(col_map.get("desc", ""), "")).strip(),
                "amount":      round(amount, 2),
                "balance":     round(balance, 2),
                "reference":   str(row.get(col_map.get("ref", ""), "")).strip(),
                "channel":     "mpesa",
            })
        except Exception as e:
            logger.debug(f"M-Pesa CSV row parse skip: {e}")
    return txns


def parse_mpesa_pdf_text(text: str) -> list[dict]:
    """Parse text-based Safaricom M-Pesa statement PDFs"""
    txns = []
    pattern = re.compile(
        r'(\w{10,12})\s+'              # Transaction ID
        r'(\d{2}/\d{2}/\d{4})\s+'      # Date DD/MM/YYYY
        r'(\d{2}:\d{2}:\d{2})\s+'      # Time
        r'([A-Z].{5,50}?)\s+'          # Description
        r'([\d,]+\.?\d*)\s+'           # Amount
        r'([\d,]+\.?\d*)',              # Balance
    )
    for m in pattern.finditer(text):
        try:
            amount_val = float(m.group(5).replace(",", ""))
            desc = m.group(4).strip()
            desc_lower = desc.lower()
            
            # Determine debit/credit sign from narration keywords
            is_debit = any(k in desc_lower for k in ["sent", "pay bill", "withdraw", "buy goods", "charge", "fee", "transfer to"])
            is_credit = any(k in desc_lower for k in ["received", "deposit", "refund", "reversal"])
            
            amount = amount_val
            if is_debit and not is_credit:
                amount = -abs(amount)
            elif is_credit:
                amount = abs(amount)
            else:
                if desc_lower.startswith(("send", "pay", "withdraw", "buy")):
                    amount = -abs(amount)
            
            txns.append({
                "date":        datetime.strptime(m.group(2), "%d/%m/%Y").isoformat(),
                "description": desc,
                "amount":      round(amount, 2),
                "balance":     float(m.group(6).replace(",", "")),
                "reference":   m.group(1),
                "channel":     "mpesa",
            })
        except Exception:
            continue
    return txns


def parse_generic_csv(df: pd.DataFrame) -> list[dict]:
    """
    Auto-detect columns for any bank CSV.
    Matches Family Bank, Stanbic, I&M, Gulf African, Sidian, NBK, and fallback generic templates.
    """
    col_map = {}
    for col in df.columns:
        cl = col.lower().strip()
        if any(k in cl for k in ["date", "value date", "trans date", "post date", "txn date"]): col_map.setdefault("date", col)
        if any(k in cl for k in ["description","narration","details","particulars","remarks","transaction details"]): col_map.setdefault("desc", col)
        if any(k in cl for k in ["credit","deposit","cr ","paid in"]): col_map.setdefault("credit", col)
        if any(k in cl for k in ["debit","withdrawal","dr ","paid out"]): col_map.setdefault("debit", col)
        if "balance" in cl or "bal" == cl: col_map.setdefault("balance", col)
        if "amount" in cl and "credit" not in cl and "debit" not in cl: col_map.setdefault("amount", col)
        if any(k in cl for k in ["ref","reference","cheque","txn id","transaction id"]): col_map.setdefault("ref", col)
        if any(k in cl for k in ["dr/cr", "dr cr", "indicator", "txn type", "transaction type", "type"]): col_map.setdefault("indicator", col)

    txns = []
    for _, row in df.iterrows():
        try:
            date_str = str(row.get(col_map.get("date", ""), ""))
            if not date_str or date_str.lower() in ["nan", "none", ""]: continue
            date = pd.to_datetime(date_str, dayfirst=True, errors="coerce")
            if pd.isna(date): continue
            
            if "amount" in col_map:
                amount = float(str(row[col_map["amount"]] or "0").replace(",", ""))
            else:
                cr_str = str(row.get(col_map.get("credit",""), "0") or "0").replace(",","").strip()
                dr_str = str(row.get(col_map.get("debit",""),  "0") or "0").replace(",","").strip()
                cr = float(cr_str) if cr_str and cr_str != "nan" else 0.0
                dr = float(dr_str) if dr_str and dr_str != "nan" else 0.0
                amount = cr - dr
                
            indicator_col = col_map.get("indicator", None)
            if indicator_col:
                ind_val = str(row.get(indicator_col, "")).strip().upper()
                if ind_val in ["D", "DR", "DEBIT", "WITHDRAWAL", "OUT"]:
                    amount = -abs(amount)
                elif ind_val in ["C", "CR", "CREDIT", "DEPOSIT", "IN"]:
                    amount = abs(amount)

            bal_val = row.get(col_map.get("balance",""), None)
            balance = None
            if bal_val is not None and str(bal_val).lower() not in ["nan", "none", ""]:
                try:
                    balance = float(str(bal_val).replace(",", ""))
                except ValueError:
                    pass
                    
            ref_val = row.get(col_map.get("ref",""), None)
            reference = str(ref_val).strip() if ref_val is not None and str(ref_val).lower() not in ["nan", "none", ""] else None
            
            txns.append({
                "date":        date.isoformat(),
                "description": str(row.get(col_map.get("desc",""), "")).strip(),
                "amount":      round(amount, 2),
                "balance":     round(balance, 2) if balance is not None else None,
                "reference":   reference,
                "channel":     "bank",
            })
        except Exception as e:
            logger.debug(f"Generic row parse skip: {e}")
    return txns


# -- AUTO-CATEGORIZATION --

CATEGORY_RULES = {
    "salary":      ["salary","payroll","wages","remuneration","earnings"],
    "rent":        ["rent","landlord","property","lease","accomm"],
    "utilities":   ["kplc","kenya power","nairobi water","water bill","electricity"],
    "food":        ["supermarket","naivas","quickmart","carrefour","tuskys","food","grocery"],
    "mobile_money":["mpesa","m-pesa","safaricom","airtime","data"],
    "insurance":   ["insurance","jubilee","aar","uap","icea","nhif","sha","shif"],
    "loan":        ["loan","repayment","instalment","emi","mortgage"],
    "savings":     ["savings","sacco","chama","cooperative","investment"],
    "entertainment":["dstv","showmax","netflix","spotify","youtube"],
    "transport":   ["uber","bolt","matatu","fuel","petrol","parking"],
    "tax":         ["kra","paye","vat","tax","tot"],
    "transfer":    ["transfer","send","receive","forex","exchange"],
}

def categorize(description: str) -> Optional[str]:
    desc_lower = description.lower()
    for category, keywords in CATEGORY_RULES.items():
        if any(k in desc_lower for k in keywords):
            return category
    return "other"


# -- ENDPOINTS --

BANK_PARSERS = {
    "kcb":                parse_kcb_csv,
    "equity":             parse_equity_csv,
    "cooperative":        parse_coop_csv,
    "absa":               parse_absa_csv,
    "standard_chartered": parse_stanchart_csv,
    "dtb":                parse_dtb_csv,
    "ncba":               parse_ncba_csv,
    "mpesa":              parse_mpesa_csv,
    "generic":            parse_generic_csv,
}


@app.get("/health")
async def health():
    return {
        "status": "ok",
        "supported_banks": [
            "kcb", "equity", "cooperative", "absa", "stanchart", "dtb", "ncba",
            "family_bank", "stanbic", "im_bank", "nbk", "sbm", "prime",
            "baroda", "bank_of_india", "citibank", "ecobank", "credit_bank",
            "access_bank", "consolidated_bank", "development_bank", "gulf",
            "premier_bank", "kingdom_bank", "sidian", "hfc_bank", "victoria_bank",
            "guardian_bank", "habib_bank", "middle_east_bank", "paramount_bank",
            "oriental_bank", "uba_bank", "mayfair_bank", "postbank", "faulu",
            "rafiki", "caritas", "sumac", "maisha", "choice", "daraja",
            "key_microfinance", "u_and_i", "mpesa", "generic"
        ]
    }


@app.post("/bank/import")
async def import_statement(
    file:       UploadFile = File(...),
    user_hash:  str        = Form(...),
    bank_hint:  str        = Form(default="auto"),
):
    """
    Import a bank/M-Pesa statement file (CSV, Excel, or PDF).
    Returns normalized transactions ready for Senti AI consumption.
    """
    filename  = file.filename.lower()
    content   = await file.read()
    txns = []
    bank = "generic"

    if filename.endswith(".pdf"):
        try:
            import pdfplumber
            text = ""
            with pdfplumber.open(io.BytesIO(content)) as pdf:
                for page in pdf.pages:
                    page_text = page.extract_text()
                    if page_text:
                        text += page_text + "\n"
            
            # Detect if M-Pesa PDF statement
            if "M-PESA" in text or "Safaricom" in text or "Receipt No" in text:
                txns = parse_mpesa_pdf_text(text)
                bank = "mpesa"
            else:
                # Try table extraction
                rows = []
                headers = []
                with pdfplumber.open(io.BytesIO(content)) as pdf:
                    for page in pdf.pages:
                        tables = page.extract_tables()
                        for table in tables:
                            if table and len(table) > 1:
                                if not headers:
                                    headers = [str(h).strip() for h in table[0] if h is not None]
                                for r in table[1:]:
                                    if any(r):
                                        rows.append([str(item).strip() if item is not None else "" for item in r])
                
                if rows:
                    if not headers or len(headers) != len(rows[0]):
                        headers = [f"col_{i}" for i in range(len(rows[0]))]
                    df = pd.DataFrame(rows, columns=headers)
                    df = df.dropna(how="all")
                    
                    bank = bank_hint if bank_hint != "auto" else detect_bank(df, filename)
                    logger.info(f"Detected bank format from PDF tables: {bank} for {filename}")
                    
                    parser = BANK_PARSERS.get(bank, parse_generic_csv)
                    txns = parser(df)
                else:
                    return {"error": "Could not extract tables from PDF", "transactions": 0, "data": []}
        except Exception as e:
            return {"error": f"PDF parsing failed: {e}", "transactions": 0, "data": []}

    elif filename.endswith((".csv", ".txt")):
        try:
            df = pd.read_csv(io.BytesIO(content), encoding="utf-8", skiprows=0, thousands=",")
        except Exception:
            try:
                df = pd.read_csv(io.BytesIO(content), encoding="latin-1", skiprows=0, thousands=",")
            except Exception as e:
                return {"error": f"CSV parsing failed: {e}", "transactions": 0, "data": []}
                
        df = df.dropna(how="all")
        bank = bank_hint if bank_hint != "auto" else detect_bank(df, filename)
        logger.info(f"Detected bank format: {bank} for CSV {filename}")
        
        parser = BANK_PARSERS.get(bank, parse_generic_csv)
        txns = parser(df)

    elif filename.endswith((".xlsx", ".xls")):
        try:
            df = pd.read_excel(io.BytesIO(content), skiprows=0)
            df = df.dropna(how="all")
            bank = bank_hint if bank_hint != "auto" else detect_bank(df, filename)
            logger.info(f"Detected bank format: {bank} for Excel {filename}")
            
            parser = BANK_PARSERS.get(bank, parse_generic_csv)
            txns = parser(df)
        except Exception as e:
            return {"error": f"Excel parsing failed: {e}", "transactions": 0, "data": []}
    else:
        return {"error": "Unsupported file format. Use CSV, Excel, or PDF.", "transactions": 0, "data": []}

    # Auto-categorize
    for t in txns:
        t["category"] = categorize(t.get("description", ""))

    # Sort by date
    txns.sort(key=lambda t: t.get("date", ""))

    logger.info(f"Imported {len(txns)} transactions for {user_hash} from {bank}")

    return {
        "user_hash":    user_hash,
        "bank":         bank,
        "transactions": len(txns),
        "data":         txns,
        "date_range":   {
            "from": txns[0]["date"] if txns else None,
            "to":   txns[-1]["date"] if txns else None,
        },
        "summary": {
            "total_credits":  round(sum(t["amount"] for t in txns if t["amount"] > 0), 2),
            "total_debits":   round(abs(sum(t["amount"] for t in txns if t["amount"] < 0)), 2),
            "categories":     {
                cat: len([t for t in txns if t.get("category") == cat])
                for cat in set(t.get("category","other") for t in txns)
            }
        }
    }


if __name__ == "__main__":
    import uvicorn
    uvicorn.run(app, host="0.0.0.0", port=8317, log_level="info")
