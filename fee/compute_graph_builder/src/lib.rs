use std::collections::HashSet;

pub fn build_execution_order(target_ids: &[&str]) -> Result<Vec<String>, String> {
    let mut order = Vec::new();
    let mut visited = HashSet::new();
    let mut temp = HashSet::new();

    for id in target_ids {
        visit(id, &mut order, &mut visited, &mut temp)?;
    }

    Ok(order)
}

fn visit(
    id: &str,
    order: &mut Vec<String>,
    visited: &mut HashSet<String>,
    temp: &mut HashSet<String>,
) -> Result<(), String> {
    if visited.contains(id) {
        return Ok(());
    }
    if temp.contains(id) {
        return Err(format!("Circular dependency detected involving formula: {}", id));
    }

    temp.insert(id.to_string());

    if let Some(formula) = senti_fee_registry::get(id) {
        for dep in formula.metadata().requires {
            visit(dep, order, visited, temp)?;
        }
    } else {
        return Err(format!("Required dependency formula '{}' not found in registry", id));
    }

    temp.remove(id);
    visited.insert(id.to_string());
    order.push(id.to_string());

    Ok(())
}
