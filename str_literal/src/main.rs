fn main() {
    let string :&str = "Hello, world!";
    let mut message :&str = "Hello, world!";
    message = "Halo!, Dunia!!";
    let mut greeting: &str = concat!("Hello, ", "world", "!");
    let string_multiline :&str = "
    Hello, world!\
    \nExample String Multiline
    Hello, world!";
    let raw_string :&str = r#"
        {
            "message": "Hello, world!",
        }
    "#;
    println!("{}", string);
    println!("{}", message);
    println!("{}", greeting);
    println!("{}", string_multiline);
    println!("{}", raw_string);
}
