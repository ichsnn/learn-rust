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

    // If the instance is mutable, we can change a value by using the dot notation and assigning into a particular field.
    let mut user2 = User {
        active: false,
        email: String::from("jason@rockstar.com"),
        username: String::from("jason"),
        sign_in_count: 5,
    };

    user2.email = String::from("jason@mail.com");
    println!("{}", user2.email);

    let user3 = build_user(String::from("Rock"), String::from("Star"));
    print_user(user3);
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        // username: username,
        username,
        // email: email,
        email,
        sign_in_count: 1,
    }
}

fn print_user(user: User) {
    println!("active: {}", user.active);
    println!("name: {}", user.username);
    println!("email: {}", user.email);
    println!("sign in count: {}", user.sign_in_count);
}
