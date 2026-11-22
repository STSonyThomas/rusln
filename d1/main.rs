// fn main() {
//     let mut x:i32 = 3;
//     let _y:i32 = 2;

//     x +=2;
//     assert_eq!(x,5);
//     println!("Success!");
// }


fn main(){
    let x:i32 = 5;
    {
        let x = 12;
        assert_eq!(x,12);
    }

    let x:i32 = 42;
    println!("{}",x); // Prints "42"
}

/**
 * Here the concept of shadowing is shown;
 * If a var is iniited in a scope then it can be reinited again and this is
 * called shadowing;
 */
