// https://www.w3schools.com/rust/rust_type_casting.php

// Many languages change the type for you when you mix numbers. Rust does not. If you add an i32 and an f64, you get an error

// Example
// fn main(){
//    let a: i32 = 10;
//    let b: f64 = 4.5;
//    let c = a + b; // error
//    println!("{}", c);
//}

// To convert one number type to another, write `as` followed by the new type

fn main(){
    let total: i32 = 7;
    let count: i32 = 4;

    println!("WIthout casting: {}", total / count);

    let average = total as f64 / count as f64;
    println!("With typecasting: {}", average);
}
