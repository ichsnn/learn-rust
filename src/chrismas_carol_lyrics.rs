fn main() {
    let gifts = [
        "A partridge in a pear tree.",
        "Two turtle doves, and",
        "Three French hens,",
        "Four calling birds,",
        "Five gold rings,",
        "Six geese a-laying,",
        "Seven swans a-swimming,",
        "Eight maids a-milking,",
        "Nine ladies dancing,",
        "Ten lords a-leaping,",
        "Eleven pipers piping,",
        "Twelve drummers drumming,",
    ];

    let days = [
        "first", "second", "third", "fourth",
        "fifth", "sixth", "seventh", "eighth",
        "ninth", "tenth", "eleventh", "twelfth",
    ];

    for day in 0..12 {
        println!(
            "On the {} day of Christmas, my true love sent to me:",
            days[day]
        );

        for gift in (0..=day).rev() {
            if day > 0 && gift == 0 {
                println!("And {}", gifts[gift]);
            } else {
                println!("{}", gifts[gift]);
            }
        }

        println!();
    }
}
