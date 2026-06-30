const SENTI_BASE_URL = "https://api.senti.ai/v2";
const API_KEY_PROP   = "SENTI_API_KEY";

// ── MENU ──────────────────────────────────────────────────────

function onOpen() {
  SpreadsheetApp.getUi()
    .createAddonMenu()
    .addItem("Open Senti AI", "showSidebar")
    .addItem("Settings", "showSettings")
    .addSeparator()
    .addItem("Calculate PAYE for selection", "calcPayeSelection")
    .addItem("Calculate VAT for selection",  "calcVatSelection")
    .addItem("Convert currency for selection","convertCurrencySelection")
    .addToUi();
}

// ── SIDEBAR ───────────────────────────────────────────────────

function showSidebar() {
  const html = HtmlService.createHtmlOutputFromFile("Sidebar")
    .setTitle("Senti AI")
    .setWidth(300);
  SpreadsheetApp.getUi().showSidebar(html);
}

function showSettings() {
  const html = HtmlService.createHtmlOutputFromFile("Settings")
    .setWidth(400).setHeight(220);
  SpreadsheetApp.getUi().showModalDialog(html, "Senti AI Settings");
}

// ── API HELPERS ───────────────────────────────────────────────

function getApiKey() {
  return PropertiesService.getUserProperties().getProperty(API_KEY_PROP) || "";
}

function saveApiKey(key) {
  PropertiesService.getUserProperties().setProperty(API_KEY_PROP, key);
  return true;
}

function apiPost(endpoint, body) {
  const apiKey = getApiKey();
  if (!apiKey) throw new Error("No API key configured. Open Settings first.");

  const resp = UrlFetchApp.fetch(SENTI_BASE_URL + endpoint, {
    method:      "post",
    contentType: "application/json",
    headers:     { "Authorization": `Bearer ${apiKey}` },
    payload:     JSON.stringify(body),
    muteHttpExceptions: true,
  });

  const data = JSON.parse(resp.getContentText());
  if (resp.getResponseCode() >= 400) {
    throw new Error(data.message || "API error");
  }
  return data.data || data;
}

// ── CUSTOM FUNCTIONS (callable from cells as formulas) ────────

/**
 * Calculate PAYE for a given gross salary.
 * Usage: =SENTI_PAYE(B2)
 * @param {number} grossSalary Gross monthly salary in KES
 * @return {number} Net salary after all deductions
 * @customfunction
 */
function SENTI_PAYE(grossSalary) {
  try {
    const result = apiPost("/financial/paye", { gross_salary: parseFloat(grossSalary) });
    return result.net_salary;
  } catch (e) {
    return "ERROR: " + e.message;
  }
}

/**
 * Calculate PAYE tax amount only.
 * Usage: =SENTI_PAYE_TAX(B2)
 * @param {number} grossSalary Gross monthly salary in KES
 * @return {number} PAYE tax amount
 * @customfunction
 */
function SENTI_PAYE_TAX(grossSalary) {
  try {
    const result = apiPost("/financial/paye", { gross_salary: parseFloat(grossSalary) });
    return result.paye_tax;
  } catch (e) {
    return "ERROR: " + e.message;
  }
}

/**
 * Calculate loan EMI.
 * Usage: =SENTI_EMI(500000, 14, 36)
 * @param {number} principal Loan amount
 * @param {number} annualRate Annual interest rate (e.g. 14 for 14%)
 * @param {number} months Loan tenure in months
 * @return {number} Monthly EMI amount
 * @customfunction
 */
function SENTI_EMI(principal, annualRate, months) {
  try {
    const result = apiPost("/financial/emi", {
      principal:   parseFloat(principal),
      annual_rate: parseFloat(annualRate),
      months:      parseInt(months),
    });
    return result.emi;
  } catch (e) {
    return "ERROR: " + e.message;
  }
}

/**
 * Calculate VAT.
 * Usage: =SENTI_VAT(10000)
 * @param {number} amount Amount before VAT
 * @return {number} VAT amount (16%)
 * @customfunction
 */
function SENTI_VAT(amount) {
  try {
    const result = apiPost("/financial/vat", { amount: parseFloat(amount), inclusive: false });
    return result.vat;
  } catch (e) {
    return "ERROR: " + e.message;
  }
}

/**
 * Convert currency.
 * Usage: =SENTI_CONVERT(1000, "USD", "KES")
 * @param {number} amount Amount to convert
 * @param {string} fromCcy Source currency code
 * @param {string} toCcy Target currency code
 * @return {number} Converted amount
 * @customfunction
 */
function SENTI_CONVERT(amount, fromCcy, toCcy) {
  try {
    const result = apiPost("/currency/convert", {
      amount:   parseFloat(amount),
      from_ccy: String(fromCcy).toUpperCase(),
      to_ccy:   String(toCcy).toUpperCase(),
    });
    return result.converted;
  } catch (e) {
    return "ERROR: " + e.message;
  }
}

/**
 * Get PAR ratio for a SACCO portfolio.
 * Usage: =SENTI_PAR(850000, 10000000)
 * @param {number} overdueAmount Total overdue loans
 * @param {number} totalPortfolio Total loan portfolio
 * @return {number} PAR 30 ratio as percentage
 * @customfunction
 */
function SENTI_PAR(overdueAmount, totalPortfolio) {
  try {
    const result = apiPost("/financial/par", {
      overdue_amount:  parseFloat(overdueAmount),
      total_portfolio: parseFloat(totalPortfolio),
    });
    return result.par_30;
  } catch (e) {
    return "ERROR: " + e.message;
  }
}

// ── MENU ACTIONS (operate on selected cells) ──────────────────

function calcPayeSelection() {
  const sheet = SpreadsheetApp.getActiveSheet();
  const range = sheet.getActiveRange();
  const vals  = range.getValues();

  const results = vals.map(row => row.map(val => {
    if (typeof val !== "number" || val <= 0) return "";
    try {
      const result = apiPost("/financial/paye", { gross_salary: val });
      return result.net_salary;
    } catch (e) { return "ERROR"; }
  }));

  // Write results one column to the right
  const outputRange = sheet.getRange(
    range.getRow(),
    range.getColumn() + range.getNumColumns(),
    range.getNumRows(),
    range.getNumColumns()
  );
  outputRange.setValues(results);
  SpreadsheetApp.getUi().alert("PAYE calculated. Net salaries written to the adjacent column.");
}

function calcVatSelection() {
  const sheet = SpreadsheetApp.getActiveSheet();
  const range = sheet.getActiveRange();
  const vals  = range.getValues();

  const results = vals.map(row => row.map(val => {
    if (typeof val !== "number" || val <= 0) return "";
    try {
      const result = apiPost("/financial/vat", { amount: val, inclusive: false });
      return result.vat;
    } catch (e) { return "ERROR"; }
  }));

  const outputRange = sheet.getRange(
    range.getRow(),
    range.getColumn() + range.getNumColumns(),
    range.getNumRows(),
    range.getNumColumns()
  );
  outputRange.setValues(results);
  SpreadsheetApp.getUi().alert("VAT calculated and written to the adjacent column.");
}

function convertCurrencySelection() {
  const ui = SpreadsheetApp.getUi();
  const from = ui.prompt("From currency (e.g. USD):").getResponseText().toUpperCase();
  const to   = ui.prompt("To currency (e.g. KES):").getResponseText().toUpperCase();
  if (!from || !to) return;

  const sheet = SpreadsheetApp.getActiveSheet();
  const range = sheet.getActiveRange();
  const vals  = range.getValues();

  const results = vals.map(row => row.map(val => {
    if (typeof val !== "number" || val <= 0) return "";
    try {
      const result = apiPost("/currency/convert", { amount: val, from_ccy: from, to_ccy: to });
      return result.converted;
    } catch (e) { return "ERROR"; }
  }));

  const outputRange = sheet.getRange(
    range.getRow(),
    range.getColumn() + range.getNumColumns(),
    range.getNumRows(),
    range.getNumColumns()
  );
  outputRange.setValues(results);
  ui.alert(`Converted ${from} to ${to}. Results written to adjacent column.`);
}

// ── SIDEBAR FUNCTIONS (called from Sidebar.html) ──────────────

function askSentiFromSidebar(query) {
  try {
    const result = apiPost("/personal/process", { query });
    return { success: true, response: result.response, fee_used: result.fee_used };
  } catch (e) {
    return { success: false, error: e.message };
  }
}

function getSelectionContext() {
  const sheet = SpreadsheetApp.getActiveSheet();
  const range = sheet.getActiveRange();
  const vals  = range.getValues();
  return {
    values:   vals,
    notation: range.getA1Notation(),
    rows:     range.getNumRows(),
    cols:     range.getNumColumns(),
  };
}
