"""
Cryptonomics, DeFi, and Blockchain Metrics
"""
import math

def calc_amm_constant_product(reserve_x: float, reserve_y: float) -> dict:
    k = reserve_x * reserve_y
    return {"k_constant": round(k, 2), "formatted": f" AMM Constant (k): {k:,.2f}"}

def calc_amm_token_price(reserve_x: float, reserve_y: float) -> dict:
    """Price of X in terms of Y"""
    price = reserve_y / reserve_x if reserve_x > 0 else 0
    return {"price_x_in_y": round(price, 6), "formatted": f" AMM Price: {price:,.6f}"}

def calc_impermanent_loss(price_ratio_change: float) -> dict:
    """Calculates IL based on the price ratio change (e.g., 2.0 for a 2x price increase)"""
    if price_ratio_change <= 0: return {"il_pct": 0}
    il = (2 * math.sqrt(price_ratio_change) / (1 + price_ratio_change)) - 1
    return {"impermanent_loss_pct": round(il * 100, 4), "formatted": f" Impermanent Loss: {il*100:.2f}%"}

def calc_staking_apy_compound(base_apr: float, compounding_epochs_per_year: int) -> dict:
    apy = (1 + (base_apr / compounding_epochs_per_year)) ** compounding_epochs_per_year - 1
    return {"apy_pct": round(apy * 100, 4), "formatted": f" Staking APY: {apy*100:.2f}%"}

def calc_fully_diluted_valuation(current_token_price: float, max_supply: float) -> dict:
    fdv = current_token_price * max_supply
    return {"fdv": round(fdv, 2), "formatted": f" Fully Diluted Valuation (FDV): {fdv:,.2f}"}

def calc_token_burn_impact(current_supply: float, burn_amount: float, current_market_cap: float) -> dict:
    new_supply = current_supply - burn_amount
    implied_new_price = current_market_cap / new_supply if new_supply > 0 else 0
    return {"implied_new_price": round(implied_new_price, 4), "formatted": f" Implied Price Post-Burn: {implied_new_price:,.4f}"}

def calc_network_hashrate_implied(block_difficulty: float, block_time_seconds: float) -> dict:
    """Estimates network hashrate based on difficulty (simplified Bitcoin model)"""
    hashrate = (block_difficulty * (2**32)) / block_time_seconds if block_time_seconds > 0 else 0
    return {"implied_hashrate": round(hashrate, 2), "formatted": f" Implied Hashrate: {hashrate:,.2f} H/s"}
