package ai.senti.sdk;

import com.fasterxml.jackson.annotation.JsonProperty;

import java.util.List;

/**
 * Result of an EMI (Equated Monthly Installment) loan calculation.
 */
public record EmiResult(
        @JsonProperty("principal") double principal,
        @JsonProperty("monthly_rate") double monthlyRate,
        @JsonProperty("emi") double emi,
        @JsonProperty("total_payment") double totalPayment,
        @JsonProperty("total_interest") double totalInterest,
        @JsonProperty("schedule") List<EmiScheduleEntry> schedule
) {
}
