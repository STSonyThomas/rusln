#[allow(unused_variables)]
//fn main() {
//    let v = 1024 + 0xff + 0o77 + 0b11111111;
//    println!("value is {}", v);
//    assert!(v == 1597);

// println!("Success!");
// }
//---------------Multi Type Number addition/operation------------------

// fn main() {
//     let x: f64 = 1_000.000_1; //This type -->f64 because declared?
//     let y: f32 = 0.12;
//     let z = 0.01_f64;
//
//     assert_eq!(type_of(&x), "f64".to_string());
//     println!("Success!");
// }
//
// fn type_of<T>(_: &T) -> String {
//     format!("{}", std::any::type_name::<T>())
// }

//-----------Figuring out precisions in operations---------------------

// fn main() {
//     // assert!(0.1+0.2==0.3); This would fail since the default is 64 bit float
//     // This would lead to there be a rounding error due to computation
//     // Therefore we can reduce the precision and get this to pass with f32
//     assert!(0.1_f32 + 0.2_f32 == 0.3_f32);
//     // This can also be done using the typcasting syntax of "as"
//     // assert!(0.1 as f32 + 0.2 as f32 == 0.3 as f32);
//     // The above would also work as it is a valid method of typecasting;
//     println!("Success!");
// }
//----------- Looping and creating an output through addition opns ---------

// fn main() {
//     let mut sum = 0;
//     // GOAL: Make sure that the assert works
//     for i in -3..2 {
//         sum += i;
//     }
//     println!("The sum is {}", sum);
//     assert!(sum == -5);
//     // GOAL: Print numbers from 97->122
//     for c in 'a'..'{' {
//         println!("{}", c as i32);
//     }
// }
// Learnt: that traversal of characters in ASCII works normally here
use std::ops::{Range, RangeInclusive};

fn main() {
    assert_eq!((1..5), Range { start: 1, end: 5 });
    assert_eq!((1..=5), RangeInclusive::new(1, 5));
    //In Rust (1..5) is just syntactic sugar what really happens is that a
    // struct called Range gets created along which iteration happens;
    // Similarly for (1..=5) which is inclusive iteration a struct called
    // RangeInclusive is created;

    /*
     * At this point of the exercise this is introduced to let us know
     * that there is syntactic sugar involved in this programming
     * We have yet to learn more about functions, classes, enums and structs;
     */

    println!("Success!");
}
