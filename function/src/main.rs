


mod utils;
mod modules;

mod input {
    use std::io::Write;

    pub fn input(input_question : &str) -> Result<String, std::io::Error> {
        let mut input = String::new();
        // Input Show
        print!("{}", input_question);

        match std::io::stdout().flush() {
            Ok(_) => {}
            Err(error) => {
                println!("error when flush stdout : {}", error.to_string());
                return Err(error);
            }
        }

        match std::io::stdin().read_line(&mut input) {
            Ok(_) => {}
            Err(error) => {
                println!("error when read input: {}", error.to_string());
                return Err(error);
            }
        };

        Ok(input.trim().to_string())
    }
}


use std::io::{self, Write};

fn main() {

    // Input Name
    let name = input::input("Name: ")
        .expect("error when reading input name");

    // Input Age
    let age: i8 = input::input("Age: ")
        .expect("error when reading input age")
        .parse()
        .expect("Invalid age");

    println!("\nThank you for taking the time");
    println!("== Information Users ==");
    println!("Name : {}", name);
    println!("Age  : {}", age);
}



mod test_arithmetic {
    use crate::utils::math::arithmetic::{add, div, sub, mul};

    #[test]
    fn test_add() {
        assert_eq!(add(1, 2), 3);
    }
    #[test]
    fn test_sub() {
        assert_eq!(sub(1, 2), -1);
    }

    #[test]
    fn test_mul() {
        assert_eq!(mul(1, 2), 2);
    }

    #[test]
    fn test_div() {
        assert_eq!(div(3.0,2.0), 1.5);
    }

    #[test]
    #[should_panic]
    fn test_div_by_zero() {
        let num_one :i8 = 4;
        let num_two :i8 = 0;
        div(num_one, num_two);
    }
}

mod test_geometric {
    use crate::utils::math::geometric::cube_volume;

    #[test]
    fn test_cube_volume() {
        assert_eq!(cube_volume(6), 216);
    }
}

mod test_utility_strings {
    use crate::utils::strings::upper_case;

    #[test]
    fn test_uppercase() {
        assert_eq!(upper_case("hello").as_str(), "HELLO");
    }
}

mod test_modules {
    use crate::modules::modules::sub_modules::sub_sub_modules::call_all_func;
    #[test]
    fn test_call_all_func() {
        call_all_func();
    }
}