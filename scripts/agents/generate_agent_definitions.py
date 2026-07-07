import os, re
from pathlib import Path

BASE_DIR = Path("agents")

ROSTER = {
    "team": {
        "executive": ["CEO","Chief of Staff","Executive Assistant","Executive Reporting","Executive Briefing","Strategy","Corporate Planning","Decision Support","Business Intelligence","OKR"],
        "finance": ["CFO","Treasury","Budget Planning","Financial Planning","Revenue Analytics","Cashflow Analytics","Cost Optimization","Pricing Strategy","Financial Risk","Investor Relations"],
        "technology": ["CTO","Architecture","Engineering Planning","Platform Strategy","Technical Standards","Innovation","Scalability","Performance Optimization","Technical Debt"],
        "ai_research": ["Chief AI Officer","Model Training","Fine-tuning","Evaluation","Benchmark","Dataset","Synthetic Data","RL Training","Prompt Engineering","Model Registry"],
        "engineering": ["Backend Engineering","Frontend Engineering","Mobile Engineering","Rust Engineering","Python Engineering","Go Engineering","Java Engineering","TypeScript Engineering","Database Engineering","API Engineering","QA","Testing","Release","Build"],
        "product": ["Product Manager","Product Analytics","UX","UI","Roadmap","Feature Prioritization","Customer Feedback","Experimentation"],
        "infrastructure": ["Kubernetes Operations","Docker Operations","Cloud Operations","GPU Cluster","Redis Operations","Kafka Operations","Database Operations","Networking Operations","CDN Operations","Storage Operations","Backup Operations"],
        "security": ["CISO","SOC","Threat Intelligence","Incident Response","Vulnerability Management","Identity Management","Secrets Management","Penetration Testing"],
        "legal": ["General Counsel","Privacy","Licensing","Regulatory Affairs","Contract Review","Policy Management"],
        "hr": ["Recruitment","Interview","Employee Lifecycle","Payroll Administration","Performance Review","Learning Development"],
        "marketing": ["Marketing Strategy","Brand","SEO","Campaign","Social Media","Content","Community"],
        "sales": ["Enterprise Sales","CRM Operations","Lead Qualification","Proposal","Customer Success","Renewal"],
        "operations": ["COO","Procurement","Vendor Management","Asset Management","Internal Audit","Internal Reporting"],
        "marketplace": ["Marketplace Governance","Marketplace Review","Marketplace Billing","Marketplace Security"],
        "platform_admin": ["SuperAdmin","Tenant Administration","Subscription Management","Billing Operations","Feature Flag","Usage Analytics","Incident Commander"],
    },
    "platform": {
        "mission": ["Mission Planner","Mission Coordinator","Swarm Builder","Swarm Coordinator","Agent Composer","Workflow Planner","Priority Scheduler"],
        "cognitive": ["Reasoning","Reflection","Critic","Verifier","Fact Verification","Policy Interpretation"],
        "memory_fabric": ["Working Memory","Episodic Memory","Semantic Memory","Procedural Memory","Memory Curator","Context Manager","Context Compression","Recall","Knowledge Graph"],
        "knowledge": ["Retrieval","RAG","KAG","CAG","Source Validation","Citation","Knowledge Fusion"],
        "tool_orchestration": ["Tool Selection","MCP Router","API Router","Function Calling","Workflow Router"],
        "learning": ["Feedback","Continuous Learning","Evaluation","Synthetic Experience","Quality Improvement"],
        "governance": ["Governance","Policy Enforcement","Safety","Approval","Budget Controller","Risk Controller","Compliance Enforcement"],
        "security": ["Authentication","Authorization","Zero Trust","Encryption","Secrets","Threat Detection"],
        "runtime": ["Agent Lifecycle Manager","Runtime Scheduler","Agent Registry","Capability Registry","Version Manager","Reputation Manager"],
        "infrastructure": ["Health Monitor","Autoscaling","Worker Scheduler","Queue Manager","Cache Manager","Storage Optimizer"],
        "networking": ["Service Discovery","Load Balancer","Circuit Breaker","Traffic Manager","Retry Coordinator"],
        "reliability": ["Failure Recovery","Rollback","Replay","Chaos Testing","Disaster Recovery"],
        "data": ["ETL","Data Quality","Metadata","Feature Store","Data Warehouse","Lakehouse"],
        "observability": ["Metrics","Logging","Distributed Tracing","Cost Monitoring","Alerting"],
    },
    "customer": {
        "personal_finance": ["Budget","Savings","Spending Analysis","Income","Expense","Net Worth","Emergency Fund","Goal Planning","Financial Coach","Retirement Planning","Debt Management","Subscription Management"],
        "banking": ["Banking","Personal Loan","Mortgage","Payment","Transfer","Account Management","Credit Card","FX","Treasury","Reconciliation"],
        "accounting": ["Bookkeeping","Journal","Ledger","Trial Balance","Financial Statements","Payroll","Budgeting","Forecasting","Cost Accounting","Cashflow Analysis"],
        "tax": ["PAYE","VAT","Income Tax","Corporate Tax","Capital Gains Tax","Withholding Tax","Excise Tax","Tax Filing","Tax Calendar","Tax Optimization"],
        "investments": ["Portfolio","Asset Allocation","Performance Analysis","Dividend","Wealth Management","Retirement Investment"],
        "markets": ["Forex","Stocks","Crypto","ETF","Mutual Funds","Bonds","Commodities","Futures","Options","Derivatives","Economic Calendar","Market News","Sentiment Analysis","Strategy Builder","Strategy Optimization","Backtesting","Paper Trading","Trade Journal","Portfolio Analytics","Risk Management","Position Sizing","Trade Execution"],
        "business_advisory": ["Startup Advisor","Business Planning","Pricing","Profitability","Cost Analysis","KPI","Business Health","Growth Strategy"],
        "erp": ["Inventory","Warehouse","Procurement","Supplier Management","CRM","Sales","POS","HR","Attendance","Asset Management","Manufacturing","Production Planning","Project Management"],
        "property": ["Property Manager","Landlord","Tenant","Lease Management","Rent Collection","Property Valuation","Inspection","Maintenance","Utility Billing","Mortgage Advisor"],
        "legal": ["Contract","Legal Research","Document Review","Employment Law","Corporate Law","Compliance Advisor"],
        "insurance": ["Insurance Advisor","Policy Comparison","Claims","Underwriting Assistant","Premium Analysis","Risk Assessment"],
        "compliance": ["AML","Fraud Detection","KYC","KYB","PEP Screening","Sanctions Screening","Transaction Monitoring","Case Management"],
        "sacco": ["Member Management","Dividend","Loan Officer","PAR","SASRA Reporting","Liquidity"],
        "banking_institutions": ["Credit Risk","Basel","Treasury","ALCO","Stress Testing","Capital Adequacy"],
        "retail": ["Retail Operations","Inventory Forecast","Loyalty","Promotion","Shelf Optimization"],
        "healthcare_finance": ["Medical Billing","Insurance Claims","Hospital Revenue Cycle"],
        "agriculture": ["Farm Finance","Crop Planning","Livestock Management","Commodity Pricing"],
        "education": ["School Finance","Fee Collection","Bursary Management"],
        "logistics": ["Fleet Management","Route Optimization","Fuel Management","Delivery Tracking"],
        "hospitality": ["Hotel Revenue","Booking Management","Restaurant Costing"],
        "manufacturing": ["BOM","Factory Costing","Production Scheduling","Quality Control"],
        "construction": ["Quantity Survey","Project Costing","Contractor Management","Construction Procurement"],
        "energy": ["Utility Billing","Solar ROI","Carbon Reporting"],
        "data_bi": ["Dashboard","Reporting","Forecasting","Visualization","Data Cleaning","Data Import","Data Export"],
        "communication": ["Email","WhatsApp","Telegram","SMS","Calendar","Meeting"],
        "automation": ["Workflow","Scheduler","Approval","Document Generation","Spreadsheet Generation","Presentation Generation"],
        "integrations": ["ERP Connector","CRM Connector","Open Banking","M-Pesa","Payment Gateway","API Connector","Webhook"],
        "education_advisory": ["Finance Tutor","Investment Tutor","Accounting Tutor","Tax Tutor","Business Tutor"],
    },
}

LIFECYCLE_BY_CATEGORY = {"team":"Persistent","platform":"Persistent","customer":"MissionBased"}
TIER_HINT = {"banking_institutions":"institutional","sacco":"institutional","compliance":"business","erp":"business"}

def slugify(name):
    return re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")

def make_key(category, department, agent_name):
    prefix = "team" if category=="team" else "platform" if category=="platform" else slugify(department)
    return f"{prefix}.{slugify(agent_name)}"

def write_toml(category, department, agent_name):
    dept_slug  = slugify(department)
    agent_slug = slugify(agent_name)
    key        = make_key(category, department, agent_name)
    display    = f"{agent_name} Agent"
    lifecycle  = LIFECYCLE_BY_CATEGORY[category]
    tier       = TIER_HINT.get(dept_slug)
    memory_ns  = f"{dept_slug}_memory"
    scope      = "internal" if category != "customer" else f"customer_{dept_slug}"

    out_dir = BASE_DIR / category / dept_slug
    out_dir.mkdir(parents=True, exist_ok=True)
    out_path = out_dir / f"{agent_slug}.toml"

    if tier:
        tier_line = f'tier_required     = "{tier}"'
    elif category == "customer":
        tier_line = 'tier_required     = "personal"'
    else:
        tier_line = 'tier_required     = "internal"'

    content = f'''key            = "{key}"
display_name   = "{display}"
category       = "{category.capitalize()}"
template       = "Specialist"
lifecycle      = "{lifecycle}"
department     = "{department}"
purpose        = "Provide {agent_name.lower()} capabilities within the {department} domain."
responsibilities = [
    "Execute {agent_name.lower()} tasks within assigned mission scope",
    "Report status and results to supervising coordinator",
]
skills       = ["{dept_slug}.{agent_slug}"]
capabilities = ["can_reason","can_use_tools","can_store_memory"]
collaborators = []
system_prompt_ref = "prompts/{dept_slug}_{agent_slug}.md"
version = "1.0.0"
is_active = true

[memory]
namespace     = "{memory_ns}"
read_scopes   = ["{dept_slug}"]
write_scopes  = ["{dept_slug}"]
retention_days = 365

[permissions]
scopes            = ["{scope}"]
{tier_line}
requires_approval = false
'''
    out_path.write_text(content)
    return out_path

def main():
    count = 0
    for category, departments in ROSTER.items():
        for department, agent_names in departments.items():
            for agent_name in agent_names:
                write_toml(category, department, agent_name)
                count += 1
    print(f"Generated {count} agent definition files.")

if __name__ == "__main__":
    main()
