use crate::expense::Expense;
use std::collections::HashMap;

pub fn generate_report(expenses: &[Expense]) {
    if expenses.is_empty() {
        println!("No expenses to report.");
        return;
    }

    let mut total = 0.0;
    let mut category_totals = HashMap::new();

    for e in expenses {
        total += e.amount;
        *category_totals.entry(e.category.clone()).or_insert(0.0) += e.amount;
    }

    println!("=== Expense Report ===");
    println!("Total Spent: ${}", total);

    for (category, amount) in category_totals {
        println!("{}: ${}", category, amount);
    }
}
