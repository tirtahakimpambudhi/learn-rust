fn main() {
    // Integer
    // Each signed variant can store numbers from −(2^n − 1) to 2^n − 1 − 1 inclusive,
    // where n is the number of bits that variant uses. So an i8 can store numbers from −(2^7) to 2^7 − 1,
    // which equals −128 to 127. Unsigned variants can store numbers from 0 to 2^n − 1, so a u8 can store numbers from 0 to 2^8 − 1, which equals 0 to 255.
    // Integer bits 8 - 128
    println!("Signed Number");
    let (int8, int16, int32, int64) : (i8, i16, i32, i64) = ((i8::MAX / 2), (i16::MAX / 2), (i32::MAX / 2), (i64::MAX / 2));
    println!("int8: {}", int8);
    println!("int16: {}", int16);
    println!("int32: {}", int32);
    println!("int64: {}", int64);
    println!("Unsigned Number");
    let (uint8, uint16, uint32, uint64) : (u8, u16, u32, u64) = ((u8::MAX / 2), (u16::MAX / 2), (u32::MAX / 2), (u64::MAX / 2));
    println!("uint8: {}", uint8);
    println!("uint16: {}", uint16);
    println!("uint32: {}", uint32);
    println!("uint64: {}", uint64);
    // Floating
    let (float32_max, float32_min) : (f32,f32) = (f32::MAX, f32::MIN);
    println!("float32_max: {}", float32_max);
    println!("float32_min: {}", float32_min);
    // Print n digit {:.n}
    println!("float32_max: {:.5}", float32_max);
    // Boolean
    let mut boolean :bool = true;
    println!("bool: {}", boolean);
    boolean = false;
    println!("bool: {}", boolean);
    // Char
    let emoticon = '😂';
    println!("emoticon char: {}", emoticon);
    // Pointer Float
    let ptr_float32 : &f32 = &12.34;
    println!("ptr_float32: {}", ptr_float32);
}
