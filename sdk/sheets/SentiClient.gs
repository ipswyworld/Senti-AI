/**
 * SentiClient.gs — Senti SDK for Google Sheets (Apps Script)
 *
 * Ports the surface of sdk/python/senti/__init__.py (SentiClient) to Apps
 * Script so the same Senti API can be called from a bound script or directly
 * from spreadsheet cells via the SENTI_* custom functions below.
 *
 * Endpoint paths and wire field names are copied verbatim from
 * sdk/python/senti/__init__.py — do not change them without updating both SDKs.
 *
 * Setup: see sdk/sheets/README.md. Store your API key in Script Properties
 * (File > Project properties > Script properties, key "SENTI_API_KEY") — do
 * NOT hardcode it in this file.
 */

var SENTI_BASE_URL = 'https://api.senti.ai/v2';

/**
 * SentiError — thrown on any non-2xx response, mirroring the Python
 * SentiError(status_code, code, message).
 */
function SentiError(statusCode, code, message) {
  this.name = 'SentiError';
  this.statusCode = statusCode;
  this.code = code;
  this.message = message;
}
SentiError.prototype = Object.create(Error.prototype);
SentiError.prototype.constructor = SentiError;

var SentiClient_ = (function () {

  function getApiKey_() {
    var key = PropertiesService.getScriptProperties().getProperty('SENTI_API_KEY');
    if (!key) {
      throw new Error(
        'Senti API key not set. Go to Project Settings > Script properties and ' +
        'add SENTI_API_KEY, or call SentiClient_.setApiKey_(key) at runtime.'
      );
    }
    return key;
  }

  function setApiKey_(key) {
    PropertiesService.getScriptProperties().setProperty('SENTI_API_KEY', key);
  }

  function getBaseUrl_() {
    var base = PropertiesService.getScriptProperties().getProperty('SENTI_BASE_URL');
    return base || SENTI_BASE_URL;
  }

  function headers_() {
    return {
      Authorization: 'Bearer ' + getApiKey_(),
      'Content-Type': 'application/json',
      'X-Senti-SDK': 'apps-script/2.0.0'
    };
  }

  function request_(method, path, body) {
    var options = {
      method: method,
      headers: headers_(),
      muteHttpExceptions: true
    };
    if (body !== undefined && body !== null) {
      options.contentType = 'application/json';
      options.payload = JSON.stringify(body);
    }

    var response = UrlFetchApp.fetch(getBaseUrl_() + path, options);
    var status = response.getResponseCode();
    var text = response.getContentText();
    var parsed;
    try {
      parsed = JSON.parse(text);
    } catch (e) {
      parsed = {};
    }

    if (status < 200 || status >= 300) {
      throw new SentiError(
        status,
        parsed.code || 'API_ERROR',
        parsed.message || text || 'Senti API request failed'
      );
    }
    return parsed.data;
  }

  function post_(path, body) {
    return request_('POST', path, body);
  }

  function get_(path) {
    return request_('GET', path);
  }

  // ---- Finance ----------------------------------------------------------

  function paye(grossSalary, period) {
    return post_('/financial/paye', {
      gross_salary: grossSalary,
      period: period || 'monthly'
    });
    // -> { gross_salary, taxable_income, paye_tax, nssf, sha, housing_levy,
    //      net_salary, effective_rate, tax_band }
  }

  function emi(principal, annualRate, months, includeSchedule) {
    return post_('/financial/emi', {
      principal: principal,
      annual_rate: annualRate,
      months: months,
      include_schedule: !!includeSchedule
    });
    // -> { principal, monthly_rate, emi, total_payment, total_interest, schedule? }
  }

  function par(overdueAmount, totalPortfolio) {
    return post_('/financial/par', {
      overdue_amount: overdueAmount,
      total_portfolio: totalPortfolio
    });
  }

  function vat(amount, inclusive) {
    return post_('/financial/vat', {
      amount: amount,
      inclusive: !!inclusive
    });
  }

  function tot(annualRevenue) {
    return post_('/financial/tot', { annual_revenue: annualRevenue });
  }

  // ---- Currency -----------------------------------------------------------

  function convert(amount, fromCcy, toCcy) {
    return post_('/currency/convert', {
      amount: amount,
      from_ccy: fromCcy,
      to_ccy: toCcy
    });
    // -> { from, to, amount, converted, rate, source }
  }

  function rates(base) {
    return get_('/currency/rates?base=' + encodeURIComponent(base || 'KES'));
  }

  // ---- AI -------------------------------------------------------------

  function query(message, conversationId) {
    return post_('/personal/process', {
      query: message,
      conversation_id: conversationId || null
    });
  }

  // ---- Payments ---------------------------------------------------------

  function stkPush(phone, amount, accountRef, description) {
    return post_('/payments/stk_push', {
      phone_number: phone,
      amount: amount,
      account_ref: accountRef,
      description: description || ''
    });
  }

  // ---- Webhooks -----------------------------------------------------------

  /**
   * verifyWebhook — real, working HMAC-SHA256 verification (unlike VBA,
   * Apps Script has a proper crypto primitive: Utilities.computeHmacSha256Signature).
   *
   * signature header format: "t=<unix_ts>,v1=<hex_hmac>"
   * computed = HMAC-SHA256(secret, "<t>.<payload>"), hex-encoded, compared to v1.
   * Rejects if |now - t| > 300 seconds.
   */
  function verifyWebhook(payload, signature, secret) {
    var parts = {};
    signature.split(',').forEach(function (piece) {
      var idx = piece.indexOf('=');
      if (idx > -1) {
        parts[piece.substring(0, idx).trim()] = piece.substring(idx + 1).trim();
      }
    });

    var ts = parts['t'];
    var expected = parts['v1'];
    if (!ts || !expected) return false;

    var now = Math.floor(Date.now() / 1000);
    if (Math.abs(now - parseInt(ts, 10)) > 300) return false;

    var signedPayload = ts + '.' + payload;
    var rawBytes = Utilities.computeHmacSha256Signature(signedPayload, secret);
    var computed = rawBytes.map(function (byte) {
      var v = (byte < 0 ? byte + 256 : byte).toString(16);
      return v.length === 1 ? '0' + v : v;
    }).join('');

    return constantTimeEquals_(computed, expected.toLowerCase());
  }

  function constantTimeEquals_(a, b) {
    if (a.length !== b.length) return false;
    var mismatch = 0;
    for (var i = 0; i < a.length; i++) {
      mismatch |= a.charCodeAt(i) ^ b.charCodeAt(i);
    }
    return mismatch === 0;
  }

  return {
    setApiKey_: setApiKey_,
    paye: paye,
    emi: emi,
    par: par,
    vat: vat,
    tot: tot,
    convert: convert,
    rates: rates,
    query: query,
    stkPush: stkPush,
    verifyWebhook: verifyWebhook
  };
})();

// ===========================================================================
// Custom spreadsheet functions — usable directly from cells, e.g. =SENTI_PAYE(A1)
// ===========================================================================

/**
 * Compute Kenyan PAYE tax for a gross salary.
 * @param {number} grossSalary Gross salary amount.
 * @param {string=} period "monthly" (default) or "annual".
 * @return {Array<Array<*>>} Two rows: field names and values (gross_salary,
 *   taxable_income, paye_tax, nssf, sha, housing_levy, net_salary,
 *   effective_rate, tax_band).
 * @customfunction
 */
function SENTI_PAYE(grossSalary, period) {
  var d = SentiClient_.paye(grossSalary, period);
  return [
    ['gross_salary', 'taxable_income', 'paye_tax', 'nssf', 'sha', 'housing_levy', 'net_salary', 'effective_rate', 'tax_band'],
    [d.gross_salary, d.taxable_income, d.paye_tax, d.nssf, d.sha, d.housing_levy, d.net_salary, d.effective_rate, d.tax_band]
  ];
}

/**
 * Compute a loan EMI (equated monthly installment).
 * @param {number} principal Loan principal.
 * @param {number} annualRate Annual interest rate (percent).
 * @param {number} months Loan term in months.
 * @param {boolean=} includeSchedule Whether to request the amortization schedule (not returned by this cell function; use SentiClient_.emi() from script for that).
 * @return {Array<Array<*>>} Two rows: field names and values (principal,
 *   monthly_rate, emi, total_payment, total_interest).
 * @customfunction
 */
function SENTI_EMI(principal, annualRate, months, includeSchedule) {
  var d = SentiClient_.emi(principal, annualRate, months, includeSchedule);
  return [
    ['principal', 'monthly_rate', 'emi', 'total_payment', 'total_interest'],
    [d.principal, d.monthly_rate, d.emi, d.total_payment, d.total_interest]
  ];
}

/**
 * Compute portfolio-at-risk.
 * @param {number} overdueAmount Overdue amount.
 * @param {number} totalPortfolio Total portfolio value.
 * @return {*} The raw PAR response as JSON text (field set is open-ended).
 * @customfunction
 */
function SENTI_PAR(overdueAmount, totalPortfolio) {
  return JSON.stringify(SentiClient_.par(overdueAmount, totalPortfolio));
}

/**
 * Compute VAT.
 * @param {number} amount Amount.
 * @param {boolean=} inclusive Whether amount is VAT-inclusive.
 * @return {*} The raw VAT response as JSON text.
 * @customfunction
 */
function SENTI_VAT(amount, inclusive) {
  return JSON.stringify(SentiClient_.vat(amount, inclusive));
}

/**
 * Compute Turnover Tax (TOT).
 * @param {number} annualRevenue Annual revenue.
 * @return {*} The raw TOT response as JSON text.
 * @customfunction
 */
function SENTI_TOT(annualRevenue) {
  return JSON.stringify(SentiClient_.tot(annualRevenue));
}

/**
 * Convert an amount between currencies.
 * @param {number} amount Amount to convert.
 * @param {string} fromCcy Source currency code.
 * @param {string} toCcy Target currency code.
 * @return {Array<Array<*>>} Two rows: field names and values (from, to,
 *   amount, converted, rate, source).
 * @customfunction
 */
function SENTI_CONVERT(amount, fromCcy, toCcy) {
  var d = SentiClient_.convert(amount, fromCcy, toCcy);
  return [
    ['from', 'to', 'amount', 'converted', 'rate', 'source'],
    [d.from, d.to, d.amount, d.converted, d.rate, d.source]
  ];
}

/**
 * Get current currency rates for a base currency.
 * @param {string=} base Base currency code (default "KES").
 * @return {*} The raw rates response as JSON text.
 * @customfunction
 */
function SENTI_RATES(base) {
  return JSON.stringify(SentiClient_.rates(base));
}

/**
 * Send a natural-language query to the Senti AI assistant.
 * @param {string} message Query text.
 * @param {string=} conversationId Optional conversation id to continue a thread.
 * @return {*} The raw response as JSON text.
 * @customfunction
 */
function SENTI_QUERY(message, conversationId) {
  return JSON.stringify(SentiClient_.query(message, conversationId));
}

/**
 * Trigger an M-Pesa STK push payment prompt.
 * @param {string} phone Phone number (MSISDN).
 * @param {number} amount Amount to charge.
 * @param {string} accountRef Account reference.
 * @param {string=} description Optional payment description.
 * @return {*} The raw response as JSON text.
 * @customfunction
 */
function SENTI_STK_PUSH(phone, amount, accountRef, description) {
  return JSON.stringify(SentiClient_.stkPush(phone, amount, accountRef, description));
}

/**
 * Verify a Senti webhook signature.
 * @param {string} payload Raw webhook request body.
 * @param {string} signature Signature header value ("t=...,v1=...").
 * @param {string} secret Webhook signing secret.
 * @return {boolean} True if the signature is valid and not expired.
 * @customfunction
 */
function SENTI_VERIFY_WEBHOOK(payload, signature, secret) {
  return SentiClient_.verifyWebhook(payload, signature, secret);
}

/**
 * One-time setup helper: store your Senti API key in Script Properties.
 * Run this once from the Apps Script editor (select function, click Run),
 * then delete the key argument from source so it isn't left in code.
 */
function sentiSetApiKey(apiKey) {
  SentiClient_.setApiKey_(apiKey);
}
