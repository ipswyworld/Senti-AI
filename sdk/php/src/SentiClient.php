<?php

declare(strict_types=1);

namespace Senti\Sdk;

/**
 * PHP client for the Senti v2 API.
 *
 * Transport: plain cURL (curl_init/curl_exec) rather than Guzzle, to keep this
 * SDK dependency-free for consumers who don't already have Guzzle in their
 * project. If your application already depends on Guzzle/PSR-18, feel free to
 * swap the transport in requestRaw() — the rest of the client is transport
 * agnostic.
 *
 * Return values: methods return plain associative arrays (mirroring the JSON
 * "data" envelope) rather than typed value objects, since PHP has no
 * lightweight dataclass equivalent without adding a dependency. The array
 * keys match the field names of the Python SDK's dataclasses exactly.
 */
class SentiClient
{
    public const DEFAULT_BASE_URL = 'https://api.senti.ai/v2';
    public const SDK_VERSION      = '2.0.0';

    private string $apiKey;
    private string $baseUrl;
    private int $timeout;

    public function __construct(string $apiKey, string $baseUrl = self::DEFAULT_BASE_URL, int $timeout = 30)
    {
        if ($apiKey === '') {
            throw new \InvalidArgumentException('api_key is required');
        }
        $this->apiKey  = $apiKey;
        $this->baseUrl = rtrim($baseUrl, '/');
        $this->timeout = $timeout;
    }

    /**
     * @return array<string, string>
     */
    private function headers(): array
    {
        return [
            'Authorization: Bearer ' . $this->apiKey,
            'Content-Type: application/json',
            'X-Senti-SDK: php/' . self::SDK_VERSION,
        ];
    }

    /**
     * @param array<string, mixed>|null $body
     * @return array<string, mixed>
     */
    private function request(string $method, string $path, ?array $body = null): array
    {
        $url = $this->baseUrl . $path;

        $ch = curl_init($url);
        if ($ch === false) {
            throw new SentiException(0, 'CURL_INIT_FAILED', 'Failed to initialize cURL handle');
        }

        $options = [
            CURLOPT_CUSTOMREQUEST  => $method,
            CURLOPT_HTTPHEADER     => $this->headers(),
            CURLOPT_RETURNTRANSFER => true,
            CURLOPT_TIMEOUT        => $this->timeout,
        ];

        if ($body !== null) {
            $options[CURLOPT_POSTFIELDS] = json_encode($body, JSON_THROW_ON_ERROR);
        }

        curl_setopt_array($ch, $options);

        $response = curl_exec($ch);
        if ($response === false) {
            $error = curl_error($ch);
            curl_close($ch);
            throw new SentiException(0, 'NETWORK_ERROR', $error);
        }

        $statusCode = (int) curl_getinfo($ch, CURLINFO_HTTP_CODE);
        curl_close($ch);

        $decoded = json_decode((string) $response, true);
        if (!is_array($decoded)) {
            $decoded = [];
        }

        if ($statusCode >= 400) {
            $code    = $decoded['code'] ?? 'API_ERROR';
            $message = $decoded['message'] ?? '';
            throw new SentiException($statusCode, (string) $code, (string) $message);
        }

        return $decoded['data'] ?? [];
    }

    /**
     * @param array<string, mixed> $body
     * @return array<string, mixed>
     */
    private function post(string $path, array $body): array
    {
        return $this->request('POST', $path, $body);
    }

    /**
     * @return array<string, mixed>
     */
    private function get(string $path): array
    {
        return $this->request('GET', $path);
    }

    // ------------------------------------------------------------------
    // Finance
    // ------------------------------------------------------------------

    /**
     * @return array{gross_salary: float, taxable_income: float, paye_tax: float, nssf: float,
     *               sha: float, housing_levy: float, net_salary: float, effective_rate: float,
     *               tax_band: string}
     */
    public function paye(float $grossSalary, string $period = 'monthly'): array
    {
        return $this->post('/financial/paye', [
            'gross_salary' => $grossSalary,
            'period'       => $period,
        ]);
    }

    /**
     * @return array{principal: float, monthly_rate: float, emi: float, total_payment: float,
     *               total_interest: float, schedule?: array<int, array<string, mixed>>}
     */
    public function emi(float $principal, float $annualRate, int $months, bool $includeSchedule = false): array
    {
        return $this->post('/financial/emi', [
            'principal'         => $principal,
            'annual_rate'       => $annualRate,
            'months'            => $months,
            'include_schedule'  => $includeSchedule,
        ]);
    }

    /**
     * @return array<string, mixed>
     */
    public function par(float $overdue, float $portfolio): array
    {
        return $this->post('/financial/par', [
            'overdue_amount'  => $overdue,
            'total_portfolio' => $portfolio,
        ]);
    }

    /**
     * @return array<string, mixed>
     */
    public function vat(float $amount, bool $inclusive = false): array
    {
        return $this->post('/financial/vat', [
            'amount'    => $amount,
            'inclusive' => $inclusive,
        ]);
    }

    /**
     * @return array<string, mixed>
     */
    public function tot(float $annualRevenue): array
    {
        return $this->post('/financial/tot', [
            'annual_revenue' => $annualRevenue,
        ]);
    }

    // ------------------------------------------------------------------
    // Currency
    // ------------------------------------------------------------------

    /**
     * @return array{from_ccy: string, to_ccy: string, amount: float, converted: float,
     *               rate: float, source: string}
     */
    public function convert(float $amount, string $fromCcy, string $toCcy): array
    {
        $d = $this->post('/currency/convert', [
            'amount'   => $amount,
            'from_ccy' => $fromCcy,
            'to_ccy'   => $toCcy,
        ]);

        return [
            'from_ccy'  => $d['from'] ?? null,
            'to_ccy'    => $d['to'] ?? null,
            'amount'    => $d['amount'] ?? null,
            'converted' => $d['converted'] ?? null,
            'rate'      => $d['rate'] ?? null,
            'source'    => $d['source'] ?? null,
        ];
    }

    /**
     * @return array<string, float>
     */
    public function rates(string $base = 'KES'): array
    {
        return $this->get('/currency/rates?base=' . rawurlencode($base));
    }

    // ------------------------------------------------------------------
    // AI
    // ------------------------------------------------------------------

    /**
     * @return array<string, mixed>
     */
    public function query(string $message, ?string $conversationId = null): array
    {
        return $this->post('/personal/process', [
            'query'           => $message,
            'conversation_id' => $conversationId,
        ]);
    }

    // ------------------------------------------------------------------
    // Payments
    // ------------------------------------------------------------------

    /**
     * @return array<string, mixed>
     */
    public function stkPush(string $phone, int $amount, string $accountRef, string $description = ''): array
    {
        return $this->post('/payments/stk_push', [
            'phone_number' => $phone,
            'amount'       => $amount,
            'account_ref'  => $accountRef,
            'description'  => $description,
        ]);
    }

    // ------------------------------------------------------------------
    // Webhooks
    // ------------------------------------------------------------------

    /**
     * Verify a Senti webhook signature.
     *
     * Signature header format: "t=<unix_ts>,v1=<hex_hmac_sha256>"
     * Tolerance: 300 seconds between now and the signed timestamp.
     */
    public static function verifyWebhook(string $payload, string $signature, string $secret): bool
    {
        $parts = [];
        foreach (explode(',', $signature) as $pair) {
            $kv = explode('=', $pair, 2);
            if (count($kv) === 2) {
                $parts[$kv[0]] = $kv[1];
            }
        }

        $ts       = $parts['t'] ?? null;
        $expected = $parts['v1'] ?? null;

        if ($ts === null || $expected === null) {
            return false;
        }

        if (abs(time() - (int) $ts) > 300) {
            return false;
        }

        $computed = hash_hmac('sha256', $ts . '.' . $payload, $secret);

        return hash_equals($computed, $expected);
    }

    /**
     * Convenience factory, mirroring create_client() in the Python/TS SDKs.
     */
    public static function create(string $apiKey, string $baseUrl = self::DEFAULT_BASE_URL, int $timeout = 30): self
    {
        return new self($apiKey, $baseUrl, $timeout);
    }
}
