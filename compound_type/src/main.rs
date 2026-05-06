use std::collections::VecDeque;

fn main() {
    println!("Hello, world!");
}

fn print_type_of<T>(_: &T) {
    println!("{}", std::any::type_name::<T>());
}

#[test]
fn array() {
    const CAPACITY_NUMBERS :usize = 5;
    let numbers : [i8; CAPACITY_NUMBERS] = [1, 2, 3, 4, 5];
    assert_eq!(numbers.len(), CAPACITY_NUMBERS );
    println!("Numbers : ");
    for number in numbers {
        if number != 0 {
            println!("{}", number);
        }
    }
    println!("");

    const TOTAL_ALPHABETS :usize = 26;
    let mut alphabets :[char; TOTAL_ALPHABETS] = [' '; 26]; // this mean is fill all array item with ' ' 26 times
    alphabets[0] = 'a';
    alphabets[1] = 'b';
    alphabets[2] = 'c';
    assert_eq!(alphabets.len(), TOTAL_ALPHABETS);
    println!("Alphabets: ");
    for (index, alphabet) in alphabets.iter().enumerate() {
        if *alphabet != ' ' {
            let number = index+1;
            let alphabet_upper = alphabet.to_uppercase();
            println!("Alphabet {number} is '{alphabet_upper}'");
        }
    }

    println!("");

    const MAX_ITEMS :usize = 4;
    let items_to_sells :[[&str; MAX_ITEMS]; 3] = [
        ["Fruit", "Apple", "Banana", "Watermelon"],
        ["Food", "Fried Chicken", "Pizza", "Burger"],
        ["Drink", "Tea", "Coke", "Coffe"]
    ];
    println!("== Items To Sells ==");
    for categories in items_to_sells {
        let name :&str = categories[0];
        println!("{name} : ");
        for item in categories[1..MAX_ITEMS].iter() {
            println!("--> {item}");
        }
    }

}

#[test]
fn slice() {
    let numbers: &[i8]  = &[1, 2, 3, 4, 5];
    print_type_of(&numbers);
    println!("{}",numbers.len());
    let numbers_q1 = &numbers[0..2];
    let numbers_q2 = &numbers[3..=4];
    print_type_of(&numbers_q1);
    print_type_of(&numbers_q2);
    println!("Numbers: {:?}", numbers);
    println!("Numbers Quartile 1: {:?}", numbers_q1);
    println!("Numbers Quartile 2: {:?}", numbers_q2);

    const MAX_ITEMS :usize = 4;
    let mut items_to_sells :[[&str; MAX_ITEMS]; 3] = [
        ["Fruit", "Apple", "Banana", "Watermelon"],
        ["Food", "Fried Chicken", "Pizza", "Burger"],
        ["Drink", "Tea", "Coke", "Coffe"]
    ];

    {
        let drinks: &[[&str; MAX_ITEMS]] = &items_to_sells[2..];
        let name: &str = drinks[0][0];
        println!("{name} : ");
        for drink in drinks[0][1..MAX_ITEMS].iter() {
            println!("--> {drink}");
        }
    }


    {
        let fruits: &[[&str; MAX_ITEMS]] = &items_to_sells[..=0];
        let name: &str = fruits[0][0];
        println!("{name} : ");
        for fruit in fruits[0][1..MAX_ITEMS].iter() {
            println!("--> {fruit}");
        }
    }

    // Read Write Slice
    {
        let foods : &mut [[&str; MAX_ITEMS]] = &mut items_to_sells[1..2];
        foods[0][1] = "Pasta";
        let name: &str = foods[0][0];
        println!("{name} : ");
        for food in foods[0][1..MAX_ITEMS].iter() {
            println!("--> {food}");
        }
        // without iter
        for food in &mut foods[0][1..MAX_ITEMS] {
            *food = "Burger (Changed)";
            println!("--> {food}");
        }
    }

    // Wrong Example Cause Lifetime
    // {
    //     let mut fruits: &[[&str; MAX_ITEMS]];
    //     {
    //         let local =  [
    //             ["Fruit", "Apple", "Banana", "Watermelon"],
    //             ["Food", "Fried Chicken", "Pizza", "Burger"],
    //             ["Drink", "Tea", "Coke", "Coffe"]
    //         ];
    //         fruits = &local[..=0];
    //     }
    //     let name: &str = fruits[0][0];
    //     println!("{name} : ");
    //     for fruit in fruits[0][1..MAX_ITEMS].iter() {
    //         println!("--> {fruit}");
    //     }
    //     println!("{:?} : ", fruits);
    // }
}

#[test]
fn tuple() {
    let name_admin = "Admin Ganteng";
    let name_user = "User Ganteng";
    let mut users :[(&str, &str, i8, bool, &str);2] = [(name_admin, "admin@gmail.com", 20, false, "Administration"), (name_user, "user@gmail.com", 27, true, "Employee")];
    users[1] = (name_user, "user@gmail.com", 27, true, "Employee");
    for user in users {
        let (name, email, age, status_married, mut job) = user;
        if job != "Employee" || job != "Unemployed" {
            job = "Employee";
        }
        println!("== User Information ==");
        println!("Name : {}", name);
        println!("Email : {}", email);
        println!("Age : {}", age);
        println!("Job : {}", job);
        println!("Status Married : {}", match status_married {
            true => "Married",
            false => "Unmarried"
        });
        println!("");
    }
}

#[test]
fn vector() {
    // Defined from macro
    let mut numbers = vec![1, 2, 3, 4, 5];
    println!("{numbers:?}");
    print_type_of(&numbers);
    println!("Size : {}, Capacity : {}",numbers.len(), numbers.capacity());
    numbers.push(6);
    // After Add Value
    println!("Size : {}, Capacity : {}",numbers.len(), numbers.capacity());
    println!("{numbers:?}");
    // Remove Item with Pop and Remove method
    numbers.pop();
    println!("Size : {}, Capacity : {}",numbers.len(), numbers.capacity());
    numbers.remove(2);
    println!("Size : {}, Capacity : {}",numbers.len(), numbers.capacity());
    println!("{numbers:?}");
    numbers.shrink_to_fit(); // Or .shrink_to(4);
    println!("Size : {}, Capacity : {}",numbers.len(), numbers.capacity());
    println!("{numbers:?}");

    // Clears Numbers
    numbers.clear();
    println!("Size : {}, Capacity : {}",numbers.len(), numbers.capacity());
    println!("Vector Is {}", match numbers.is_empty() {
        true => "Empty",
        false => "Unempty",
    });
    const MAX_ITEMS :usize = 4;
    let mut items_to_sells : Vec<[&str; MAX_ITEMS]> = Vec::new();
    let mut warehouse : Vec<[&str; MAX_ITEMS]> = vec![
        ["Drink", "Tea", "Coke", "Coffe"],
        ["Fruit", "Apple", "Banana", "Watermelon"],
    ];
    let foods : [&str; MAX_ITEMS] = ["Food", "Fried Chicken", "Pizza", "Burger"];
    items_to_sells.push(foods);
    items_to_sells.append(&mut warehouse); // because out of scope and in the function must be declared mut for mutable ( write )
    println!("Before Sort : {items_to_sells:?}");
    println!("Warehouse Is {}", match warehouse.is_empty() {
        true => "Empty",
        false => "Unempty",
    });
    items_to_sells.sort();
    println!("After Sort : {items_to_sells:?}");


    // Looping vector
    // for number in numbers {
    //     println!("{number}");
    // }
    // // ownership numbers has been move to loop cannot access numbers again after this loop
    // println!("{numbers:?}");

    println!("== Items To Sells ==");
    for categories in &mut items_to_sells {
        let name :&str = categories[0];
        println!("{name} : ");

        if categories[0] == "Drink" {
            for index in 1..MAX_ITEMS {
                categories[index] = "Water";
            }
        }

        for item in categories[1..MAX_ITEMS].iter() {
            println!("--> {item}");
        }
    }

    println!("");

    // Vector Slice
    let items_to_sell_slice = &items_to_sells;
    print_type_of(&items_to_sell_slice);

    // VecDeque is vector more modern and efficient from vector normanl
    let mut drinks = VecDeque::from(items_to_sells);
    drinks.pop_back();
    drinks.pop_back();
    println!("== Drink To Sells ==");
    for drink in & drinks {
        let name :&str = drink[0];
        println!("{name} : ");

        for item in drink[1..MAX_ITEMS].iter() {
            println!("--> {item}");
        }
    }
}