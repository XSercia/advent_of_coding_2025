use std::fs::read_to_string;
// use crate::read_to_string;
// use std::fs::read_to_string;

fn main() {
    // println!("Hello, world!");
    let rotations: Vec<i32> = read_lines();
    let mut dial = 50;
    let mut zeros = 0;

    for rot in rotations {
        dial = spin_dial(rot, dial);
        println!("dial: {dial}");

        if dial == 0 {
            zeros += 1;
        }
    }
    println!("Nombre de zero: {zeros}");
}

fn read_lines() -> Vec<i32> {
    let mut rotations: Vec<i32> = Vec::new();
    // let file = std::fs::read_to_string().expect("ca devrait marcher esti");

    for line in read_to_string("resources/input.txt").unwrap().lines() {
        let dir = line.chars().nth(0).unwrap();
        let mut num: i32 = line[1..].parse().unwrap();
        if dir == 'L' {
            num *= -1;
        }
        rotations.push(num);
    }
    // for rot in rotations {
    //     println!("{rot}");
    // }
    return rotations;
}

fn spin_dial(mut rotation: i32, mut dial: i32) -> i32 {
    while rotation != 0 {
        if dial + rotation < 0 {
            rotation += dial + 1;
            dial = 99;
        } else if dial + rotation >= 100 {
            rotation -= 100 - dial;
            dial = 0;
        } else {
            dial += rotation;
            rotation = 0;
        }
    }
    return dial;
}
