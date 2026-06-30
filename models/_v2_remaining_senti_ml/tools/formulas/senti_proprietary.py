"""
Senti AI Proprietary Synthesizers
"""

def calc_senti_credit_score(mpesa_monthly_velocity: float, sacco_savings_balance: float, debt_to_income_ratio: float, days_in_system: int) -> dict:
    """Proprietary Senti AI institutional scoring algorithm"""
    base_score = 300
    
    # Velocity factor (Max 200 pts)
    velocity_pts = min(200, (mpesa_monthly_velocity / 50000) * 100)
    
    # Savings factor (Max 300 pts)
    savings_pts = min(300, (sacco_savings_balance / 100000) * 150)
    
    # DTI penalty
    dti_penalty = 0
    if debt_to_income_ratio > 0.4:
        dti_penalty = (debt_to_income_ratio - 0.4) * 500
        
    # Loyalty bonus
    loyalty_pts = min(100, days_in_system / 3.65) # max at 1 year
    
    score = base_score + velocity_pts + savings_pts + loyalty_pts - dti_penalty
    score = max(0, min(900, score)) # Bound between 0 and 900
    
    tier = "A" if score > 750 else ("B" if score > 600 else ("C" if score > 450 else "D"))
    
    return {
        "senti_score": round(score, 0),
        "tier": tier,
        "formatted": f" SENTI CREDIT SCORE\nScore: {score:,.0f}/900\nTier: {tier}"
    }

def calc_senti_business_health_index(cash_runway_months: float, gross_margin_pct: float, current_ratio: float) -> dict:
    """Proprietary health index for Kenyan SMEs"""
    score = 0
    # Runway (0-40)
    score += min(40, cash_runway_months * 5)
    # Margin (0-30)
    score += min(30, gross_margin_pct * 100)
    # Liquidity (0-30)
    if current_ratio >= 1.5: score += 30
    elif current_ratio >= 1.0: score += 20
    else: score += 5
    
    status = "Excellent" if score > 80 else ("Fair" if score > 50 else "Distressed")
    return {"senti_health_index": round(score, 1), "status": status, "formatted": f" Senti Health Index: {score:.1f}/100 ({status})"}

def calc_senti_market_regime_score(rsi: float, macd_signal_diff: float, atr_pct: float) -> dict:
    """Heuristic proxy for the LSTM regime classifier"""
    score = 0
    if rsi > 70: score -= 1 # Overbought
    elif rsi < 30: score += 1 # Oversold
    
    if macd_signal_diff > 0: score += 1 # Bullish momentum
    else: score -= 1
    
    regime = "Bullish Volatile" if score > 0 and atr_pct > 0.02 else \
             "Bullish Stable" if score > 0 else \
             "Bearish Volatile" if score < 0 and atr_pct > 0.02 else \
             "Bearish Stable" if score < 0 else "Ranging"
             
    return {"regime_prediction": regime, "formatted": f" Senti Market Regime: {regime}"}

def calc_senti_par_risk_rating(par30: float, par90: float, loan_loss_provision_ratio: float) -> dict:
    risk_score = (par30 * 1.5) + (par90 * 3) - loan_loss_provision_ratio
    rating = "Low Risk" if risk_score < 5 else ("Elevated" if risk_score < 15 else "Critical SASRA Breach")
    return {"par_risk_rating": round(risk_score, 2), "status": rating, "formatted": f" Senti PAR Rating: {risk_score:.2f} ({rating})"}
