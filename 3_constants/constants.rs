// https://www.w3schools.com/rust/rust_constants.php

// Constant variables are used to store values that never change.
// Unlike regular variables, constants must be defined with a type (e.g. i32 or char).
// It is considered good practice to declare constants with uppercase.

fn main(){
    const BIRTHYEAR: i32 = 1980;
    const BIRTHYEAR_2 = 1980; // Error: missing type 
    const MINUTES_PER_HOUR: i32 = 60;
}
