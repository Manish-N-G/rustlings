struct ColorRegularStruct {
    // TODO: Add the fields that the test `regular_structs` expects.
    // What types should the fields have? What are the minimum and maximum values for RGB colors?
    red: u8,
    green: u8,
    blue: u8,
}

/* TODO: Add the fields that the test `tuple_structs` expects */
struct ColorTupleStruct(u8, u8, u8);

#[derive(Debug)]
struct UnitStruct;

fn main() {
    // You can optionally experiment here.
    let p = ColorTupleStruct(3,5,1);
    println!(" struct is {}", p.1 );
    //println!(" str new {:?}", *p); // doesnt work. cannot be dereferenced
    //let ColorTupleStruct(x,y,z) = p; // this works 
    //if let (a1, p1, c1) = ColorTupleStruct(3,5,1); // this does not work as its not Option or Result
    if let ColorTupleStruct(a1, p1, c1) = ColorTupleStruct(3,5,1) { // this works but not needed as
        // it will always match
        println!("hello {a1}, {p1}, and {c1}");
    }
    let ColorTupleStruct(a1, p1, c1) = ColorTupleStruct(3,5,1);
    println!("hello2 {a1}, {p1}, and {c1}");

    match p{
        ColorTupleStruct(_,_,i) => println!("world {i}"),
    }
    let us = UnitStruct;
    println!("Unit struct test {us:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regular_structs() {
        // TODO: Instantiate a regular struct.
        let green = ColorRegularStruct{ red: 0, green: 255, blue: 0};

        assert_eq!(green.red, 0);
        assert_eq!(green.green, 255);
        assert_eq!(green.blue, 0);
    }

    #[test]
    fn tuple_structs() {
        // TODO: Instantiate a tuple struct.
        let green = ColorTupleStruct(0,255,0);

        assert_eq!(green.0, 0);
        assert_eq!(green.1, 255);
        assert_eq!(green.2, 0);
    }

    #[test]
    fn unit_structs() {
        // TODO: Instantiate a unit struct.
        let unit_struct = UnitStruct;
        let message = format!("{unit_struct:?}s are fun!");

        assert_eq!(message, "UnitStructs are fun!");
    }
}
