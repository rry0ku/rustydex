// https://www.w3schools.com/rust/rust_variables_reallife.php

fn main(){
    let player_name = "Dexter";
    let mut level = 1;
    let mut points = 0;

    points = points + 100;
    level = level + 1;

    println!("Player: {}", player_name);
    println!("Level: {}", level);
    println!("points: {}", points);
}
