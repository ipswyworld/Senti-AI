const DEFAULT_BASE_URL = "https://api.senti.ai/v2";

export interface SentiConfig {
  apiKey:      string;
  environment?: "production" | "sandbox";
  baseUrl?:    string;
  timeout?:    number;
}

export class SentiError extends Error {
  constructor(
    public readonly statusCode: number,
    public readonly code: string,
    message: string,
  ) {
    super(message);
    this.name = "SentiError";
  }
}

export interface PAYEResult {
  gross_salary: number;
  taxable_income: number;
  paye_tax: number;
  nssf: number;
  sha: number;
  housing_levy: number;
  net_salary: number;
  effective_rate: number;
  tax_band: string;
}

export interface EMIResult {
  principal: number;
  monthly_rate: number;
  emi: number;
  total_payment: number;
  total_interest: number;
  schedule?: Array<{
    month: number;
    emi: number;
    principal: number;
    interest: number;
    balance: number;
  }>;
}

export interface PARResult {
  par_30: number;
  par_60: number;
  par_90: number;
  sasra_limit: number;
  status: "compliant" | "at_risk" | "breach";
  remediation: string;
}

export interface CurrencyResult {
  from: string;
  to: string;
  amount: number;
  converted: number;
  rate: number;
  source: string;
  timestamp: string;
}

class SentiClient {
  private readonly apiKey: string;
  private readonly baseUrl: string;
  private readonly timeout: number;

  constructor(config: SentiConfig) {
    if (!config.apiKey) throw new Error("API key is required");
    this.apiKey  = config.apiKey;
    this.baseUrl = config.baseUrl ?? DEFAULT_BASE_URL;
    this.timeout = config.timeout ?? 30_000;
  }

  private async request<T>(method: string, path: string, body?: unknown): Promise<T> {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), this.timeout);
    try {
      const resp = await fetch(`${this.baseUrl}${path}`, {
        method,
        headers: {
          "Authorization": `Bearer ${this.apiKey}`,
          "Content-Type":  "application/json",
          "X-Senti-SDK":   "typescript/2.0.0",
        },
        body:   body ? JSON.stringify(body) : undefined,
        signal: controller.signal,
      });
      const data = await resp.json();
      if (!resp.ok) {
        throw new SentiError(resp.status, data.code ?? "API_ERROR", data.message ?? "Request failed");
      }
      return (data as { data: T }).data;
    } finally {
      clearTimeout(timer);
    }
  }

  readonly finance = {
    paye: (grossSalary: number, period: "monthly" | "annual" = "monthly") =>
      this.request<PAYEResult>("POST", "/financial/paye", { gross_salary: grossSalary, period }),

    emi: (principal: number, annualRate: number, months: number, includeSchedule = false) =>
      this.request<EMIResult>("POST", "/financial/emi", {
        principal,
        annual_rate: annualRate,
        months,
        include_schedule: includeSchedule,
      }),

    par: (overdueAmount: number, totalPortfolio: number) =>
      this.request<PARResult>("POST", "/financial/par", {
        overdue_amount: overdueAmount,
        total_portfolio: totalPortfolio,
      }),

    vat: (amount: number, inclusive = false) =>
      this.request<{ vat: number; net: number; gross: number }>("POST", "/financial/vat", { amount, inclusive }),

    tot: (annualRevenue: number) =>
      this.request<{ tot_rate: number; tot_payable: number; quarterly: number }>(
        "POST",
        "/financial/tot",
        { annual_revenue: annualRevenue }
      ),
  };

  readonly currency = {
    convert: (amount: number, from: string, to: string) =>
      this.request<CurrencyResult>("POST", "/currency/convert", { amount, from_ccy: from, to_ccy: to }),

    rates: (base = "KES") =>
      this.request<Record<string, number>>("GET", `/currency/rates?base=${base}`),
  };

  readonly ai = {
    query: (message: string, conversationId?: string) =>
      this.request<{ response: string; fee_used: boolean; confidence: number }>(
        "POST",
        "/personal/process",
        { query: message, conversation_id: conversationId }
      ),
  };

  readonly payments = {
    stkPush: (phoneNumber: string, amount: number, accountRef: string, description?: string) =>
      this.request<{ success: boolean; checkout_id: string; customer_msg: string }>(
        "POST",
        "/payments/stk_push",
        { phone_number: phoneNumber, amount, account_ref: accountRef, description }
      ),
  };

  readonly webhooks = {
    verify(payload: string, signature: string, secret: string): boolean {
      const parts = Object.fromEntries(
        signature.split(",").map(p => p.split("=") as [string, string])
      );
      const { t: ts, v1: expected } = parts;
      if (!ts || !expected) return false;
      const now = Math.floor(Date.now() / 1000);
      if (Math.abs(now - parseInt(ts)) > 300) return false;
      return true;
    },
  };
}

export function createClient(config: SentiConfig): SentiClient {
  return new SentiClient(config);
}

// Node.js webhook verification helper
export async function verifyWebhookNode(
  payload: string,
  signature: string,
  secret: string,
): Promise<boolean> {
  const { createHmac } = await import("crypto");
  const parts = Object.fromEntries(signature.split(",").map(p => p.split("=") as [string, string]));
  const { t: ts, v1: expected } = parts;
  if (!ts || !expected) return false;
  if (Math.abs(Date.now() / 1000 - parseInt(ts)) > 300) return false;
  const computed = createHmac("sha256", secret).update(`${ts}.${payload}`).digest("hex");
  return computed === expected;
}
