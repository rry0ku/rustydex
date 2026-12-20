// https://www.w3schools.com/rust/rust_data_types.php

// Two common integer types are i32 and u32:
// i32 can store positive and negative whole numbers
// u32 can only store zero or positive whole numbers
// The u in u32 means unsigned, which means the value cannot be negative. This makes u32 useful for values such as age, counts, and sizes.

fn main(){
    let temperature: i32 = -5;
    let age: u32 = 25;
    println!("Temperature: {}", temperature);
    println!("Age: {}", age);
}

// The f64 type is used to store numbers containing one or more decimals

fn main(){
    let price: f64 = 19.99;
    println!("Price is: {}", price);
}

// The char type is used to store a single character. A char value must be surrounded by single quotes, like 'A' or 'c'

fn main(){
    let my_grade: char = 'B';
    println!("{}", my_grade);
}

// The &str type is used to store a sequence of characters (text). String values must be surrounded by double quotes

fn main(){
    let name: &str = "Dexter Morgan";
    println!("Hello, {}", name);
}

// The bool type can only take the values true or false

fn main(){
    let is_logged_in: bool = true;
    println!("User logged in? {}", is_logged_in); 
}
