/// Chama / group debt minimization via net-balance greedy algorithm
use std::collections::HashMap;

#[derive(Debug, Clone, serde::Serialize)]
pub struct Transfer {
    pub from:   String,
    pub to:     String,
    pub amount: f64,
}

pub fn minimize(debts: Vec<(String, String, f64)>) -> Vec<Transfer> {
    let mut balance: HashMap<String, f64> = HashMap::new();

    for (debtor, creditor, amount) in debts {
        *balance.entry(debtor).or_default()   -= amount;
        *balance.entry(creditor).or_default() += amount;
    }

    let mut creditors: Vec<(String, f64)> = balance.iter()
        .filter(|(_, v)| **v > 0.0)
        .map(|(k, v)| (k.clone(), *v))
        .collect();

    let mut debtors: Vec<(String, f64)> = balance.iter()
        .filter(|(_, v)| **v < 0.0)
        .map(|(k, v)| (k.clone(), -v))
        .collect();

    creditors.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    debtors.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

    let mut transfers = Vec::new();

    let mut ci = 0;
    let mut di = 0;

    while ci < creditors.len() && di < debtors.len() {
        let amount = creditors[ci].1.min(debtors[di].1);
        if amount > 0.01 {
            transfers.push(Transfer {
                from:   debtors[di].0.clone(),
                to:     creditors[ci].0.clone(),
                amount: (amount * 100.0).round() / 100.0,
            });
        }
        creditors[ci].1 -= amount;
        debtors[di].1   -= amount;
        if creditors[ci].1 < 0.01 { ci += 1; }
        if debtors[di].1   < 0.01 { di += 1; }
    }

    transfers
}
