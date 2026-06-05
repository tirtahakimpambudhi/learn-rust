

// This is macro function for dynamic function, or metaprogramming
macro_rules! say_hello {
    () => {
        println!("Hello Guest")
    };
    ($name:expr) => {
        println!("Hello {}", $name);
    };
}

fn main() {
    println!("Hello, world!");
    say_hello!();
    say_hello!("John Doe");
    /*
        Make string with mutable and pointer
     */
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    println!("This result from input : {}", input);
}
