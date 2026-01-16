trait Account {
    fn deposit(&mut self, amount: f64);
    fn withdraw(&mut self, amount: f64) -> Result<(), String>;
    fn balance(&self) -> f64; 
}

struct BankAccount {
    account_number: String,
    holder_name: String,
    balance: f64,
}

impl Account for BankAccount {
    fn deposit(&mut self, amount: f64) {
        if amount > 0.0 {
            self.balance += amount;
        }
    }

    fn withdraw(&mut self, amount: f64) -> Result<(), String> {
        if amount > self.balance {
            Err(String::from("Insufficient funds"))
        } else {
            self.balance -= amount;
            Ok(())
        }
    }

    fn balance(&self) -> f64 {
        self.balance
    }
}

fn main() {

    let mut account1 = BankAccount {
        account_number: String::from("1234567890"),
        holder_name: String::from("Adetosoye Faith"),
        balance: 1000.0,
    };

    let mut account2 = BankAccount {
        account_number: String::from("0987654321"),
        holder_name: String::from("Adetosoye David"),
        balance: 2000.0,
    };
    account1.deposit(500.0);
    account2.withdraw(1000.0);
    println!("Account {} ({}): Balance after deposit: {}", account1.holder_name, account1.account_number, account1.balance());
    println!("Account {} ({}): Balance after withdrawal: {}", account2.holder_name, account2.account_number, account2.balance());
}
