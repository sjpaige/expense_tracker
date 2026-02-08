use std::env::{self};

use chrono::{self, Datelike, Local};

use rusqlite::{Connection, params};

#[derive(Clone, Debug)]
struct Expense {
    id: u32,
    description: String,
    amount: u32,
    date: String,
}

struct Tracker {
    connection: Connection,
}

impl Tracker {
    pub fn new() -> Self {
        let connection = Connection::open("expenses.db").unwrap();

        connection
            .execute(
                "create table if not exists expenses (
                    id integer primary key,
                    description TEXT not null,
                    amount numeric not null,
                    date text not null
            );",
                (),
            )
            .unwrap();

        Self { connection }
    }

    fn get_all(&self) -> Vec<Expense> {
        let mut stmt = self.connection.prepare("select * from expenses;").unwrap();

        stmt.query_map([], |row| {
            Ok(Expense {
                id: row.get(0)?,
                description: row.get(1)?,
                amount: row.get(2)?,
                date: row.get(3)?,
            })
        })
        .unwrap()
        .map(|expense| expense.unwrap())
        .collect()
    }

    pub fn add(&mut self, description: String, amount: u32) {
        let date = Local::now();
        date.with_month(8);
        let date = date.format("%Y-%m-%d").to_string();

        self.connection
            .execute(
                "insert into expenses(description,amount,date) values (?1, ?2, ?3)",
                params![description, amount, date],
            )
            .unwrap();
        ()
    }

    pub fn delete(&self, id: u32) {
        self.connection
            .execute("delete from expenses where id = ?1", [id])
            .unwrap();
        ()
    }

    pub fn update(&mut self, id: u32, amount: u32, description: String) {
        self.connection
            .execute(
                "update amount = ?1, description = ?2 where id = ?3",
                params![description, amount, id],
            )
            .unwrap();
        ()
    }

    pub fn purge_data(&self) {
        self.connection.execute("drop table expenses;", []).unwrap();

        self.connection
            .execute(
                "create table if not exists expenses (
                    id integer primary key,
                    description TEXT not null,
                    amount numeric not null,
                    date text not null
            );",
                (),
            )
            .unwrap();

        ()
    }

    pub fn list(&self) {
        println!(
            "{: <10} | {: <10} | {: <10} | {: <10}",
            "id", "desc", "amount", "date"
        );

        for expense in self.get_all() {
            println!(
                "{: <10} | {: <10} | {: <10} | {: <10}",
                expense.id, expense.description, expense.amount, expense.date
            );
        }
    }

    pub fn summary(&self) {
        let mut stmt = self
            .connection
            .prepare("select sum(amount) from expenses;")
            .unwrap();
        let total: u32 = stmt.query_one([], |row| row.get(0)).unwrap();
        println!("Total expenses: ${}", total)
    }

    pub fn summary_for_month(&self, month: u32) {
        let date = Local::now().with_month(month).unwrap();
        let year = date.format("%Y");
        let month = date.format("%m");
        let mut stmt = self
            .connection
            .prepare("select sum(amount) from expenses where strftime('%m', date) = ?1 and strftime('%Y', date) = ?2;")
            .unwrap();

        let total: u32 = stmt
            .query_one([month.to_string(), year.to_string()], |row| row.get(0))
            .unwrap();
        println!("Total expenses: ${}", total)
    }
}

fn main() {
    let mut tracker: Tracker = Tracker::new();

    let own_args: Vec<String> = env::args().collect();
    let ref_args: Vec<&str> = own_args.iter().map(String::as_str).collect();

    match ref_args[..] {
        [_, "add", "--description", description, "--amount", amount] => {
            tracker.add(String::from(description), amount.parse().unwrap());
        }
        [
            _,
            "update",
            "--id",
            id,
            "--description",
            description,
            "--amount",
            amount,
        ] => tracker.update(
            id.parse().unwrap(),
            amount.parse().unwrap(),
            String::from(description),
        ),
        [_, "delete", "--id", id] => tracker.delete(id.parse::<u32>().unwrap()),
        [_, "list"] => tracker.list(),
        [_, "summary"] => tracker.summary(),
        [_, "summary", "--month", month] => tracker.summary_for_month(month.parse().unwrap()),
        [_, "purge"] => tracker.purge_data(),
        _ => println!(
            "
            commands:
                add --description --amount,
                delete --id,
                update --id --description --amount,
                list,
                summary
            "
        ),
    }
}
