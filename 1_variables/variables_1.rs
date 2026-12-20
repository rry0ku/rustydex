// https://www.w3schools.com/rust/rust_variables.php

// by defaul, variables in rust cannot change once they are declared
// if you want to change the value of a variable, you must use the `mut` keyword (which means mutable)

//fn main(){
//    let x = 9;
//    x = 10; // error
//    println!("{}", x);
//}

fn main(){
    let mut x = 9;
    println!("Before: {}", x);
    x = 10;
    println!("After: {}", x);
}
