package ai.senti.sdk;

import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Result of a currency conversion.
 */
public record CurrencyResult(
        @JsonProperty("from") String fromCcy,
        @JsonProperty("to") String toCcy,
        @JsonProperty("amount") double amount,
        @JsonProperty("converted") double converted,
        @JsonProperty("rate") double rate,
        @JsonProperty("source") String source
) {
}
