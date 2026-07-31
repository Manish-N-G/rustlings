fn main() {
    // You can optionally experiment here.
    let mut range = 10;
    let mut opt : Vec<Option<i8>> = vec![None];

    for i in 0..=range {
        opt.push(Some(i));
    }
    println!("{opt:?}");
    while let Some(int) = opt.pop() {
        if let Some(int) = int {
            println!("pop is {int:?}, and range {}", range);
            if range != 0 { range -=1};
        }
    }
    println!("range {range}");
}

#[cfg(test)]
mod tests {
    #[test]
    fn simple_option() {
        let target = "rustlings";
        let optional_target = Some(target);

        // TODO: Make this an if-let statement whose value is `Some`.
        if let Some(word) = optional_target {
            assert_eq!(word, target);
        }
    }

    #[test]
    fn layered_option() {
        let range = 10;
        let mut optional_integers: Vec<Option<i8>> = vec![None];

        for i in 0..=range { 
            optional_integers.push(Some(i));
        }

        let mut cursor = range;

        // TODO: Make this a while-let statement. Remember that `Vec::pop()`
        // adds another layer of `Option`. You can do nested pattern matching
        // in if-let and while-let statements.
        // I dont know If I was the one who changed the implementation or not.. its not the same
        // from what the solucation provides us in the range field. 1..=range
        while let Some(integer) = optional_integers.pop() {
            if let Some(integer) = integer {
                assert_eq!(integer, cursor);
                if cursor != 0 {cursor -= 1};
            }
        } 
        assert_eq!(cursor, 0);

    }
}
