package ai.senti.sdk;

import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Result of a PAYE (Pay As You Earn) tax calculation.
 */
public record PayeResult(
        @JsonProperty("gross_salary") double grossSalary,
        @JsonProperty("taxable_income") double taxableIncome,
        @JsonProperty("paye_tax") double payeTax,
        @JsonProperty("nssf") double nssf,
        @JsonProperty("sha") double sha,
        @JsonProperty("housing_levy") double housingLevy,
        @JsonProperty("net_salary") double netSalary,
        @JsonProperty("effective_rate") double effectiveRate,
        @JsonProperty("tax_band") String taxBand
) {
}
