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

// fn main() {
//     let x = 1;
// }

// exercise for learning #[allow(unused_variables)] which would suppress warnings
// from unused variables

// fn main() {
//     let x: i32 = 5;
//     let mut y = 5;
//     y = x;
//
//     let z = 10;
//     println!("Success!");
// }
//
/*
 * You can use the ** as ** keyword for typecasting;
 * You can use this for narrowing and widening typecasting;
 * It is also used for importing a function from a lib using an alias
 * this behaviour is similar to python;
 */
// fn main() {
//     let v: u16 = 38_u8 as u16;
//
//     println!("Success!");
// }

// fn main() {
//     let x: i32 = 5;
//     assert_eq!("i32".to_string(), type_of(&x));
//     println!("Success!");
// }
//
// fn type_of<T>(_: &T) -> String {
//     format!("{}", std::any::type_name::<T>())
// }

/*
 * Test for seeing if number concepts are understood or not
 */

fn main() {
    let v1: u16 = 251_u16 + 8; //Type is inferred for 8 as 8_u16
                               /*
                                * We are taking u_16 here since u8 can hold max POSITIVE of 255
                                */
    let v2 = i16::checked_add(251, 8).unwrap();
    println!("{},{}", v1, v2);
}
