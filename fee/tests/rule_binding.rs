//! Every complete answer from `engine::execute` names the statutory rule version it was computed under (the
//! fact-handle renderer binds each figure to it), and its text states the rate that version applies.

use fee::engine::execute;
use fee::types::Intent;

fn in_force_today() -> String {
    senti_fee_jurisdiction::select_pack(senti_fee_engine::Jurisdiction::Kenya, senti_fee_jurisdiction::today())
        .expect("a Kenya rule version is in force today")
        .version
}

#[test]
fn complete_answers_carry_the_rule_version_in_force_today() {
    let r = execute("Calculate PAYE for KES 100,000", &Intent::CheckTaxPaye, 1);
    assert!(r.is_complete, "{:?}", r.answer);
    assert_eq!(r.rule_version.as_deref(), Some(in_force_today().as_str()));
    assert_eq!(r.as_of, Some(senti_fee_jurisdiction::today().to_string()));
}

#[test]
fn incomplete_answers_carry_no_rule_version() {
    let r = execute("Calculate PAYE", &Intent::CheckTaxPaye, 1);
    assert!(!r.is_complete);
    assert_eq!(r.rule_version, None);
}

#[test]
fn tot_text_states_the_rate_actually_applied() {
    let r = execute("My revenue is KES 200,000. Calculate TOT.", &Intent::CheckTaxTot, 1);
    assert!(r.is_complete, "{:?}", r.answer);
    let pack = senti_fee_jurisdiction::select_pack(senti_fee_engine::Jurisdiction::Kenya, senti_fee_jurisdiction::today()).unwrap();
    let rate_pct = pack.rules.tot_rate * 100.0;
    let answer = r.answer.unwrap();
    assert!(answer.contains(&format!("Rate: {}%", rate_pct)), "{answer}");
    let tot = r.calculations.iter().find(|c| c.label == "TOT").expect("TOT row");
    assert!((tot.value - (200_000.0 * pack.rules.tot_rate)).abs() < 0.01, "TOT {} at rate {}", tot.value, pack.rules.tot_rate);
}
