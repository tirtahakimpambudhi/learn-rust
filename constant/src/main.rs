
#[derive(Debug)]
struct Data {
    message : &'static str
}
const CONSTANT: &str = "constant";
static STATIC : &str = "static";

const COLORS: [&'static str; 3] = ["red", "green", "blue"];
static MY_COLORS: [&'static str; 3] = ["red", "green", "blue"];

const CONSTANT_DATA : Data = Data {
    message: "Hello, world!"
};

static MY_DATA : Data = Data {
    message: "Hello, world!"
};

fn main() {
    println!("Hello, world!");
    println!("{}", CONSTANT);
    println!("{}", STATIC);
    println!("{:#?}", COLORS);
    println!("{:#?}", MY_COLORS);
    println!("{:#?}", CONSTANT_DATA.message);
    println!("{:#?}", MY_DATA.message);
}
