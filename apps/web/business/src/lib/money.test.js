import { describe, expect, it } from 'vitest';
import { centsToDecimalString, computeLine, computeTotals, formatKES, parseDecimal, toCents } from './money.js';

// Expected values were produced by models/senti_ml/business/invoice_engine.py's compute_line / compute_totals
// (Python Decimal, ROUND_HALF_UP) for the same inputs, so the screen and the server agree to the cent.
const ENGINE_CASES = [
  { line: { description: 'a', quantity: '3', unit_price: '1000', discount: '0' }, net: '3000.00', vat: '480.00', total: '3480.00' },
  { line: { description: 'b', quantity: '1.5', unit_price: '333.33', discount: '10' }, net: '490.00', vat: '78.40', total: '568.40' },
  { line: { description: 'c', quantity: '2.333', unit_price: '0.15' }, net: '0.35', vat: '0.06', total: '0.41' },
  { line: { description: 'd', quantity: '1', unit_price: '10.005' }, net: '10.01', vat: '1.60', total: '11.61' },
  { line: { description: 'e', quantity: '7', unit_price: '1234.56', discount: '0.5', vat_code: 'zero_rated' }, net: '8641.42', vat: '0.00', total: '8641.42' },
  { line: { description: 'f', quantity: '0.125', unit_price: '99.99', vat_code: 'exempt' }, net: '12.50', vat: '0.00', total: '12.50' },
  { line: { description: 'g', quantity: '12', unit_price: '19.99', discount: '3.33' }, net: '236.55', vat: '37.85', total: '274.40' },
];

describe('computeLine matches invoice_engine.compute_line', () => {
  it.each(ENGINE_CASES)('line $line.description', ({ line, net, vat, total }) => {
    const c = computeLine(line);
    expect(c.error).toBeUndefined();
    expect(centsToDecimalString(c.netCents)).toBe(net);
    expect(centsToDecimalString(c.vatCents)).toBe(vat);
    expect(centsToDecimalString(c.totalCents)).toBe(total);
  });

  it('VAT is 16% of the discounted net, not of the gross', () => {
    const c = computeLine({ description: 'x', quantity: '1', unit_price: '1000', discount: '100' });
    expect(centsToDecimalString(c.vatCents)).toBe('144.00');
  });

  it('defaults quantity to 1 and VAT code to standard like the engine', () => {
    const c = computeLine({ description: 'x', unit_price: '50' });
    expect(centsToDecimalString(c.totalCents)).toBe('58.00');
  });

  it.each([
    [{ description: ' ', unit_price: '1' }, 'every line needs a description'],
    [{ description: 'x', quantity: 'abc', unit_price: '1' }, 'quantity must be a number'],
    [{ description: 'x', quantity: '0', unit_price: '1' }, 'quantity must be more than zero'],
    [{ description: 'x', quantity: '-1', unit_price: '1' }, 'quantity must be more than zero'],
    [{ description: 'x', unit_price: '-5' }, 'unit price and discount cannot be negative'],
    [{ description: 'x', unit_price: '10', discount: '11' }, 'a line discount cannot exceed the line amount'],
    [{ description: 'x', unit_price: '10', vat_code: 'reduced' }, 'vat_code must be one of exempt, standard, zero_rated'],
  ])('refuses %j with the engine message', (line, message) => {
    expect(computeLine(line).error).toBe(message);
  });
});

describe('computeTotals matches invoice_engine.compute_totals', () => {
  it('sums net and VAT across lines', () => {
    const t = computeTotals(ENGINE_CASES.map((c) => c.line));
    expect(t.errors).toEqual([]);
    expect(centsToDecimalString(t.subtotalCents)).toBe('12390.83');
    expect(centsToDecimalString(t.vatCents)).toBe('597.91');
    expect(centsToDecimalString(t.totalCents)).toBe('12988.74');
  });

  it('reports bad lines by index and needs at least one line', () => {
    const t = computeTotals([{ description: 'ok', unit_price: '100' }, { description: '', unit_price: '5' }]);
    expect(t.errors).toEqual([{ index: 1, message: 'every line needs a description' }]);
    expect(centsToDecimalString(t.totalCents)).toBe('116.00');
    expect(computeTotals([]).errors).toEqual([{ index: null, message: 'an invoice needs at least one line' }]);
  });
});

describe('money formatting', () => {
  it.each([
    ['1234.56', 'KES 1,234.56'],
    ['1234.5', 'KES 1,234.50'],
    ['0', 'KES 0.00'],
    [1234567.891, 'KES 1,234,567.89'],
    ['-50.005', 'KES -50.01'],
    [null, '—'],
    ['not money', '—'],
  ])('formatKES(%j) = %s', (value, out) => {
    expect(formatKES(value)).toBe(out);
  });

  it('formats BigInt cents from the totals calculation', () => {
    expect(formatKES(123456n)).toBe('KES 1,234.56');
  });

  it('parses only plain decimals', () => {
    expect(parseDecimal('12.50')).toEqual({ m: 1250n, s: 2 });
    expect(parseDecimal('.5')).toEqual({ m: 5n, s: 1 });
    expect(parseDecimal('1e3')).toBeNull();
    expect(parseDecimal('-1')).toBeNull();
    expect(parseDecimal('-1', { allowNegative: true })).toEqual({ m: -1n, s: 0 });
    expect(toCents('0.125')).toBe(13n);
  });
});
