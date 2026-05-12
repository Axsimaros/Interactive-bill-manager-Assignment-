
use std::collections::HashMap;
use std::io::{self, Write};

#[derive(Debug, Clone)]
struct Bill {
    name: String,
    amount: f64,
}

struct BillManager {
    bills: HashMap<String, Bill>,
}

impl BillManager {
    fn new() -> Self {
        Self {
            bills: HashMap::new(),
        }
    }

    fn add(&mut self, bill: Bill) {
        self.bills.insert(bill.name.clone(), bill);
    }

    fn remove(&mut self, name: &str) -> bool {
        self.bills.remove(name).is_some()
    }

    fn update(&mut self, name: &str, amount: f64) -> bool {
        if let Some(bill) = self.bills.get_mut(name) {
            bill.amount = amount;
            true
        } else {
            false
        }
    }
}

fn get_input() -> Option<String> {
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).ok()?;
    let input = buffer.trim().to_owned();
    if input.is_empty() {
        None
    } else {
        Some(input)
    }
}

fn get_bill_amount() -> Option<f64> {
    print!("Amount: ");
    io::stdout().flush().ok()?;
    loop {
        let input = get_input()?;
        match input.parse::<f64>() {
            Ok(amount) => return Some(amount),
            Err(_) => println!("Please enter a valid number:"),
        }
    }
}

fn add_bill(manager: &mut BillManager) {
    println!("Enter bill name:");
    let name = match get_input() {
        Some(name) => name,
        None => return,
    };
    let amount = match get_bill_amount() {
        Some(amount) => amount,
        None => return,
    };
    manager.add(Bill { name, amount });
    println!("Bill added.");
}

fn view_bills(manager: &BillManager) {
    if manager.bills.is_empty() {
        println!("No bills found.");
    } else {
        for bill in manager.bills.values() {
            println!("{}: ${:.2}", bill.name, bill.amount);
        }
    }
}

fn remove_bill(manager: &mut BillManager) {
    println!("Enter bill name to remove:");
    let name = match get_input() {
        Some(name) => name,
        None => return,
    };
    if manager.remove(&name) {
        println!("Bill removed.");
    } else {
        println!("Bill not found.");
    }
}

fn edit_bill(manager: &mut BillManager) {
    println!("Enter bill name to edit:");
    let name = match get_input() {
        Some(name) => name,
        None => return,
    };
    let amount = match get_bill_amount() {
        Some(amount) => amount,
        None => return,
    };
    if manager.update(&name, amount) {
        println!("Bill updated.");
    } else {
        println!("Bill not found.");
    }
}

fn main() {
    let mut manager = BillManager::new();

    loop {
        println!("\n--- Bill Manager ---");
        println!("1. Add Bill");
        println!("2. View Bills");
        println!("3. Remove Bill");
        println!("4. Edit Bill");
        println!("5. Exit");
        print!("Select an option: ");
        io::stdout().flush().ok();

        match get_input().as_deref() {
            Some("1") => add_bill(&mut manager),
            Some("2") => view_bills(&manager),
            Some("3") => remove_bill(&mut manager),
            Some("4") => edit_bill(&mut manager),
            Some("5") => break,
            _ => println!("Invalid selection."),
        }
    }
}

