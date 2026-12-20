// https://www.w3schools.com/rust/rust_data_types.php

// Unlike many other programming languages, variables in Rust do not need to be declared with a specified type (like "String" for text or "Int" for numbers)

fn main(){
    let _my_num = 5;         // integer
    let _my_double = 5.99;   // float
    let _my_letter = 'D';    // character
    let _my_bool = true;     // boolean
    let _my_text = "Hello";  // string
}

// However, it is possible to explicitly tell Rust what type a value should be

fn main(){
    let _my_num1: i32 = 5;          // integer
    let _my_double1: f64 = 5.99;    // float
    let _my_letter1: char = 'D';    // character
    let _my_bool1: bool = true;     // boolean
    let _my_text1: &str = "Hello";  // string
}
