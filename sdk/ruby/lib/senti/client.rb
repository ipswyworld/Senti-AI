# frozen_string_literal: true

require "net/http"
require "uri"
require "json"
require "openssl"
require "time"

require_relative "error"
require_relative "results"

module Senti
  DEFAULT_BASE_URL = "https://api.senti.ai/v2"
  SDK_VERSION = "2.0.0"

  # Ruby client for the Senti v2 API.
  #
  # Transport: Net::HTTP (stdlib) rather than an external gem such as
  # httparty/faraday, to keep this SDK dependency-free.
  class Client
    def initialize(api_key:, base_url: DEFAULT_BASE_URL, timeout: 30)
      raise ArgumentError, "api_key is required" if api_key.nil? || api_key.empty?

      @api_key = api_key
      @base_url = base_url
      @timeout = timeout
    end

    # ------------------------------------------------------------------
    # Finance
    # ------------------------------------------------------------------

    def paye(gross_salary, period: "monthly")
      d = post("/financial/paye", gross_salary: gross_salary, period: period)
      PAYEResult.new(
        gross_salary: d["gross_salary"],
        taxable_income: d["taxable_income"],
        paye_tax: d["paye_tax"],
        nssf: d["nssf"],
        sha: d["sha"],
        housing_levy: d["housing_levy"],
        net_salary: d["net_salary"],
        effective_rate: d["effective_rate"],
        tax_band: d["tax_band"]
      )
    end

    def emi(principal, annual_rate, months, include_schedule: false)
      d = post(
        "/financial/emi",
        principal: principal,
        annual_rate: annual_rate,
        months: months,
        include_schedule: include_schedule
      )
      EMIResult.new(
        principal: d["principal"],
        monthly_rate: d["monthly_rate"],
        emi: d["emi"],
        total_payment: d["total_payment"],
        total_interest: d["total_interest"],
        schedule: d["schedule"]
      )
    end

    def par(overdue, portfolio)
      post("/financial/par", overdue_amount: overdue, total_portfolio: portfolio)
    end

    def vat(amount, inclusive: false)
      post("/financial/vat", amount: amount, inclusive: inclusive)
    end

    def tot(annual_revenue)
      post("/financial/tot", annual_revenue: annual_revenue)
    end

    # ------------------------------------------------------------------
    # Currency
    # ------------------------------------------------------------------

    def convert(amount, from_ccy, to_ccy)
      d = post("/currency/convert", amount: amount, from_ccy: from_ccy, to_ccy: to_ccy)
      CurrencyResult.new(
        from_ccy: d["from"],
        to_ccy: d["to"],
        amount: d["amount"],
        converted: d["converted"],
        rate: d["rate"],
        source: d["source"]
      )
    end

    def rates(base: "KES")
      get("/currency/rates?base=#{URI.encode_www_form_component(base)}")
    end

    # ------------------------------------------------------------------
    # AI
    # ------------------------------------------------------------------

    def query(message, conversation_id: nil)
      post("/personal/process", query: message, conversation_id: conversation_id)
    end

    # ------------------------------------------------------------------
    # Payments
    # ------------------------------------------------------------------

    def stk_push(phone, amount, account_ref, description: "")
      post(
        "/payments/stk_push",
        phone_number: phone,
        amount: amount,
        account_ref: account_ref,
        description: description
      )
    end

    # ------------------------------------------------------------------
    # Webhooks
    # ------------------------------------------------------------------

    # Verify a Senti webhook signature.
    #
    # Signature header format: "t=<unix_ts>,v1=<hex_hmac_sha256>"
    # Tolerance: 300 seconds between now and the signed timestamp.
    def self.verify_webhook(payload, signature, secret)
      parts = signature.split(",").each_with_object({}) do |pair, memo|
        k, v = pair.split("=", 2)
        memo[k] = v if k && v
      end

      ts = parts["t"]
      expected = parts["v1"]
      return false unless ts && expected

      return false if (Time.now.to_i - ts.to_i).abs > 300

      computed = OpenSSL::HMAC.hexdigest("SHA256", secret, "#{ts}.#{payload}")

      secure_compare(computed, expected)
    end

    # Constant-time string comparison (avoids timing attacks), hand-rolled
    # so we don't need to depend on Rack for Rack::Utils.secure_compare.
    def self.secure_compare(a, b)
      return false unless a.bytesize == b.bytesize

      l = a.unpack("C*")
      res = 0
      b.each_byte { |byte| res |= byte ^ l.shift }
      res.zero?
    end
    private_class_method :secure_compare

    private

    def headers
      {
        "Authorization" => "Bearer #{@api_key}",
        "Content-Type" => "application/json",
        "X-Senti-SDK" => "ruby/#{SDK_VERSION}"
      }
    end

    def post(path, body)
      request(Net::HTTP::Post, path, body)
    end

    def get(path)
      request(Net::HTTP::Get, path, nil)
    end

    def request(http_method_class, path, body)
      uri = URI.parse("#{@base_url}#{path}")

      http = Net::HTTP.new(uri.host, uri.port)
      http.use_ssl = uri.scheme == "https"
      http.open_timeout = @timeout
      http.read_timeout = @timeout

      req = http_method_class.new(uri)
      headers.each { |k, v| req[k] = v }
      req.body = JSON.generate(body) if body

      response = http.request(req)
      parsed = begin
        JSON.parse(response.body.to_s)
      rescue JSON::ParserError
        {}
      end

      if response.code.to_i >= 400
        raise Senti::Error.new(
          response.code.to_i,
          parsed["code"] || "API_ERROR",
          parsed["message"] || ""
        )
      end

      parsed["data"] || {}
    end
  end
end
