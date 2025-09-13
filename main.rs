mod expense;
mod report;

use std::io;
use crate::expense::{load_expenses, add_expense, view_expenses, save_expenses};
use crate::report::generate_report;

fn main() {
    let mut expenses = load_expenses();

    loop {
        println!("=== Expense Tracker ===");
        println!("1. Add Expense");
        println!("2. View Expenses");
        println!("3. Generate Report");
        println!("4. Quit");

        let choice = get_user_input();

        match choice.as_str() {
            "1" => {
                add_expense(&mut expenses);
                save_expenses(&expenses);
            }
            "2" => view_expenses(&expenses),
            "3" => generate_report(&expenses),
            "4" => {
                save_expenses(&expenses);
                println!("Goodbye!");
                break;
            }
            _ => println!("❌ Invalid option!"),
        }
    }
}

fn get_user_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim().to_string()
}