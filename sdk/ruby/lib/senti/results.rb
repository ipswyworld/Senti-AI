# frozen_string_literal: true

module Senti
  # Result of SentiClient#paye
  PAYEResult = Struct.new(
    :gross_salary,
    :taxable_income,
    :paye_tax,
    :nssf,
    :sha,
    :housing_levy,
    :net_salary,
    :effective_rate,
    :tax_band,
    keyword_init: true
  )

  # Result of SentiClient#emi
  EMIResult = Struct.new(
    :principal,
    :monthly_rate,
    :emi,
    :total_payment,
    :total_interest,
    :schedule,
    keyword_init: true
  )

  # Result of SentiClient#convert
  CurrencyResult = Struct.new(
    :from_ccy,
    :to_ccy,
    :amount,
    :converted,
    :rate,
    :source,
    keyword_init: true
  )
end
