// an example program using structs

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let scale = 2;
    let rect = Rectangle {
        width: dbg!(30 * scale),
        height: 50 * scale,
    };
    println!("Rectangle is {rect:?}");
    println!("The area of the rectangle is {}.", area(&rect));
    dbg!(&rect);
}

fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
