use std::collections::HashMap;

#[derive(Debug, Clone, serde::Serialize)]
pub struct BudgetResult {
    pub income:           f64,
    pub expenses:         HashMap<String, f64>,
    pub total_expenses:   f64,
    pub remaining:        f64,
    pub is_consistent:    bool,
    pub validation_notes: Vec<String>,
}

pub fn calculate(income: f64, expenses: HashMap<String, f64>) -> BudgetResult {
    let total_expenses: f64 = expenses.values().sum();
    let total_expenses      = (total_expenses * 100.0).round() / 100.0;
    let remaining           = ((income - total_expenses) * 100.0).round() / 100.0;

    let mut notes = Vec::new();
    let is_consistent = (income - total_expenses - remaining).abs() < 0.01;

    if total_expenses > income {
        notes.push(format!(
            "Warning: expenses (KES {:.2}) exceed income (KES {:.2})",
            total_expenses, income
        ));
    }

    BudgetResult {
        income,
        expenses,
        total_expenses,
        remaining,
        is_consistent,
        validation_notes: notes,
    }
}

pub fn format_result(result: &BudgetResult) -> String {
    let mut lines = vec![
        "Monthly Budget".to_string(),
        "─────────────────────────────────────────".to_string(),
        format!("  Income:          KES {:>12.2}", result.income),
        String::new(),
        "  Expenses:".to_string(),
    ];

    // Sort expenses for consistent output
    let mut sorted: Vec<(&String, &f64)> = result.expenses.iter().collect();
    sorted.sort_by_key(|(k, _)| k.as_str());

    for (name, amount) in &sorted {
        let label = capitalize(name);
        lines.push(format!("    {:20} KES {:>10.2}", label, amount));
    }

    lines.push("    ────────────────────────────────────".to_string());
    lines.push(format!("    Total expenses:  KES {:>10.2}", result.total_expenses));
    lines.push(String::new());
    lines.push(format!("  Remaining:         KES {:>12.2}", result.remaining));

    for note in &result.validation_notes {
        lines.push(format!("\n  ⚠ {}", note));
    }

    lines.join("\n")
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None    => String::new(),
        Some(f) => f.to_uppercase().to_string() + c.as_str(),
    }
}
