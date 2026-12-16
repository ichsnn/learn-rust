// an example program using structs

fn main() {
    let rect = (30, 50);
    eprintln!("The area of the rectangle is {}.", area(rect));
}

fn area(dimensions: (u32, u32)) -> u32 {
    dimensions.0 * dimensions.1
}
