package ai.senti.sdk;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;

import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.time.Duration;
import java.time.Instant;
import java.util.HashMap;
import java.util.Map;

/**
 * Official Java client for the Senti API.
 *
 * <pre>{@code
 * SentiClient client = SentiClient.builder()
 *     .apiKey("sk_live_...")
 *     .build();
 * PayeResult result = client.paye(150000, "monthly");
 * }</pre>
 */
public final class SentiClient {

    public static final String DEFAULT_BASE_URL = "https://api.senti.ai/v2";
    private static final String SDK_VERSION_HEADER = "java/2.0.0";

    private final String apiKey;
    private final String baseUrl;
    private final Duration timeout;
    private final HttpClient http;
    private final ObjectMapper mapper = new ObjectMapper();

    private SentiClient(Builder builder) {
        if (builder.apiKey == null || builder.apiKey.isEmpty()) {
            throw new IllegalArgumentException("apiKey is required");
        }
        this.apiKey = builder.apiKey;
        this.baseUrl = builder.baseUrl;
        this.timeout = builder.timeout;
        this.http = builder.httpClient != null
                ? builder.httpClient
                : HttpClient.newBuilder().connectTimeout(timeout).build();
    }

    public static Builder builder() {
        return new Builder();
    }

    public static final class Builder {
        private String apiKey;
        private String baseUrl = DEFAULT_BASE_URL;
        private Duration timeout = Duration.ofSeconds(30);
        private HttpClient httpClient;

        public Builder apiKey(String apiKey) {
            this.apiKey = apiKey;
            return this;
        }

        public Builder baseUrl(String baseUrl) {
            this.baseUrl = baseUrl;
            return this;
        }

        public Builder timeout(Duration timeout) {
            this.timeout = timeout;
            return this;
        }

        public Builder httpClient(HttpClient httpClient) {
            this.httpClient = httpClient;
            return this;
        }

        public SentiClient build() {
            return new SentiClient(this);
        }
    }

    // ---- Low-level request helpers ----

    private JsonNode post(String path, Map<String, Object> body) {
        return send("POST", path, body);
    }

    private JsonNode get(String path) {
        return send("GET", path, null);
    }

    private JsonNode send(String method, String path, Map<String, Object> body) {
        try {
            HttpRequest.Builder requestBuilder = HttpRequest.newBuilder()
                    .uri(URI.create(baseUrl + path))
                    .timeout(timeout)
                    .header("Authorization", "Bearer " + apiKey)
                    .header("Content-Type", "application/json")
                    .header("X-Senti-SDK", SDK_VERSION_HEADER);

            if (body != null) {
                String json = mapper.writeValueAsString(body);
                requestBuilder.method(method, HttpRequest.BodyPublishers.ofString(json, StandardCharsets.UTF_8));
            } else {
                requestBuilder.method(method, HttpRequest.BodyPublishers.noBody());
            }

            HttpResponse<String> response = http.send(requestBuilder.build(), HttpResponse.BodyHandlers.ofString());
            JsonNode root = mapper.readTree(response.body());

            if (response.statusCode() >= 400) {
                String code = root.has("code") ? root.get("code").asText() : "API_ERROR";
                String message = root.has("message") ? root.get("message").asText() : "";
                throw new SentiException(response.statusCode(), code, message);
            }

            return root.get("data");
        } catch (SentiException e) {
            throw e;
        } catch (Exception e) {
            throw new SentiException(0, "TRANSPORT_ERROR", e.getMessage());
        }
    }

    // ---- Finance ----

    public PayeResult paye(double grossSalary, String period) {
        Map<String, Object> body = new HashMap<>();
        body.put("gross_salary", grossSalary);
        body.put("period", period);
        return convertTo(post("/financial/paye", body), PayeResult.class);
    }

    public PayeResult paye(double grossSalary) {
        return paye(grossSalary, "monthly");
    }

    public EmiResult emi(double principal, double annualRate, int months, boolean includeSchedule) {
        Map<String, Object> body = new HashMap<>();
        body.put("principal", principal);
        body.put("annual_rate", annualRate);
        body.put("months", months);
        body.put("include_schedule", includeSchedule);
        return convertTo(post("/financial/emi", body), EmiResult.class);
    }

    public EmiResult emi(double principal, double annualRate, int months) {
        return emi(principal, annualRate, months, false);
    }

    public JsonNode par(double overdueAmount, double totalPortfolio) {
        Map<String, Object> body = new HashMap<>();
        body.put("overdue_amount", overdueAmount);
        body.put("total_portfolio", totalPortfolio);
        return post("/financial/par", body);
    }

    public JsonNode vat(double amount, boolean inclusive) {
        Map<String, Object> body = new HashMap<>();
        body.put("amount", amount);
        body.put("inclusive", inclusive);
        return post("/financial/vat", body);
    }

    public JsonNode vat(double amount) {
        return vat(amount, false);
    }

    public JsonNode tot(double annualRevenue) {
        Map<String, Object> body = new HashMap<>();
        body.put("annual_revenue", annualRevenue);
        return post("/financial/tot", body);
    }

    // ---- Currency ----

    public CurrencyResult convert(double amount, String fromCcy, String toCcy) {
        Map<String, Object> body = new HashMap<>();
        body.put("amount", amount);
        body.put("from_ccy", fromCcy);
        body.put("to_ccy", toCcy);
        return convertTo(post("/currency/convert", body), CurrencyResult.class);
    }

    public JsonNode rates(String base) {
        return get("/currency/rates?base=" + base);
    }

    public JsonNode rates() {
        return rates("KES");
    }

    // ---- AI ----

    public JsonNode query(String message, String conversationId) {
        Map<String, Object> body = new HashMap<>();
        body.put("query", message);
        body.put("conversation_id", conversationId);
        return post("/personal/process", body);
    }

    public JsonNode query(String message) {
        return query(message, null);
    }

    // ---- Payments ----

    public JsonNode stkPush(String phone, int amount, String accountRef, String description) {
        Map<String, Object> body = new HashMap<>();
        body.put("phone_number", phone);
        body.put("amount", amount);
        body.put("account_ref", accountRef);
        body.put("description", description);
        return post("/payments/stk_push", body);
    }

    public JsonNode stkPush(String phone, int amount, String accountRef) {
        return stkPush(phone, amount, accountRef, "");
    }

    // ---- Webhooks ----

    /**
     * Verifies an inbound webhook signature using HMAC-SHA256 with a 300 second
     * timestamp tolerance window, matching the reference Python/TypeScript SDKs.
     */
    public static boolean verifyWebhook(String payload, String signature, String secret) {
        Map<String, String> parts = new HashMap<>();
        for (String segment : signature.split(",")) {
            int idx = segment.indexOf('=');
            if (idx <= 0) {
                continue;
            }
            parts.put(segment.substring(0, idx), segment.substring(idx + 1));
        }

        String ts = parts.get("t");
        String expected = parts.get("v1");
        if (ts == null || expected == null) {
            return false;
        }

        long tsValue;
        try {
            tsValue = Long.parseLong(ts);
        } catch (NumberFormatException e) {
            return false;
        }

        long now = Instant.now().getEpochSecond();
        if (Math.abs(now - tsValue) > 300) {
            return false;
        }

        try {
            String signedPayload = ts + "." + payload;
            Mac mac = Mac.getInstance("HmacSHA256");
            mac.init(new SecretKeySpec(secret.getBytes(StandardCharsets.UTF_8), "HmacSHA256"));
            byte[] hash = mac.doFinal(signedPayload.getBytes(StandardCharsets.UTF_8));
            String computed = toHex(hash);
            return constantTimeEquals(computed, expected);
        } catch (Exception e) {
            return false;
        }
    }

    private static String toHex(byte[] bytes) {
        StringBuilder sb = new StringBuilder(bytes.length * 2);
        for (byte b : bytes) {
            sb.append(String.format("%02x", b));
        }
        return sb.toString();
    }

    private static boolean constantTimeEquals(String a, String b) {
        return MessageDigest.isEqual(
                a.getBytes(StandardCharsets.UTF_8),
                b.getBytes(StandardCharsets.UTF_8)
        );
    }

    // ---- Helpers ----

    private <T> T convertTo(JsonNode node, Class<T> type) {
        return mapper.convertValue(node, type);
    }
}
