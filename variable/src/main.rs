// Rust Compiler doesnt check overflow integer when compile with flags --release

fn main() {
    // Type Inference or Implicit Type
    {
        // Immutable Variable
        // Mutable Variable
        let ( immutable_var, mut able_var ) = ("immutable_var", String::from("mutable"));
        able_var = immutable_var.to_owned() + " " + &able_var;
        println!("Immutable Variable: {}\nMutable Variable: {}", immutable_var, able_var);
    }
    // Manifest Type or Explicit Type
    // Integer
    // Each signed variant can store numbers from −(2n − 1) to 2n − 1 − 1 inclusive,
    // where n is the number of bits that variant uses. So an i8 can store numbers from −(27) to 27 − 1,
    // which equals −128 to 127. Unsigned variants can store numbers from 0 to 2n − 1, so a u8 can store numbers from 0 to 28 − 1, which equals 0 to 255.
    // Integer bits 8 - 128
    let (mut unsigned_number, mut number) : (u8, i8) = (2, 3); // Range number 0 - 255 cause ( 2^8 - 1) for signed integer
    unsigned_number = unsigned_number + 1;
    println!("Unsigned Number : {}", unsigned_number);

    number = number + 1;
    println!("Number : {}", number);
    println!("Unsigned Number : {}", unsigned_number);

    let ( number_unsigned, number_signed) = (2_i8, 3_u8);
    println!("Number Unsigned : {}", number_unsigned);
    println!("Number Signed : {}", number_signed);

    // Shadowing Variable
    let x = 5;
    println!("x: {}", x); // hasilnya => x: 5

    let x = x + 1;
    println!("x: {}", x); // hasilnya => x: 6

    // Unused Variable
    let _unused_var = '😊';
    println!("unused_var: {}", _unused_var);
}
