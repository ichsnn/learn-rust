// Using Structs to Structure Related Data
// Defining and Instantiating Structs
struct User {
    active: bool,
    username: String, // we can use &str, because not lifetimes type, should have reference like String
    email: String,
    sign_in_count: u64,
}

// Creating different types with tuple structs
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

trait PrintTuple {
    fn print(&self) {}
}

impl PrintTuple for Color {
    fn print(&self) {
        println!("Color({}, {}, {})", self.0, self.1, self.2);
    }
}

impl PrintTuple for Point {
    fn print(&self) {
        println!("Point({}, {}, {})", self.0, self.1, self.2);
    }
}

struct AlwaysEqual;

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
    // print_user(user3); if we do below this will error, value used here after move, use clone instead

    let user4 = User {
        username: String::from("user4"),
        ..user3
    };
    print_user(user4);

    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    print_tuple_struct(black);
    print_tuple_struct(origin);

    // Defining Unit-Like Structs
    let subject = AlwaysEqual;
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

fn print_tuple_struct<T: PrintTuple>(value: T) {
    value.print();
}
