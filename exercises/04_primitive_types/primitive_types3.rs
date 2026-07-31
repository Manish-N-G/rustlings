fn main() {
    // TODO: Create an array called `a` with at least 100 elements in it.
    //let a: [u16; 100] = [69; 100];
    let a: [&str; 100] = ["hello there"; 100];
    // both work.

    if a.len() >= 100 {
        println!("Wow, that's a big array!");
    } else {
        println!("Meh, I eat arrays like that for breakfast.");
        panic!("Array not big enough, more elements needed");
    }
}
