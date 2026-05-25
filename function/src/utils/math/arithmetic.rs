
use std::ops::Add;
use std::ops::Sub;
use std::ops::Mul;
use std::ops::Div;


pub fn add<T>(a: T, b: T) -> T
where
    T: Add<Output = T>
{
    return a + b;
}

pub fn sub<T>(a: T, b: T) -> T
where
    T: Sub<Output = T>
{
   return a - b;
}

pub fn mul<T>(a: T, b: T) -> T
where
    T: Mul<Output = T>
{
    return a * b;
}

pub fn div<T>(a: T, b: T) -> T
where
    T: Div<Output = T>,
{
    return a / b;
}


// #[derive(Debug,PartialEq)]
// pub enum Int {
//     I8(i8),
//     I16(i16),
//     I32(i32),
//     I64(i64),
// }
//
// pub fn add(a: Int, b: Int) -> Int {
//     match (a, b) {
//         (Int::I8(x), Int::I8(y)) => Int::I8(x + y),
//         (Int::I16(x), Int::I16(y)) => Int::I16(x + y),
//         (Int::I32(x), Int::I32(y)) => Int::I32(x + y),
//         (Int::I64(x), Int::I64(y)) => Int::I64(x + y),
//         _ => panic!("type mismatch"),
//     }
// }


