using System.Collections.Generic;
using System.Text.Json.Serialization;

namespace Senti
{
    /// <summary>
    /// Result of a PAYE (Pay As You Earn) tax calculation.
    /// </summary>
    public class PayeResult
    {
        [JsonPropertyName("gross_salary")]
        public double GrossSalary { get; set; }

        [JsonPropertyName("taxable_income")]
        public double TaxableIncome { get; set; }

        [JsonPropertyName("paye_tax")]
        public double PayeTax { get; set; }

        [JsonPropertyName("nssf")]
        public double Nssf { get; set; }

        [JsonPropertyName("sha")]
        public double Sha { get; set; }

        [JsonPropertyName("housing_levy")]
        public double HousingLevy { get; set; }

        [JsonPropertyName("net_salary")]
        public double NetSalary { get; set; }

        [JsonPropertyName("effective_rate")]
        public double EffectiveRate { get; set; }

        [JsonPropertyName("tax_band")]
        public string TaxBand { get; set; } = string.Empty;
    }

    /// <summary>
    /// A single row in an EMI amortization schedule.
    /// </summary>
    public class EmiScheduleEntry
    {
        [JsonPropertyName("month")]
        public int Month { get; set; }

        [JsonPropertyName("emi")]
        public double Emi { get; set; }

        [JsonPropertyName("principal")]
        public double Principal { get; set; }

        [JsonPropertyName("interest")]
        public double Interest { get; set; }

        [JsonPropertyName("balance")]
        public double Balance { get; set; }
    }

    /// <summary>
    /// Result of an EMI (Equated Monthly Installment) loan calculation.
    /// </summary>
    public class EmiResult
    {
        [JsonPropertyName("principal")]
        public double Principal { get; set; }

        [JsonPropertyName("monthly_rate")]
        public double MonthlyRate { get; set; }

        [JsonPropertyName("emi")]
        public double Emi { get; set; }

        [JsonPropertyName("total_payment")]
        public double TotalPayment { get; set; }

        [JsonPropertyName("total_interest")]
        public double TotalInterest { get; set; }

        [JsonPropertyName("schedule")]
        public List<EmiScheduleEntry>? Schedule { get; set; }
    }

    /// <summary>
    /// Result of a currency conversion.
    /// </summary>
    public class CurrencyResult
    {
        [JsonPropertyName("from")]
        public string FromCcy { get; set; } = string.Empty;

        [JsonPropertyName("to")]
        public string ToCcy { get; set; } = string.Empty;

        [JsonPropertyName("amount")]
        public double Amount { get; set; }

        [JsonPropertyName("converted")]
        public double Converted { get; set; }

        [JsonPropertyName("rate")]
        public double Rate { get; set; }

        [JsonPropertyName("source")]
        public string Source { get; set; } = string.Empty;
    }

    /// <summary>
    /// Generic envelope used to unwrap the top-level "data" field of API responses.
    /// </summary>
    internal class ApiEnvelope<T>
    {
        [JsonPropertyName("data")]
        public T? Data { get; set; }
    }

    /// <summary>
    /// Shape of an API error response body.
    /// </summary>
    internal class ApiErrorBody
    {
        [JsonPropertyName("code")]
        public string? Code { get; set; }

        [JsonPropertyName("message")]
        public string? Message { get; set; }
    }
}
