# Senti SDK for Excel (VBA)

A VBA port of `sdk/python/senti/__init__.py`'s `SentiClient`, for calling the
Senti API from Excel worksheet formulas or macro buttons. Uses
`WinHttp.WinHttpRequest.5.1` for HTTP and `VBScript.RegExp` for lightweight
JSON field extraction — both are standard Windows COM components, no
external install or NuGet/reference library required.

## Install

1. Open Excel, press **Alt+F11** to open the VBA editor.
2. Right-click your workbook's project in the Project Explorer → **Import File...**
3. Select `SentiClient.bas` from this folder.
4. In the **Immediate Window** (Ctrl+G) or a `Workbook_Open` macro, set your API key once per session:
   ```vb
   SentiSetApiKey "sk_live_your_key_here"
   ```
   (Optionally pass a second argument to override the base URL, e.g. for a staging environment.)
5. Save the workbook as a macro-enabled file (`.xlsm`).

## Usage

From a cell (modern Excel spills multi-cell array results automatically):

```
=PayeCalc(150000)
=EmiCalc(500000, 13.5, 36)
=ConvertCurrency(1000, "USD", "KES")
=GetRates("KES")
=SentiJsonGet(ParCalc(5000, 100000), "par_ratio")
```

From a macro/button:

```vb
Sub RunPaye()
    Dim result As Variant
    result = PayeCalc(150000, "monthly")
    Debug.Print "Net salary: " & result(1, 6)
End Sub
```

## Endpoints covered

Same endpoint paths and JSON field names as `sdk/python/senti`:
`/financial/paye`, `/financial/emi`, `/financial/par`, `/financial/vat`,
`/financial/tot`, `/currency/convert`, `/currency/rates`,
`/personal/process`, `/payments/stk_push`.

## Webhook verification — read this before using `VerifyWebhook`

VBA has no built-in HMAC-SHA256 primitive, unlike Python (`hmac`/`hashlib`)
or Apps Script (`Utilities.computeHmacSha256Signature`). `SentiClient.bas`
includes a **pure-VBA SHA-256/HMAC-SHA256 implementation** written directly
from the FIPS 180-4 spec (no external dependency), but:

- It requires **64-bit Office** (VBA7 + `Win64`, for the `LongLong` type used
  in the 32-bit-word arithmetic). On 32-bit Office it raises a clear error
  instead of silently producing a wrong result.
- It has **not been executed against NIST/RFC 4231 test vectors** in this
  environment — there is no VBA runtime available here to run it. Validate
  it yourself against known HMAC-SHA256 test vectors before relying on it.
- For anything security-critical, prefer verifying Senti webhook signatures
  **server-side** (e.g. `sdk/python` or `sdk/typescript`, which have
  battle-tested crypto libraries) rather than in a spreadsheet macro.

`VerifyWebhook` is provided for completeness and local testing, not as a
guaranteed production-grade implementation.
