fn main() {
    println!("Operators!");
}


#[cfg(test)]
mod operators {
    const NUMBER_ONE :i8 = 10;
    const NUMBER_TWO :i8 = 5;


    #[test]
    fn add() {
        println!("Operators Addition!");
        let add_result = NUMBER_ONE + NUMBER_TWO;
        println!("Number of operators add: {NUMBER_ONE} + {NUMBER_TWO}");
        println!("Result: {add_result}");
        assert_eq!(NUMBER_ONE + NUMBER_TWO, add_result);
    }

    #[test]
    fn sub() {
        println!("Operators Subtraction!");
        let sub_result = NUMBER_ONE - NUMBER_TWO;
        println!("Number of operators sub: {NUMBER_ONE} - {NUMBER_TWO}");
        println!("Result: {sub_result}");
        assert_eq!(NUMBER_ONE - NUMBER_TWO, sub_result);
    }

    #[test]
    fn multiple() {
        println!("Operators Multiplication!");
        let multiple_result = NUMBER_ONE * NUMBER_TWO;
        println!("Number of operators multiplication: {NUMBER_ONE} * {NUMBER_TWO}");
        println!("Result: {multiple_result}");
        assert_eq!(NUMBER_ONE * NUMBER_TWO, multiple_result);
    }

    #[test]
    fn division() {
        println!("Operators Division!");
        let division_result = NUMBER_ONE / NUMBER_TWO;
        println!("Number of operators division: {NUMBER_ONE} / {NUMBER_TWO}");
        println!("Result: {division_result}");
        assert_eq!(NUMBER_ONE / NUMBER_TWO, division_result);
    }

    #[test]
    fn boolean() {
        println!("Operators Boolean!");
        let equal_result = -NUMBER_ONE == NUMBER_TWO;
        println!("Result: {equal_result}");
        assert!(!equal_result);
        let not_equal_result = NUMBER_ONE != NUMBER_TWO;
        println!("Result: {not_equal_result}");
        assert!(not_equal_result);
        let greater_equal_than_result = NUMBER_ONE >= NUMBER_TWO;
        println!("Result: {greater_equal_than_result}");
        assert!(greater_equal_than_result);
        let less_equal_than_result = NUMBER_ONE <= NUMBER_TWO;
        println!("Result: {less_equal_than_result}");
        assert!(!less_equal_than_result);
        let not_result = !(NUMBER_ONE == NUMBER_TWO && NUMBER_ONE != NUMBER_TWO) || NUMBER_ONE != NUMBER_TWO;
        println!("Result: {not_result}");
    }
}
