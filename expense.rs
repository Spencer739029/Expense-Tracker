use serde::{Serialize, Deserialize};
use chrono::Local;
use std::fs::{OpenOptions, File};
use std::io::{self, BufReader};
use serde_json;

#[derive(Serialize, Deserialize)]
pub struct Expense {
    pub date: String,
    pub category: String,
    pub amount: f64,
    pub note: String,
}

pub fn add_expense(expenses: &mut Vec<Expense>) {
    let category = get_user_input("Enter category:");

    // Keep asking for a valid number until the user enters one
    let amount: f64 = loop {
        let input = get_user_input("Enter amount:");
        match input.trim().parse() {
            Ok(num) => break num,
            Err(_) => println!("❌ Invalid number, please try again."),
        }
    };

    let note = get_user_input("Add a note (optional)");

    // Create the new expense
    let new_expense = Expense {
        date: Local::now().format("%d-%m-%Y").to_string(),
        category,
        amount,
        note,
    };

    // Add it to the expenses vector and save
    expenses.push(new_expense);
    save_expenses(expenses);

    println!("✅ Expense added successfully!");
}

pub fn view_expenses(expenses: &[Expense]) {
    if expenses.is_empty() {
        println!("No expenses recorded.");
    } else {
        for e in expenses {
            println!("[{}] {} - ${} ({})", e.date, e.category, e.amount, e.note);
        }
    }
}

pub fn save_expenses(expenses: &[Expense]) {
        let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open("expenses.json");

    match file {
        Ok(mut f) => {
            if let Err(e) = serde_json::to_writer_pretty(&mut f, &expenses) {
                println!("⚠️ Failed to save expenses: {}", e);
            } else {
                println!("💾 Expenses saved successfully!");
            }
        }
        Err(e) => println!("⚠️ Cannot open expenses.json: {}", e),
    }
}

pub fn load_expenses() -> Vec<Expense> {
    match File::open("expenses.json") {
        Ok(file) => {
            let reader = BufReader::new(file);
            match serde_json::from_reader(reader) {
                Ok(expenses) => expenses,
                Err(_) => {
                    println!("📁 No valid expense data found. Starting fresh.");
                    Vec::new()
                }
            }
        }
        Err(_) => {
            println!("📁 No expenses file found. Starting fresh.");
            Vec::new()
        }
    }
}

pub fn get_user_input(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim().to_string()
}