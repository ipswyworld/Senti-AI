package ai.senti.sdk;

import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * A single row in an EMI amortization schedule.
 */
public record EmiScheduleEntry(
        @JsonProperty("month") int month,
        @JsonProperty("emi") double emi,
        @JsonProperty("principal") double principal,
        @JsonProperty("interest") double interest,
        @JsonProperty("balance") double balance
) {
}
