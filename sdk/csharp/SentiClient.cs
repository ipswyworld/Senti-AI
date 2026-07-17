using System;
using System.Collections.Generic;
using System.Net.Http;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Threading.Tasks;

namespace Senti
{
    /// <summary>
    /// Official C# client for the Senti API.
    /// </summary>
    public class SentiClient
    {
        public const string DefaultBaseUrl = "https://api.senti.ai/v2";

        private readonly string _apiKey;
        private readonly string _baseUrl;
        private readonly HttpClient _http;

        private static readonly JsonSerializerOptions JsonOptions = new()
        {
            PropertyNameCaseInsensitive = true,
        };

        public SentiClient(string apiKey, string baseUrl = DefaultBaseUrl, int timeoutSeconds = 30, HttpClient? httpClient = null)
        {
            if (string.IsNullOrEmpty(apiKey))
            {
                throw new ArgumentException("apiKey is required", nameof(apiKey));
            }

            _apiKey = apiKey;
            _baseUrl = baseUrl;
            _http = httpClient ?? new HttpClient();
            _http.Timeout = TimeSpan.FromSeconds(timeoutSeconds);
        }

        private HttpRequestMessage BuildRequest(HttpMethod method, string path, object? body)
        {
            var request = new HttpRequestMessage(method, $"{_baseUrl}{path}");
            request.Headers.Add("Authorization", $"Bearer {_apiKey}");
            request.Headers.Add("X-Senti-SDK", "csharp/2.0.0");

            if (body != null)
            {
                var json = JsonSerializer.Serialize(body, body.GetType(), JsonOptions);
                request.Content = new StringContent(json, Encoding.UTF8, "application/json");
            }

            return request;
        }

        private async Task<JsonElement> SendAsync(HttpMethod method, string path, object? body)
        {
            using var request = BuildRequest(method, path, body);
            using var response = await _http.SendAsync(request).ConfigureAwait(false);
            var text = await response.Content.ReadAsStringAsync().ConfigureAwait(false);

            using var doc = JsonDocument.Parse(text);
            var root = doc.RootElement.Clone();

            if (!response.IsSuccessStatusCode)
            {
                string code = "API_ERROR";
                string message = string.Empty;
                if (root.TryGetProperty("code", out var codeEl))
                {
                    code = codeEl.GetString() ?? code;
                }
                if (root.TryGetProperty("message", out var msgEl))
                {
                    message = msgEl.GetString() ?? message;
                }
                throw new SentiException((int)response.StatusCode, code, message);
            }

            return root.GetProperty("data").Clone();
        }

        private async Task<T> PostAsync<T>(string path, object body)
        {
            var data = await SendAsync(HttpMethod.Post, path, body).ConfigureAwait(false);
            return data.Deserialize<T>(JsonOptions)!;
        }

        private async Task<Dictionary<string, object?>> PostDictAsync(string path, object body)
        {
            var data = await SendAsync(HttpMethod.Post, path, body).ConfigureAwait(false);
            return ToDictionary(data);
        }

        private async Task<Dictionary<string, object?>> GetDictAsync(string path)
        {
            var data = await SendAsync(HttpMethod.Get, path, null).ConfigureAwait(false);
            return ToDictionary(data);
        }

        private static Dictionary<string, object?> ToDictionary(JsonElement element)
        {
            var result = new Dictionary<string, object?>();
            foreach (var property in element.EnumerateObject())
            {
                result[property.Name] = ToValue(property.Value);
            }
            return result;
        }

        private static object? ToValue(JsonElement element)
        {
            switch (element.ValueKind)
            {
                case JsonValueKind.Object:
                    return ToDictionary(element);
                case JsonValueKind.Array:
                    var list = new List<object?>();
                    foreach (var item in element.EnumerateArray())
                    {
                        list.Add(ToValue(item));
                    }
                    return list;
                case JsonValueKind.String:
                    return element.GetString();
                case JsonValueKind.Number:
                    return element.GetDouble();
                case JsonValueKind.True:
                    return true;
                case JsonValueKind.False:
                    return false;
                default:
                    return null;
            }
        }

        // ---- Finance ----

        public Task<PayeResult> Paye(double grossSalary, string period = "monthly")
        {
            return PostAsync<PayeResult>("/financial/paye", new
            {
                gross_salary = grossSalary,
                period,
            });
        }

        public Task<EmiResult> Emi(double principal, double annualRate, int months, bool includeSchedule = false)
        {
            return PostAsync<EmiResult>("/financial/emi", new
            {
                principal,
                annual_rate = annualRate,
                months,
                include_schedule = includeSchedule,
            });
        }

        public Task<Dictionary<string, object?>> Par(double overdueAmount, double totalPortfolio)
        {
            return PostDictAsync("/financial/par", new
            {
                overdue_amount = overdueAmount,
                total_portfolio = totalPortfolio,
            });
        }

        public Task<Dictionary<string, object?>> Vat(double amount, bool inclusive = false)
        {
            return PostDictAsync("/financial/vat", new
            {
                amount,
                inclusive,
            });
        }

        public Task<Dictionary<string, object?>> Tot(double annualRevenue)
        {
            return PostDictAsync("/financial/tot", new
            {
                annual_revenue = annualRevenue,
            });
        }

        // ---- Currency ----

        public async Task<CurrencyResult> Convert(double amount, string fromCcy, string toCcy)
        {
            var data = await SendAsync(HttpMethod.Post, "/currency/convert", new
            {
                amount,
                from_ccy = fromCcy,
                to_ccy = toCcy,
            }).ConfigureAwait(false);

            return new CurrencyResult
            {
                FromCcy = data.GetProperty("from").GetString() ?? string.Empty,
                ToCcy = data.GetProperty("to").GetString() ?? string.Empty,
                Amount = data.GetProperty("amount").GetDouble(),
                Converted = data.GetProperty("converted").GetDouble(),
                Rate = data.GetProperty("rate").GetDouble(),
                Source = data.GetProperty("source").GetString() ?? string.Empty,
            };
        }

        public Task<Dictionary<string, object?>> Rates(string baseCurrency = "KES")
        {
            return GetDictAsync($"/currency/rates?base={baseCurrency}");
        }

        // ---- AI ----

        public Task<Dictionary<string, object?>> Query(string message, string? conversationId = null)
        {
            return PostDictAsync("/personal/process", new
            {
                query = message,
                conversation_id = conversationId,
            });
        }

        // ---- Payments ----

        public Task<Dictionary<string, object?>> StkPush(string phone, int amount, string accountRef, string description = "")
        {
            return PostDictAsync("/payments/stk_push", new
            {
                phone_number = phone,
                amount,
                account_ref = accountRef,
                description,
            });
        }

        // ---- Webhooks ----

        /// <summary>
        /// Verifies an inbound webhook signature using HMAC-SHA256 with a 300 second
        /// timestamp tolerance window, matching the reference Python/TypeScript SDKs.
        /// </summary>
        public static bool VerifyWebhook(string payload, string signature, string secret)
        {
            var parts = new Dictionary<string, string>();
            foreach (var segment in signature.Split(','))
            {
                var idx = segment.IndexOf('=');
                if (idx <= 0)
                {
                    continue;
                }
                var key = segment.Substring(0, idx);
                var value = segment.Substring(idx + 1);
                parts[key] = value;
            }

            if (!parts.TryGetValue("t", out var ts) || !parts.TryGetValue("v1", out var expected))
            {
                return false;
            }

            if (!long.TryParse(ts, out var tsValue))
            {
                return false;
            }

            var now = DateTimeOffset.UtcNow.ToUnixTimeSeconds();
            if (Math.Abs(now - tsValue) > 300)
            {
                return false;
            }

            var signedPayload = $"{ts}.{payload}";
            using var hmac = new HMACSHA256(Encoding.UTF8.GetBytes(secret));
            var hash = hmac.ComputeHash(Encoding.UTF8.GetBytes(signedPayload));
            var computed = System.Convert.ToHexString(hash).ToLowerInvariant();

            return FixedTimeEquals(computed, expected);
        }

        private static bool FixedTimeEquals(string a, string b)
        {
            var aBytes = Encoding.UTF8.GetBytes(a);
            var bBytes = Encoding.UTF8.GetBytes(b);
            if (aBytes.Length != bBytes.Length)
            {
                // Still perform a comparison to avoid trivially leaking length via timing
                // relative to a fixed-size buffer, then return false.
                CryptographicOperations.FixedTimeEquals(aBytes, aBytes);
                return false;
            }
            return CryptographicOperations.FixedTimeEquals(aBytes, bBytes);
        }

        /// <summary>
        /// Convenience factory matching the other language SDKs' create_client helper.
        /// </summary>
        public static SentiClient CreateClient(string apiKey, string baseUrl = DefaultBaseUrl, int timeoutSeconds = 30)
        {
            return new SentiClient(apiKey, baseUrl, timeoutSeconds);
        }
    }
}
