# Senti SDK for Google Sheets (Apps Script)

An Apps Script port of `sdk/python/senti/__init__.py`'s `SentiClient`, for
calling the Senti API from a Google Sheet, either via custom cell functions
or from a bound script. Uses `UrlFetchApp.fetch()` for HTTP and
`Utilities.computeHmacSha256Signature()` for real HMAC-SHA256 webhook
verification — both are standard Apps Script built-ins, no external library
needed.

## Install

1. Open your Google Sheet → **Extensions → Apps Script**.
2. Delete the default boilerplate in `Code.gs` (or add a new script file).
3. Copy the contents of `SentiClient.gs` into the editor and save.
4. Set your API key via **Script Properties** (do not hardcode it in code):
   - In the Apps Script editor: **Project Settings** (gear icon) → **Script properties** → **Add script property** → key `SENTI_API_KEY`, value your key.
   - Or run the `sentiSetApiKey` helper once from the editor (select the function from the toolbar dropdown, click **Run**, then remove the key from source afterward):
     ```js
     function setup() {
       sentiSetApiKey('sk_live_your_key_here');
     }
     ```
5. On first run, Apps Script will prompt you to authorize the script (it needs permission to make external HTTP requests via `UrlFetchApp`).

## Usage

Directly from cells:

```
=SENTI_PAYE(150000)
=SENTI_EMI(500000, 13.5, 36)
=SENTI_CONVERT(1000, "USD", "KES")
=SENTI_RATES("KES")
=SENTI_VERIFY_WEBHOOK(A1, A2, "whsec_...")
```

From a script:

```js
function runPaye() {
  var result = SentiClient_.paye(150000, 'monthly');
  Logger.log('Net salary: ' + result.net_salary);
}
```

## Endpoints covered

Same endpoint paths and JSON field names as `sdk/python/senti`:
`/financial/paye`, `/financial/emi`, `/financial/par`, `/financial/vat`,
`/financial/tot`, `/currency/convert`, `/currency/rates`,
`/personal/process`, `/payments/stk_push`.

## Webhook verification

`SentiClient_.verifyWebhook()` (and the `=SENTI_VERIFY_WEBHOOK()` custom
function) is a real, working implementation — Apps Script's
`Utilities.computeHmacSha256Signature()` is a proper crypto primitive,
unlike VBA. It replicates the Python reference exactly: parses
`t=<unix_ts>,v1=<hex_hmac>` from the signature header, computes
`HMAC-SHA256(secret, "<t>.<payload>")` hex-encoded, compares it to `v1` with
a constant-time comparison, and rejects the signature if the timestamp is
more than 300 seconds from the current time.
