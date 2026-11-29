#[allow(unused_variables)]
#[allow(unused_assignments)]
// Destructuring using tuples
fn main() {
    let (mut x, mut y) = (1, 2);
    x += 1;
    y += 1;
    //destructuring patterns
    let (a, b);
    (a, ..) = (1, 2);
    [.., b] = [1, 2];
    assert_eq!([a, b], [1, 2]);

    println!("Success destructuring works!");
}
