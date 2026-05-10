use std::thread::sleep;
use std::time::Duration;

fn main() {
    let mut i = 0;
    let max = 5;

    while i < max {
        println!("Value: {i}");
        i += 1;

        sleep(Duration::from_secs(1));
        println!("After 1s -> Value: {i}");
    }
}

fn determine_grade(score :i8) -> &'static str {
    return if score <= 100 && score > 90 {
        "A"
    } else if score <= 90 && score > 70 {
        "B"
    } else if score <= 70 && score > 50 {
        "C"
    } else if score <= 50 && score > 20 {
        "D"
    } else {
        "E"
    };
}

#[test]
fn if_condition() {
    let score :i8 = 100;
    if score <= 100 && score > 90{
        println!("Your Grade Is A")
    }
    if score <= 90 && score > 70{
        println!("Your Grade Is B")
    }
    if score <= 70 && score > 50 {
        println!("Your Grade Is C")
    }
    if score <= 50 && score > 20{
        println!("Your Grade Is D")
    }
    if score <= 20 {
        println!("Your Grade Is E")
    }
}

#[test]
fn if_else_condition() {
    let score :i8 = 20;
    if score <= 100 && score > 90{
        println!("Your Grade Is A")
    } else if score <= 90 && score > 70{
        println!("Your Grade Is B")
    } else if score <= 70 && score > 50 {
        println!("Your Grade Is C")
    } else if score <= 50 && score > 20{
        println!("Your Grade Is D")
    } else {
        println!("Your Grade Is E")
    }
}

#[test]
fn let_if_condition() {
    let score :i8 = 20;
    let grade :&str = if score <= 100 && score > 90{
        "A"
    } else if score <= 90 && score > 70{
        "B"
    } else if score <= 70 && score > 50 {
        "C"
    } else if score <= 50 && score > 20{
        "D"
    } else {
        "E"
    };
    println!("Grade: {grade}");
}

#[test]
fn while_condition() {
    struct TestsCases <'lifetime>{
        name : &'lifetime str,
        score: i8,
        expected_grade: &'lifetime str,
    }
    let tests_cases:[TestsCases;3] = [
        TestsCases {
            name: "Must Be Grade A",
            score: 95,
            expected_grade: "A",
        },
        TestsCases {
            name: "Must Be Grade B",
            score: 86,
            expected_grade: "B",
        },
        TestsCases {
            name: "Must Be Grade C (Six - Seven)",
            score: 67,
            expected_grade: "C",
        }
    ];
    let mut index :usize = 0;
    while index < tests_cases.len() {
        println!("Tests Case #{}", index+1);
        println!("# {}", tests_cases[index].name);
        assert_eq!(tests_cases[index].expected_grade, determine_grade(tests_cases[index].score));
        index += 1;
    }
}

#[test]
fn while_triangle() {
    let max :i8 = 10;
    let mut index_out_triangle_right = 0;
    while index_out_triangle_right < max {
        let mut inner_triangle_right :i8 = 0;
        index_out_triangle_right += 1;
        while inner_triangle_right < index_out_triangle_right {
            print!("*");
            inner_triangle_right += 1;
        }
        println!();
    }

    let min :i8 = 0;
    let mut index_out_triangle_right_down :i8 = 10;
    while min < index_out_triangle_right_down {
        let mut inner_triangle_right :i8 = 0;
        index_out_triangle_right_down -= 1;
        while inner_triangle_right < index_out_triangle_right_down {
            print!("*");
            inner_triangle_right += 1;
        }
        println!();
    }
    println!();


    let max :i8 = 10;
    let mut index_out_triangle_right = 0;
    while index_out_triangle_right < max {
        let mut inner_triangle_right :i8 = 0;
        index_out_triangle_right += 1;
        while inner_triangle_right < index_out_triangle_right {
            print!(" ");
            inner_triangle_right += 1;
        }
        println!();
    }

    let height: i8 = 10;
    let mut row: i8 = 1;

    while row <= height {
        let mut space: i8 = height - row;
        while space > 0 {
            print!(" ");
            space -= 1;
        }

        let mut star: i8 = 0;
        while star < row {
            print!("*");
            star += 1;
        }

        println!();
        row += 1;
    }
}

#[test]
fn loop_condition() {
    let words :[&str; 6] = ["J", "E", "W", "I", "S", "H"];
    let mut index : usize = 0;
    let mut word  = String::with_capacity(words.len());
    loop {
        word.push_str(words[index]);
        index = index + 1;
        if word == "JEWISH" {
            println!("{} 🧃", word);
            break;
        }
    }

    let mut i = 0;
    let max = 9;

    'mainLoop: loop {
        i += 1;
        let mut j = 0;
        loop {
            if i > max {
                break 'mainLoop;
            }
            j += 1;
            if j > i {
                break;
            }
            print!("{i} ");
        }
        println!();
    }
}

#[test]
fn let_loop_condition() {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };
    println!("Result: {}", result);
}

#[test]
fn for_in_condition() {
    #[derive(Debug, Clone)]
    enum Gender {
        Male,
        Female,
    }

    #[derive(Debug, Clone)]
    struct BioData {
        name: String,
        age: i8,
        gender: Gender,
    }


    struct BioDatas {
        datas: [BioData;3],
        index: usize
    }

    impl Iterator for BioDatas {
        type Item = BioData;

        fn next(&mut self) -> Option<Self::Item> {
            if self.index >= self.datas.len() {
                None
            } else {
                let item = self.datas[self.index].clone();
                self.index += 1;
                Some(item)
            }
        }
    }
    let bios = BioDatas {
        datas: [
            BioData {
                name: "Andi".to_string(),
                age: 20,
                gender: Gender::Male,
            },
            BioData {
                name: "Siti".to_string(),
                age: 22,
                gender: Gender::Female,
            },
            BioData {
                name: "Budi".to_string(),
                age: 25,
                gender: Gender::Male,
            },
        ],
        index: 0,
    };

    for bio in bios {
        println!("Name : {}", bio.name);
        println!("Age : {}", bio.age);
        println!("Gender : {:?}", bio.gender);
        println!();
    }

    for i in ["hello", "world"] {
        print!("{i} ");
    }
    for i in 0..5 {
        println!("{i}");
    }
    'loopLabel: for i in 0..=5 {
        if i > 3 {
            println!("perulangan dihentikan paksa pada iterasi {i}");
            break 'loopLabel;
        }

        println!("{i}");
    }
}