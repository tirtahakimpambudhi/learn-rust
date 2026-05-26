
use std::ops::Mul;

pub fn cube_volume<T>(side : T) -> T
where
    T : Mul<Output = T> + Copy
{
    return side * side * side;
}