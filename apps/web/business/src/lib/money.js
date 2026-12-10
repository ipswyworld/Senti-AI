// Money and invoice-total arithmetic for the A-45 screens.
//
// Everything is done in exact integer cents (BigInt), never floating point, so the live totals on the New invoice
// screen match models/senti_ml/business/invoice_engine.py's compute_line / compute_totals to the cent:
//   unit_price and discount are quantized to cents (half-up), gross = quantity x unit_price (half-up to cents),
//   net = gross - discount, VAT = net x rate (half-up to cents), line total = net + VAT.
// Kenyan VAT: 16% standard; zero-rated and exempt carry no output VAT.

export const VAT_CODES = [
  { value: 'standard', label: 'Standard (16%)' },
  { value: 'zero_rated', label: 'Zero-rated (0%)' },
  { value: 'exempt', label: 'Exempt' },
];

// Rates as an exact fraction (numerator / 100).
const VAT_RATE_PERCENT = { standard: 16n, zero_rated: 0n, exempt: 0n };

export const MAX_LINES = 500;

// "12.345" -> { m: 12345n, s: 3 }. Signed values are accepted only when allowNegative is set. Returns null when the
// text is not a plain decimal number.
export function parseDecimal(value, { allowNegative = false } = {}) {
  if (value === null || value === undefined) return null;
  const text = String(value).trim();
  const match = /^([+-]?)(\d*)(?:\.(\d*))?$/.exec(text);
  if (!match || (match[2] === '' && (match[3] === undefined || match[3] === ''))) return null;
  const negative = match[1] === '-';
  if (negative && !allowNegative) return null;
  const frac = match[3] || '';
  const m = BigInt((match[2] || '0') + frac);
  return { m: negative ? -m : m, s: frac.length };
}

const pow10 = (n) => 10n ** BigInt(n);

// Divide two non-negative BigInts, rounding half-up (ROUND_HALF_UP for positive values).
function divHalfUp(num, den) {
  return (2n * num + den) / (2n * den);
}

// Signed half-up (away from zero on .5), same as Decimal ROUND_HALF_UP.
function divHalfUpSigned(num, den) {
  return num < 0n ? -divHalfUp(-num, den) : divHalfUp(num, den);
}

// A parsed decimal rounded to whole cents.
function decimalToCents(d) {
  if (d.s <= 2) return d.m * pow10(2 - d.s);
  return divHalfUpSigned(d.m, pow10(d.s - 2));
}

// Any amount (number, "1234.5", null) -> BigInt cents, or null if it is not a number.
export function toCents(value, opts = { allowNegative: true }) {
  if (typeof value === 'bigint') return value;
  if (typeof value === 'number') {
    if (!Number.isFinite(value)) return null;
    value = String(value);
    if (/e/i.test(value)) value = Number(value).toFixed(10);
  }
  const d = parseDecimal(value, opts);
  return d ? decimalToCents(d) : null;
}

// BigInt cents -> "1,234.56" (with a leading "-" when negative).
export function centsToString(cents, { grouping = true } = {}) {
  const negative = cents < 0n;
  const abs = negative ? -cents : cents;
  const whole = (abs / 100n).toString();
  const frac = (abs % 100n).toString().padStart(2, '0');
  const grouped = grouping ? whole.replace(/\B(?=(\d{3})+(?!\d))/g, ',') : whole;
  return `${negative ? '-' : ''}${grouped}.${frac}`;
}

// What the API expects for an amount: "1234.50".
export function centsToDecimalString(cents) {
  return centsToString(cents, { grouping: false });
}

// "KES 1,234.56". Backend amounts arrive as strings ("1234.5600"); null/blank shows as an em dash.
export function formatKES(value) {
  if (value === null || value === undefined || value === '') return '—';
  const cents = toCents(value);
  if (cents === null) return '—';
  return cents < 0n ? `KES -${centsToString(-cents)}` : `KES ${centsToString(cents)}`;
}

// One line, exactly as invoice_engine.compute_line. Returns { netCents, vatCents, totalCents } or { error }.
// Messages match the backend's so the screen and the 400 the server would send agree.
export function computeLine(line) {
  const description = String(line?.description ?? '').trim();
  if (!description) return { error: 'every line needs a description' };

  const qty = parseDecimal(line?.quantity === '' || line?.quantity === undefined ? '1' : line.quantity, { allowNegative: true });
  if (!qty) return { error: 'quantity must be a number' };
  if (qty.m <= 0n) return { error: 'quantity must be more than zero' };

  const unitPrice = toCents(line?.unit_price === '' || line?.unit_price === undefined ? '0' : line.unit_price);
  const discount = toCents(line?.discount === '' || line?.discount === undefined ? '0' : line.discount);
  if (unitPrice === null || discount === null) return { error: 'not a valid amount' };
  if (unitPrice < 0n || discount < 0n) return { error: 'unit price and discount cannot be negative' };

  const vatCode = line?.vat_code || 'standard';
  if (!(vatCode in VAT_RATE_PERCENT)) return { error: 'vat_code must be one of exempt, standard, zero_rated' };

  // gross = (qty x unit_price) quantized to cents: qty.m / 10^qty.s x unitPrice cents
  const grossCents = divHalfUp(qty.m * unitPrice, pow10(qty.s));
  if (discount > grossCents) return { error: 'a line discount cannot exceed the line amount' };
  const netCents = grossCents - discount;
  const vatCents = divHalfUp(netCents * VAT_RATE_PERCENT[vatCode], 100n);
  return { netCents, vatCents, totalCents: netCents + vatCents };
}

// Invoice totals, as compute_totals. Lines with problems are reported per index and left out of the sums.
export function computeTotals(lines) {
  const computed = (lines || []).map(computeLine);
  const errors = [];
  let subtotalCents = 0n;
  let vatCents = 0n;
  computed.forEach((c, i) => {
    if (c.error) {
      errors.push({ index: i, message: c.error });
      return;
    }
    subtotalCents += c.netCents;
    vatCents += c.vatCents;
  });
  if (!lines || lines.length === 0) errors.push({ index: null, message: 'an invoice needs at least one line' });
  if (lines && lines.length > MAX_LINES) errors.push({ index: null, message: `an invoice can have at most ${MAX_LINES} lines` });
  return { lines: computed, subtotalCents, vatCents, totalCents: subtotalCents + vatCents, errors };
}
