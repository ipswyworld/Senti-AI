Attribute VB_Name = "SentiClient"
'===============================================================================
' SentiClient.bas — Senti SDK for Excel (VBA)
'
' Ports the surface of sdk/python/senti/__init__.py (SentiClient) to VBA so the
' same Senti API can be called from Excel worksheet formulas or macro buttons.
' Uses WinHttp.WinHttpRequest.5.1 (standard Windows COM component — no external
' install required) for HTTP, and a minimal regex-based JSON reader since VBA
' has no built-in JSON parser.
'
' Endpoint paths and wire field names are copied verbatim from
' sdk/python/senti/__init__.py — do not change them without updating both SDKs.
'
' Setup: see sdk/excel/README.md. Call SentiSetApiKey "sk_live_..." once (e.g.
' from Workbook_Open) before using any Senti* function.
'===============================================================================
Option Explicit

Public Const SENTI_BASE_URL As String = "https://api.senti.ai/v2"

' Module-level API key, set once via SentiSetApiKey.
Private m_ApiKey As String
Private m_BaseUrl As String

' ------------------------------------------------------------------
' Configuration
' ------------------------------------------------------------------

Public Sub SentiSetApiKey(ByVal apiKey As String, Optional ByVal baseUrl As String = SENTI_BASE_URL)
    If Len(apiKey) = 0 Then Err.Raise vbObjectError + 500, "SentiClient", "api_key is required"
    m_ApiKey = apiKey
    m_BaseUrl = baseUrl
End Sub

Private Function BaseUrl() As String
    If Len(m_BaseUrl) = 0 Then
        BaseUrl = SENTI_BASE_URL
    Else
        BaseUrl = m_BaseUrl
    End If
End Function

Private Function ApiKey() As String
    If Len(m_ApiKey) = 0 Then
        Err.Raise vbObjectError + 501, "SentiClient", _
            "Senti API key not set. Call SentiSetApiKey ""sk_...""  before using Senti* functions."
    End If
    ApiKey = m_ApiKey
End Function

' ------------------------------------------------------------------
' HTTP transport (WinHttpRequest — mirrors SentiClient._post / _get)
' ------------------------------------------------------------------

Private Function SentiHttp(ByVal method As String, ByVal path As String, Optional ByVal jsonBody As String = "") As String
    Dim http As Object
    Set http = CreateObject("WinHttp.WinHttpRequest.5.1")

    http.Open method, BaseUrl() & path, False
    http.SetRequestHeader "Authorization", "Bearer " & ApiKey()
    http.SetRequestHeader "Content-Type", "application/json"
    http.SetRequestHeader "X-Senti-SDK", "excel-vba/2.0.0"
    http.SetTimeouts 5000, 5000, 30000, 30000

    If Len(jsonBody) > 0 Then
        http.Send jsonBody
    Else
        http.Send
    End If

    Dim status As Long
    status = http.status

    If status < 200 Or status >= 300 Then
        Dim code As String, msg As String
        code = JsonGetString(http.responseText, "code")
        msg = JsonGetString(http.responseText, "message")
        If Len(code) = 0 Then code = "API_ERROR"
        Err.Raise vbObjectError + 512 + (status Mod 1000), "SentiClient", _
            "SentiError [" & status & " " & code & "]: " & msg
    End If

    SentiHttp = http.responseText
End Function

Private Function SentiPost(ByVal path As String, ByVal jsonBody As String) As String
    SentiPost = SentiHttp("POST", path, jsonBody)
End Function

Private Function SentiGet(ByVal path As String) As String
    SentiGet = SentiHttp("GET", path)
End Function

' ------------------------------------------------------------------
' Minimal JSON reader (regex-based).
' The Senti API returns flat {"data": {...}} objects for every endpoint used
' here, so a full JSON parser is unnecessary — we just pull "key": value pairs
' by name out of the raw response text. Nested arrays (e.g. EMI's optional
' "schedule") are NOT parsed into cells; use SentiEmiScheduleJson for those.
' ------------------------------------------------------------------

Private Function JsonRegex(ByVal pattern As String) As Object
    Dim re As Object
    Set re = CreateObject("VBScript.RegExp")
    re.Pattern = pattern
    re.IgnoreCase = True
    re.Global = False
    Set JsonRegex = re
End Function

Private Function JsonGetRaw(ByVal json As String, ByVal key As String) As String
    ' Returns the raw (still-quoted, if a string) matched value text, or "" if absent.
    Dim re As Object, m As Object
    Set re = JsonRegex("""" & key & """\s*:\s*(""(?:\\.|[^""\\])*""|-?\d+\.?\d*(?:[eE][+-]?\d+)?|true|false|null)")
    If re.Test(json) Then
        Set m = re.Execute(json)(0)
        JsonGetRaw = m.SubMatches(0)
    Else
        JsonGetRaw = ""
    End If
End Function

Private Function JsonGetString(ByVal json As String, ByVal key As String) As String
    Dim raw As String
    raw = JsonGetRaw(json, key)
    If Len(raw) >= 2 And Left(raw, 1) = """" And Right(raw, 1) = """" Then
        raw = Mid(raw, 2, Len(raw) - 2)
        raw = Replace(raw, "\""", """")
        raw = Replace(raw, "\\", "\")
    End If
    JsonGetString = raw
End Function

Private Function JsonGetNumber(ByVal json As String, ByVal key As String) As Double
    Dim raw As String
    raw = JsonGetRaw(json, key)
    If Len(raw) = 0 Then
        JsonGetNumber = 0
    Else
        JsonGetNumber = CDbl(raw)
    End If
End Function

Private Function JsonGetBool(ByVal json As String, ByVal key As String) As Boolean
    JsonGetBool = (LCase(JsonGetRaw(json, key)) = "true")
End Function

Private Function JsonEscape(ByVal s As String) As String
    s = Replace(s, "\", "\\")
    s = Replace(s, """", "\""")
    JsonEscape = s
End Function

Private Function BoolJson(ByVal b As Boolean) As String
    If b Then BoolJson = "true" Else BoolJson = "false"
End Function

' ------------------------------------------------------------------
' Finance — POST /financial/paye, /financial/emi, /financial/par,
'           /financial/vat, /financial/tot
' ------------------------------------------------------------------

' =PayeCalc(grossSalary, [period]) -> horizontal spill array:
' gross_salary | taxable_income | paye_tax | nssf | sha | housing_levy | net_salary | effective_rate | tax_band
Public Function PayeCalc(ByVal grossSalary As Double, Optional ByVal period As String = "monthly") As Variant
    Dim body As String
    body = "{""gross_salary"":" & grossSalary & ",""period"":""" & JsonEscape(period) & """}"
    Dim json As String
    json = SentiPost("/financial/paye", body)

    Dim result(1, 8) As Variant
    result(0, 0) = "gross_salary": result(1, 0) = JsonGetNumber(json, "gross_salary")
    result(0, 1) = "taxable_income": result(1, 1) = JsonGetNumber(json, "taxable_income")
    result(0, 2) = "paye_tax": result(1, 2) = JsonGetNumber(json, "paye_tax")
    result(0, 3) = "nssf": result(1, 3) = JsonGetNumber(json, "nssf")
    result(0, 4) = "sha": result(1, 4) = JsonGetNumber(json, "sha")
    result(0, 5) = "housing_levy": result(1, 5) = JsonGetNumber(json, "housing_levy")
    result(0, 6) = "net_salary": result(1, 6) = JsonGetNumber(json, "net_salary")
    result(0, 7) = "effective_rate": result(1, 7) = JsonGetNumber(json, "effective_rate")
    result(0, 8) = "tax_band": result(1, 8) = JsonGetString(json, "tax_band")
    PayeCalc = result
End Function

' =EmiCalc(principal, annualRate, months, [includeSchedule]) -> horizontal spill array:
' principal | monthly_rate | emi | total_payment | total_interest
Public Function EmiCalc(ByVal principal As Double, ByVal annualRate As Double, ByVal months As Long, _
                         Optional ByVal includeSchedule As Boolean = False) As Variant
    Dim body As String
    body = "{""principal"":" & principal & ",""annual_rate"":" & annualRate & _
           ",""months"":" & months & ",""include_schedule"":" & BoolJson(includeSchedule) & "}"
    Dim json As String
    json = SentiPost("/financial/emi", body)

    Dim result(1, 4) As Variant
    result(0, 0) = "principal": result(1, 0) = JsonGetNumber(json, "principal")
    result(0, 1) = "monthly_rate": result(1, 1) = JsonGetNumber(json, "monthly_rate")
    result(0, 2) = "emi": result(1, 2) = JsonGetNumber(json, "emi")
    result(0, 3) = "total_payment": result(1, 3) = JsonGetNumber(json, "total_payment")
    result(0, 4) = "total_interest": result(1, 4) = JsonGetNumber(json, "total_interest")
    EmiCalc = result
End Function

' Returns the raw JSON (including the "schedule" array, if requested) for EmiCalc,
' since VBA cell formulas cannot easily hold an array-of-objects. Use JsonGetNumber
' / JsonGetString on the result, or paste into a cell to inspect.
Public Function EmiCalcScheduleJson(ByVal principal As Double, ByVal annualRate As Double, ByVal months As Long) As String
    Dim body As String
    body = "{""principal"":" & principal & ",""annual_rate"":" & annualRate & _
           ",""months"":" & months & ",""include_schedule"":true}"
    EmiCalcScheduleJson = SentiPost("/financial/emi", body)
End Function

' ParCalc / VatCalc / TotCalc mirror the Python client, which returns the raw
' response dict (no fixed dataclass) for these three endpoints — so these
' return the raw JSON text too. Pull individual fields with SentiJsonGet.
Public Function ParCalc(ByVal overdueAmount As Double, ByVal totalPortfolio As Double) As String
    Dim body As String
    body = "{""overdue_amount"":" & overdueAmount & ",""total_portfolio"":" & totalPortfolio & "}"
    ParCalc = SentiPost("/financial/par", body)
End Function

Public Function VatCalc(ByVal amount As Double, Optional ByVal inclusive As Boolean = False) As String
    Dim body As String
    body = "{""amount"":" & amount & ",""inclusive"":" & BoolJson(inclusive) & "}"
    VatCalc = SentiPost("/financial/vat", body)
End Function

Public Function TotCalc(ByVal annualRevenue As Double) As String
    Dim body As String
    body = "{""annual_revenue"":" & annualRevenue & "}"
    TotCalc = SentiPost("/financial/tot", body)
End Function

' Generic helper for reading a field out of the raw-JSON functions above,
' e.g. =SentiJsonGet(ParCalc(5000,100000), "par_ratio")
Public Function SentiJsonGet(ByVal json As String, ByVal key As String) As Variant
    Dim raw As String
    raw = JsonGetRaw(json, key)
    If Len(raw) = 0 Then
        SentiJsonGet = CVErr(xlErrNA)
    ElseIf Left(raw, 1) = """" Then
        SentiJsonGet = JsonGetString(json, key)
    ElseIf LCase(raw) = "true" Or LCase(raw) = "false" Then
        SentiJsonGet = (LCase(raw) = "true")
    Else
        SentiJsonGet = CDbl(raw)
    End If
End Function

' ------------------------------------------------------------------
' Currency — POST /currency/convert, GET /currency/rates
' ------------------------------------------------------------------

' =ConvertCurrency(amount, fromCcy, toCcy) -> horizontal spill array:
' from | to | amount | converted | rate | source
Public Function ConvertCurrency(ByVal amount As Double, ByVal fromCcy As String, ByVal toCcy As String) As Variant
    Dim body As String
    body = "{""amount"":" & amount & ",""from_ccy"":""" & JsonEscape(fromCcy) & _
           """,""to_ccy"":""" & JsonEscape(toCcy) & """}"
    Dim json As String
    json = SentiPost("/currency/convert", body)

    Dim result(1, 5) As Variant
    result(0, 0) = "from": result(1, 0) = JsonGetString(json, "from")
    result(0, 1) = "to": result(1, 1) = JsonGetString(json, "to")
    result(0, 2) = "amount": result(1, 2) = JsonGetNumber(json, "amount")
    result(0, 3) = "converted": result(1, 3) = JsonGetNumber(json, "converted")
    result(0, 4) = "rate": result(1, 4) = JsonGetNumber(json, "rate")
    result(0, 5) = "source": result(1, 5) = JsonGetString(json, "source")
    ConvertCurrency = result
End Function

' =GetRates([base]) -> raw JSON text (rates payload shape is open-ended per
' base currency; use SentiJsonGet to pull a specific field/rate out).
Public Function GetRates(Optional ByVal base As String = "KES") As String
    GetRates = SentiGet("/currency/rates?base=" & base)
End Function

' ------------------------------------------------------------------
' AI — POST /personal/process
' ------------------------------------------------------------------

Public Function Query(ByVal message As String, Optional ByVal conversationId As String = "") As String
    Dim body As String
    If Len(conversationId) = 0 Then
        body = "{""query"":""" & JsonEscape(message) & """,""conversation_id"":null}"
    Else
        body = "{""query"":""" & JsonEscape(message) & """,""conversation_id"":""" & JsonEscape(conversationId) & """}"
    End If
    Query = SentiPost("/personal/process", body)
End Function

' ------------------------------------------------------------------
' Payments — POST /payments/stk_push
' ------------------------------------------------------------------

Public Function StkPush(ByVal phone As String, ByVal amount As Double, ByVal accountRef As String, _
                         Optional ByVal description As String = "") As String
    Dim body As String
    body = "{""phone_number"":""" & JsonEscape(phone) & """,""amount"":" & amount & _
           ",""account_ref"":""" & JsonEscape(accountRef) & """,""description"":""" & JsonEscape(description) & """}"
    StkPush = SentiPost("/payments/stk_push", body)
End Function

' ------------------------------------------------------------------
' Webhooks — verify_webhook
'
' HONESTY NOTE (read before relying on this in production):
'   Stock VBA has no built-in HMAC-SHA256 primitive, and the .NET
'   System.Security.Cryptography classes are NOT COM-visible by default, so
'   CreateObject("System.Security.Cryptography.HMACSHA256") will fail on a
'   normal end-user machine unless someone has separately registered a
'   COM-interop shim for it (not a standard Office/Windows component — unlike
'   WinHttpRequest or VBScript.RegExp, which ARE always present).
'
'   The implementation below is a pure-VBA SHA-256 / HMAC-SHA256 (no external
'   dependency), written directly from the FIPS 180-4 specification using
'   VBA7 LongLong 32-bit-masked arithmetic. It has NOT been executed against
'   NIST/RFC 4231 HMAC-SHA256 test vectors in this environment (no VBA
'   runtime is available in this sandbox to run it) — treat it as
'   completeness/testing tooling, verify it yourself against known test
'   vectors before depending on it, and prefer verifying Senti webhook
'   signatures server-side (Python/TypeScript SDK, or your backend) for
'   anything security-critical. It also requires 64-bit Office (VBA7 +
'   Win64) because it needs the LongLong type; on 32-bit Office it raises a
'   clear error instead of silently giving a wrong answer.
' ------------------------------------------------------------------

Public Function VerifyWebhook(ByVal payload As String, ByVal signature As String, ByVal secret As String) As Boolean
#If Not (Win64 And VBA7) Then
    Err.Raise vbObjectError + 599, "SentiClient", _
        "VerifyWebhook requires 64-bit Office (VBA7 LongLong support). " & _
        "Verify this webhook server-side instead (see sdk/python or sdk/typescript)."
#Else
    Dim ts As String, expected As String
    Dim parts() As String, i As Long, kv() As String
    parts = Split(signature, ",")
    For i = LBound(parts) To UBound(parts)
        kv = Split(parts(i), "=")
        If UBound(kv) >= 1 Then
            Select Case Trim(kv(0))
                Case "t": ts = Trim(kv(1))
                Case "v1": expected = Trim(kv(1))
            End Select
        End If
    Next i

    If Len(ts) = 0 Or Len(expected) = 0 Then
        VerifyWebhook = False
        Exit Function
    End If

    If Abs(CDbl(DateDiff("s", "1970-01-01", Now)) - CDbl(ts)) > 300 Then
        ' Note: Now is local time; for exact parity with server UTC "now" this
        ' comparison should use a UTC clock source in production.
        VerifyWebhook = False
        Exit Function
    End If

    Dim computed As String
    computed = HmacSha256Hex(secret, ts & "." & payload)
    VerifyWebhook = (LCase(computed) = LCase(expected))
#End If
End Function

#If Win64 And VBA7 Then

Private Function RotR(ByVal x As LongLong, ByVal n As Long) As LongLong
    Dim mask As LongLong: mask = &HFFFFFFFF^
    x = x And mask
    RotR = ((x \ CLngLng(2 ^ n)) Or (x * CLngLng(2 ^ (32 - n)))) And mask
End Function

Private Function ShR(ByVal x As LongLong, ByVal n As Long) As LongLong
    Dim mask As LongLong: mask = &HFFFFFFFF^
    ShR = (x And mask) \ CLngLng(2 ^ n)
End Function

Private Function Mask32(ByVal x As LongLong) As LongLong
    Mask32 = x And &HFFFFFFFF^
End Function

Private Function Utf8Bytes(ByVal s As String) As Byte()
    Dim stm As Object
    Set stm = CreateObject("ADODB.Stream")
    stm.Type = 2 ' text
    stm.Mode = 3
    stm.Charset = "utf-8"
    stm.Open
    stm.WriteText s
    stm.Position = 0
    stm.Type = 1 ' binary
    ' Skip the UTF-8 BOM (EF BB BF) that ADODB.Stream writes.
    Dim raw() As Byte
    raw = stm.Read
    stm.Close
    ' Note: VBA's "And" is not short-circuiting, so the BOM check must be
    ' split into a length guard first to avoid a subscript-out-of-range error
    ' on very short (<3 byte) inputs.
    Dim hasBom As Boolean
    hasBom = False
    If UBound(raw) >= 2 Then
        hasBom = (raw(0) = &HEF And raw(1) = &HBB And raw(2) = &HBF)
    End If
    If hasBom Then
        Dim trimmed() As Byte
        ReDim trimmed(UBound(raw) - 3)
        Dim i As Long
        For i = 3 To UBound(raw)
            trimmed(i - 3) = raw(i)
        Next i
        Utf8Bytes = trimmed
    Else
        Utf8Bytes = raw
    End If
End Function

' Core SHA-256 over a byte array, returns 8 32-bit words (as LongLong, masked).
Private Function Sha256Core(ByVal msg() As Byte, ByVal hasData As Boolean) As LongLong()
    Dim K(63) As LongLong
    K(0) = &H428A2F98^: K(1) = &H71374491^: K(2) = &HB5C0FBCF^: K(3) = &HE9B5DBA5^
    K(4) = &H3956C25B^: K(5) = &H59F111F1^: K(6) = &H923F82A4^: K(7) = &HAB1C5ED5^
    K(8) = &HD807AA98^: K(9) = &H12835B01^: K(10) = &H243185BE^: K(11) = &H550C7DC3^
    K(12) = &H72BE5D74^: K(13) = &H80DEB1FE^: K(14) = &H9BDC06A7^: K(15) = &HC19BF174^
    K(16) = &HE49B69C1^: K(17) = &HEFBE4786^: K(18) = &H0FC19DC6^: K(19) = &H240CA1CC^
    K(20) = &H2DE92C6F^: K(21) = &H4A7484AA^: K(22) = &H5CB0A9DC^: K(23) = &H76F988DA^
    K(24) = &H983E5152^: K(25) = &HA831C66D^: K(26) = &HB00327C8^: K(27) = &HBF597FC7^
    K(28) = &HC6E00BF3^: K(29) = &HD5A79147^: K(30) = &H06CA6351^: K(31) = &H14292967^
    K(32) = &H27B70A85^: K(33) = &H2E1B2138^: K(34) = &H4D2C6DFC^: K(35) = &H53380D13^
    K(36) = &H650A7354^: K(37) = &H766A0ABB^: K(38) = &H81C2C92E^: K(39) = &H92722C85^
    K(40) = &HA2BFE8A1^: K(41) = &HA81A664B^: K(42) = &HC24B8B70^: K(43) = &HC76C51A3^
    K(44) = &HD192E819^: K(45) = &HD6990624^: K(46) = &HF40E3585^: K(47) = &H106AA070^
    K(48) = &H19A4C116^: K(49) = &H1E376C08^: K(50) = &H2748774C^: K(51) = &H34B0BCB5^
    K(52) = &H391C0CB3^: K(53) = &H4ED8AA4A^: K(54) = &H5B9CCA4F^: K(55) = &H682E6FF3^
    K(56) = &H748F82EE^: K(57) = &H78A5636F^: K(58) = &H84C87814^: K(59) = &H8CC70208^
    K(60) = &H90BEFFFA^: K(61) = &HA4506CEB^: K(62) = &HBEF9A3F7^: K(63) = &HC67178F2^

    Dim H(7) As LongLong
    H(0) = &H6A09E667^: H(1) = &HBB67AE85^: H(2) = &H3C6EF372^: H(3) = &HA54FF53A^
    H(4) = &H510E527F^: H(5) = &H9B05688C^: H(6) = &H1F83D9AB^: H(7) = &H5BE0CD19^

    ' Padding
    Dim msgLen As Long
    If hasData Then msgLen = UBound(msg) - LBound(msg) + 1 Else msgLen = 0
    Dim bitLen As LongLong
    bitLen = CLngLng(msgLen) * 8

    Dim padLen As Long
    padLen = ((56 - (msgLen + 1) Mod 64) + 64) Mod 64
    Dim totalLen As Long
    totalLen = msgLen + 1 + padLen + 8

    Dim buf() As Byte
    ReDim buf(totalLen - 1)
    Dim i As Long
    For i = 0 To msgLen - 1
        buf(i) = msg(i)
    Next i
    buf(msgLen) = &H80

    For i = totalLen - 8 To totalLen - 1
        Dim shift As Long
        shift = (totalLen - 1 - i) * 8
        buf(i) = CByte((bitLen \ CLngLng(2 ^ shift)) And &HFF)
    Next i

    ' Process 512-bit (64-byte) chunks
    Dim chunkStart As Long
    For chunkStart = 0 To totalLen - 1 Step 64
        Dim W(63) As LongLong
        Dim wi As Long
        For wi = 0 To 15
            Dim b0 As LongLong, b1 As LongLong, b2 As LongLong, b3 As LongLong
            b0 = buf(chunkStart + wi * 4)
            b1 = buf(chunkStart + wi * 4 + 1)
            b2 = buf(chunkStart + wi * 4 + 2)
            b3 = buf(chunkStart + wi * 4 + 3)
            W(wi) = Mask32((b0 * CLngLng(2 ^ 24)) Or (b1 * CLngLng(2 ^ 16)) Or (b2 * CLngLng(2 ^ 8)) Or b3)
        Next wi
        For wi = 16 To 63
            Dim s0 As LongLong, s1 As LongLong
            s0 = RotR(W(wi - 15), 7) Xor RotR(W(wi - 15), 18) Xor ShR(W(wi - 15), 3)
            s1 = RotR(W(wi - 2), 17) Xor RotR(W(wi - 2), 19) Xor ShR(W(wi - 2), 10)
            W(wi) = Mask32(W(wi - 16) + s0 + W(wi - 7) + s1)
        Next wi

        Dim a As LongLong, bb As LongLong, cc As LongLong, dd As LongLong
        Dim e As LongLong, f As LongLong, g As LongLong, hh As LongLong
        a = H(0): bb = H(1): cc = H(2): dd = H(3)
        e = H(4): f = H(5): g = H(6): hh = H(7)

        For wi = 0 To 63
            Dim S1 As LongLong, ch As LongLong, temp1 As LongLong
            Dim S0 As LongLong, maj As LongLong, temp2 As LongLong
            S1 = RotR(e, 6) Xor RotR(e, 11) Xor RotR(e, 25)
            ch = (e And f) Xor ((Not e) And &HFFFFFFFF^ And g)
            temp1 = Mask32(hh + S1 + ch + K(wi) + W(wi))
            S0 = RotR(a, 2) Xor RotR(a, 13) Xor RotR(a, 22)
            maj = (a And bb) Xor (a And cc) Xor (bb And cc)
            temp2 = Mask32(S0 + maj)
            hh = gg_(g)
            g = f
            f = e
            e = Mask32(dd + temp1)
            dd = cc
            cc = bb
            bb = a
            a = Mask32(temp1 + temp2)
        Next wi

        H(0) = Mask32(H(0) + a)
        H(1) = Mask32(H(1) + bb)
        H(2) = Mask32(H(2) + cc)
        H(3) = Mask32(H(3) + dd)
        H(4) = Mask32(H(4) + e)
        H(5) = Mask32(H(5) + f)
        H(6) = Mask32(H(6) + g)
        H(7) = Mask32(H(7) + hh)
    Next chunkStart

    Sha256Core = H
End Function

' Trivial passthrough helper (keeps the compression loop above readable).
Private Function gg_(ByVal x As LongLong) As LongLong
    gg_ = x
End Function

Private Function Sha256Bytes(ByVal msg() As Byte, ByVal hasData As Boolean) As Byte()
    Dim H() As LongLong
    H = Sha256Core(msg, hasData)
    Dim outb(31) As Byte
    Dim i As Long, w As Long
    For w = 0 To 7
        For i = 0 To 3
            outb(w * 4 + i) = CByte((H(w) \ CLngLng(2 ^ ((3 - i) * 8))) And &HFF)
        Next i
    Next w
    Sha256Bytes = outb
End Function

Private Function BytesToHex(ByVal b() As Byte) As String
    Dim i As Long, s As String
    For i = LBound(b) To UBound(b)
        s = s & Right("0" & Hex(b(i)), 2)
    Next i
    BytesToHex = LCase(s)
End Function

' HMAC-SHA256 per RFC 2104, built on the SHA-256 core above.
Private Function HmacSha256Hex(ByVal key As String, ByVal message As String) As String
    Const blockSize As Long = 64
    Dim keyBytes() As Byte
    keyBytes = Utf8Bytes(key)

    If (UBound(keyBytes) - LBound(keyBytes) + 1) > blockSize Then
        keyBytes = Sha256Bytes(keyBytes, True)
    End If

    Dim keyLen As Long
    keyLen = UBound(keyBytes) - LBound(keyBytes) + 1

    Dim ipad(blockSize - 1) As Byte, opad(blockSize - 1) As Byte
    Dim i As Long
    For i = 0 To blockSize - 1
        Dim kb As Byte
        If i < keyLen Then kb = keyBytes(i) Else kb = 0
        ipad(i) = kb Xor &H36
        opad(i) = kb Xor &H5C
    Next i

    Dim msgBytes() As Byte
    msgBytes = Utf8Bytes(message)
    Dim msgLen As Long
    msgLen = UBound(msgBytes) - LBound(msgBytes) + 1

    Dim inner() As Byte
    ReDim inner(blockSize + msgLen - 1)
    For i = 0 To blockSize - 1
        inner(i) = ipad(i)
    Next i
    For i = 0 To msgLen - 1
        inner(blockSize + i) = msgBytes(i)
    Next i
    Dim innerHash() As Byte
    innerHash = Sha256Bytes(inner, True)

    Dim outer(blockSize + 31) As Byte
    For i = 0 To blockSize - 1
        outer(i) = opad(i)
    Next i
    For i = 0 To 31
        outer(blockSize + i) = innerHash(i)
    Next i
    Dim finalHash() As Byte
    finalHash = Sha256Bytes(outer, True)

    HmacSha256Hex = BytesToHex(finalHash)
End Function

#End If
