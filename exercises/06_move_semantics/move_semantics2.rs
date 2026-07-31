//fn fill_vec(vec: Vec<i32>) -> Vec<i32> { // original
fn fill_vec(vec: &[i32]) -> Vec<i32> {
    //let mut vec = vec;
    //to_owned creates a vector. its best to be use with references rather than lets say string
    //with to_string.
    // Here we create, and ownership is not transfered from vec via vec0 to v.
    let mut v = vec.to_owned();
    v.push(88);
    v
}

fn main() {
    // You can optionally experiment here.
    println!("val of vec is {:?}", fill_vec(&[21,33]) );
    //println!("val of vec is {:?}", fill_vec(&vec![22,33]) ); // this also works
}

#[cfg(test)]
mod tests {
    use super::*;

    // TODO: Make both vectors `vec0` and `vec1` accessible at the same time to
    // fix the compiler error in the test.
    #[test]
    fn move_semantics2() {
        let vec0 = vec![22, 44, 66];

        //let vec1 = fill_vec(vec0.clone()); // this works with the original 
        let vec1 = fill_vec(&vec0);

        assert_eq!(vec0, [22, 44, 66]);
        assert_eq!(vec1, [22, 44, 66, 88]);
    }
}
