#[allow(unused_variables)]
// fn main() {
//     let mut x:i32 = 3;
//     let _y:i32 = 2;

//     x +=2;
//     assert_eq!(x,5);
//     println!("Success!");
// }

//fn main(){
//    let x:i32 = 5;
//    {
//        let x = 12;
//        assert_eq!(x,12);
//    }

//    let x:i32 = 42;
//    println!("{}",x); // Prints "42"
//}

/**
 * Here the concept of shadowing is shown;
 * If a var is iniited in a scope then it can be reinited again and this is
 * called shadowing;
 */

// fn main() {
//     let mut x: i32 = 1;
//     x = 7;
//     //shadowing and re-binding
//     let y = 4;
//     //shadowing
//     let y = "I can also be bound to text";
//
//     println!("Success!");
// }

fn main() {
    let x = 1;
}

// exercise for learning #[allow(unused_variables)] which would suppress warnings
// from unused variables
