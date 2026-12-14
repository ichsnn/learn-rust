// Using Structs to Structure Related Data

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    let user1 = User {
        active: true,
        email: String::from("lucia@caminos.com"),
        username: String::from("caminosLucia"),
        sign_in_count: 10,
    };

    println!("{}", user1.username);
}
