package senti

import (
	"bytes"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"math"
	"net/http"
	"strings"
	"time"
)

const DefaultBaseURL = "https://api.senti.ai/v2"

type Client struct {
	apiKey  string
	baseURL string
	http    *http.Client
}

type Config struct {
	APIKey  string
	BaseURL string
	Timeout time.Duration
}

func NewClient(cfg Config) *Client {
	if cfg.BaseURL == "" {
		cfg.BaseURL = DefaultBaseURL
	}
	if cfg.Timeout == 0 {
		cfg.Timeout = 30 * time.Second
	}
	return &Client{
		apiKey:  cfg.APIKey,
		baseURL: cfg.BaseURL,
		http:    &http.Client{Timeout: cfg.Timeout},
	}
}

type SentiError struct {
	StatusCode int
	Code       string
	Message    string
}

func (e *SentiError) Error() string {
	return fmt.Sprintf("senti [%d] %s: %s", e.StatusCode, e.Code, e.Message)
}

type PAYEResult struct {
	GrossSalary   float64 `json:"gross_salary"`
	TaxableIncome float64 `json:"taxable_income"`
	PAYETax       float64 `json:"paye_tax"`
	NSSF          float64 `json:"nssf"`
	SHA           float64 `json:"sha"`
	HousingLevy   float64 `json:"housing_levy"`
	NetSalary     float64 `json:"net_salary"`
	EffectiveRate float64 `json:"effective_rate"`
	TaxBand       string  `json:"tax_band"`
}

type EMIResult struct {
	Principal     float64 `json:"principal"`
	MonthlyRate   float64 `json:"monthly_rate"`
	EMI           float64 `json:"emi"`
	TotalPayment  float64 `json:"total_payment"`
	TotalInterest float64 `json:"total_interest"`
}

type CurrencyResult struct {
	From      string    `json:"from"`
	To        string    `json:"to"`
	Amount    float64   `json:"amount"`
	Converted float64   `json:"converted"`
	Rate      float64   `json:"rate"`
	Source    string    `json:"source"`
	Timestamp time.Time `json:"timestamp"`
}

type PARResult struct {
	PAR30       float64 `json:"par_30"`
	PAR60       float64 `json:"par_60"`
	PAR90       float64 `json:"par_90"`
	SASRALimit  float64 `json:"sasra_limit"`
	Status      string  `json:"status"`
	Remediation string  `json:"remediation"`
}

type apiResponse[T any] struct {
	Data    T    `json:"data"`
	Success bool `json:"success"`
}

func (c *Client) request(method, path string, bodyVal interface{}, resVal interface{}) error {
	var bodyReader io.Reader
	if bodyVal != nil {
		jsonBytes, err := json.Marshal(bodyVal)
		if err != nil {
			return err
		}
		bodyReader = bytes.NewReader(jsonBytes)
	}

	req, err := http.NewRequest(method, c.baseURL+path, bodyReader)
	if err != nil {
		return err
	}

	req.Header.Set("Authorization", "Bearer "+c.apiKey)
	req.Header.Set("Content-Type", "application/json")
	req.Header.Set("X-Senti-SDK", "go/2.0.0")

	resp, err := c.http.Do(req)
	if err != nil {
		return err
	}
	defer resp.Body.Close()

	respBody, err := io.ReadAll(resp.Body)
	if err != nil {
		return err
	}

	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		var errData struct {
			Code    string `json:"code"`
			Message string `json:"message"`
		}
		json.Unmarshal(respBody, &errData)
		if errData.Code == "" {
			errData.Code = "API_ERROR"
		}
		return &SentiError{
			StatusCode: resp.StatusCode,
			Code:       errData.Code,
			Message:    errData.Message,
		}
	}

	wrapper := apiResponse[interface{}]{Data: resVal}
	if err := json.Unmarshal(respBody, &wrapper); err != nil {
		return err
	}
	return nil
}

func (c *Client) CalculatePAYE(grossSalary float64, period string) (*PAYEResult, error) {
	var res PAYEResult
	body := map[string]interface{}{"gross_salary": grossSalary, "period": period}
	if err := c.request("POST", "/financial/paye", body, &res); err != nil {
		return nil, err
	}
	return &res, nil
}

func (c *Client) CalculateEMI(principal, annualRate float64, months int, includeSchedule bool) (*EMIResult, error) {
	var res EMIResult
	body := map[string]interface{}{
		"principal":        principal,
		"annual_rate":      annualRate,
		"months":           months,
		"include_schedule": includeSchedule,
	}
	if err := c.request("POST", "/financial/emi", body, &res); err != nil {
		return nil, err
	}
	return &res, nil
}

func (c *Client) CalculatePAR(overdueAmount, totalPortfolio float64) (*PARResult, error) {
	var res PARResult
	body := map[string]interface{}{"overdue_amount": overdueAmount, "total_portfolio": totalPortfolio}
	if err := c.request("POST", "/financial/par", body, &res); err != nil {
		return nil, err
	}
	return &res, nil
}

func (c *Client) ConvertCurrency(amount float64, from, to string) (*CurrencyResult, error) {
	var res CurrencyResult
	body := map[string]interface{}{"amount": amount, "from_ccy": from, "to_ccy": to}
	if err := c.request("POST", "/currency/convert", body, &res); err != nil {
		return nil, err
	}
	return &res, nil
}

func (c *Client) QueryAI(message string, conversationId string) (map[string]interface{}, error) {
	var res map[string]interface{}
	body := map[string]interface{}{"query": message}
	if conversationId != "" {
		body["conversation_id"] = conversationId
	}
	if err := c.request("POST", "/personal/process", body, &res); err != nil {
		return nil, err
	}
	return res, nil
}

func VerifyWebhook(payload string, signature string, secret string) bool {
	parts := make(map[string]string)
	for _, p := range strings.Split(signature, ",") {
		kv := strings.SplitN(p, "=", 2)
		if len(kv) == 2 {
			parts[kv[0]] = kv[1]
		}
	}
	tsStr, expected := parts["t"], parts["v1"]
	if tsStr == "" || expected == "" {
		return false
	}
	var tsInt int64
	_, err := fmt.Sscan(tsStr, &tsInt)
	if err != nil {
		return false
	}
	now := time.Now().Unix()
	if math.Abs(float64(now-tsInt)) > 300 {
		return false
	}
	mac := hmac.New(sha256.New, []byte(secret))
	mac.Write([]byte(fmt.Sprintf("%d.%s", tsInt, payload)))
	computed := hex.EncodeToString(mac.Sum(nil))
	return hmac.Equal([]byte(computed), []byte(expected))
}
