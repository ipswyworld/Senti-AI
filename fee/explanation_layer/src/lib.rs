use senti_fee_engine::Explanation;

pub fn compile_explanation_markdown(exp: &Explanation) -> String {
    let mut md = String::new();
    md.push_str(&format!("# Calculation Explanation\n\n{}\n\n", exp.summary));
    md.push_str(&format!("**Mathematical Basis:** `{}`\n\n", exp.mathematical_basis));
    md.push_str(&format!("**Citation / Source:** {}\n\n", exp.citation));
    md.push_str("## Calculation Steps:\n\n");
    for (i, step) in exp.steps.iter().enumerate() {
        md.push_str(&format!("{}. **{}**\n", i + 1, step.label));
        md.push_str(&format!("   - Formula: `{}`\n", step.formula));
        md.push_str(&format!("   - Values applied: `{}`\n", step.values));
        md.push_str(&format!("   - Step Result: **{}**\n\n", step.result));
    }
    md
}
