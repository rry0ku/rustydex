// https://www.w3schools.com/rust/rust_variables_names.php

//Naming Rules:
//Names can contain letters, digits and underscores (_)
//Names must begin with a letter or an underscore, not a digit
//Names cannot contain spaces or special characters like !, - or #
//Names are case-sensitive (age and Age are two different variables)
//Reserved words (Rust keywords, like let, fn and if) cannot be used as names

// A name that starts with a digit gives an error, because Rust thinks it is a number

fn main(){
    let age = 23;
    let first_name = "Emma";
    let last_name = "Watson";

    println!("{}", age);
    println!("{}", first_name);
    println!("{}", last_name);
}
