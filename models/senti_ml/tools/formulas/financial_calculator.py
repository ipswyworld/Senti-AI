import inspect

# Import all formula modules
from . import ke_tax_kra
from . import ke_mobile_money
from . import ke_banking
from . import ke_personal_finance
from . import ke_business
from . import global_tax
from . import ke_real_estate
from . import ke_agriculture
from . import ke_insurance
from . import statistics_math
from . import fixed_income_bonds
from . import microfinance_sacco
from . import accounting_deep
from . import derivatives_options
from . import macro_forex
from . import valuation
from . import global_finance
from . import m_and_a
from . import commercial_real_estate
from . import advanced_portfolio
from . import advanced_quant
from . import corporate_valuation_deep
from . import actuarial_math
from . import cost_accounting
from . import fixed_income_deep
from . import portfolio_optimization
from . import risk_management_deep
from . import islamic_finance
from . import private_equity_real_estate
from . import algorithmic_trading
from . import venture_capital
from . import cpa_advanced_accounting
from . import banking_basel_accords
from . import advanced_econometrics
from . import crypto_defi
from . import real_estate_development
from . import supply_chain_logistics
from . import behavioral_economics
from . import reinsurance_pensions
from . import corporate_treasury
from . import senti_proprietary
from . import ke_foundational

class SentiCalculator:
  """
  The Master Router for ALL financial math.
  Dynamically maps function names to the correct module.
  """
  def __init__(self):
      self.dispatch = {}
      self._register_module(ke_tax_kra)
      self._register_module(ke_mobile_money)
      self._register_module(ke_banking)
      self._register_module(ke_personal_finance)
      self._register_module(ke_business)
      self._register_module(global_tax)
      self._register_module(ke_real_estate)
      self._register_module(ke_agriculture)
      self._register_module(ke_insurance)
      self._register_module(statistics_math)
      self._register_module(fixed_income_bonds)
      self._register_module(microfinance_sacco)
      self._register_module(accounting_deep)
      self._register_module(derivatives_options)
      self._register_module(macro_forex)
      self._register_module(valuation)
      self._register_module(global_finance)
      self._register_module(m_and_a)
      self._register_module(commercial_real_estate)
      self._register_module(advanced_portfolio)
      self._register_module(advanced_quant)
      self._register_module(corporate_valuation_deep)
      self._register_module(actuarial_math)
      self._register_module(cost_accounting)
      self._register_module(fixed_income_deep)
      self._register_module(portfolio_optimization)
      self._register_module(risk_management_deep)
      self._register_module(islamic_finance)
      self._register_module(private_equity_real_estate)
      self._register_module(algorithmic_trading)
      self._register_module(venture_capital)
      self._register_module(cpa_advanced_accounting)
      self._register_module(banking_basel_accords)
      self._register_module(advanced_econometrics)
      self._register_module(crypto_defi)
      self._register_module(real_estate_development)
      self._register_module(supply_chain_logistics)
      self._register_module(behavioral_economics)
      self._register_module(reinsurance_pensions)
      self._register_module(corporate_treasury)
      self._register_module(senti_proprietary)
      self._register_module(ke_foundational)
      
      # For backwards compatibility with older endpoint logic mapping names slightly differently
      self.dispatch.update({
          "paye": self.dispatch.get("paye_kenya_2024"),
          "turnover_tax": self.dispatch.get("turnover_tax_kenya"),
          "compound_interest": self.dispatch.get("compound_interest_monthly"),
          "fuliza_cost": self.dispatch.get("fuliza_true_cost"),
          "shif_deduction": self.dispatch.get("calc_shif_deduction"),
          "housing_levy": self.dispatch.get("calc_housing_levy"),
          "nssf": self.dispatch.get("calc_nssf_tier_1_and_2")
      })

  def _register_module(self, module):
      """Extracts all public functions from a module and adds them to the dispatch dict."""
      functions = inspect.getmembers(module, inspect.isfunction)
      for name, fn in functions:
          if not name.startswith("_"):
              self.dispatch[name] = fn

  def run(
    self,
    calculator_name: str,
    **kwargs
  ) -> dict:
    """
    Dispatch to the right calculator.
    Called by compute_layer.
    """
    fn = self.dispatch.get(calculator_name)
    if fn:
      try:
          return fn(**kwargs)
      except Exception as e:
          return {"error": f"Error executing {calculator_name}: {str(e)}"}
    return {"error": f"Unknown calculator: {calculator_name}"}

calculator = SentiCalculator()
