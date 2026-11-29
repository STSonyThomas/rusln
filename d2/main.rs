fn main() {
    let v = 1024 + 0xff + 0o77 + 0b11111111;
    println!("value is {}", v);
    assert!(v == 1597);

    println!("Success!");
}
