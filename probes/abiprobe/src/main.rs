//! Checks that Rust and the platform's C compiler agree on structs returned
//! and passed by value. Prints one line per check and the number that failed.

#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S1 { a: u8 }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S2 { a: u16 }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S3 { a: u8, b: u8, c: u8 }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S4 { a: u32 }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S5 { a: [u8; 5] }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S6 { a: u16, b: u16, c: u16 }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S7 { a: [u8; 7] }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S8 { a: u32, b: u32 }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S8d { d: f64 }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S8f { a: f32, b: f32 }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S4f { a: f32 }
#[repr(C)] #[derive(Debug, PartialEq, Clone, Copy)] pub struct S12 { a: u32, b: u32, c: u32 }

extern "C" {
    fn c_ret1() -> S1;
    fn c_ret2() -> S2;
    fn c_ret3() -> S3;
    fn c_ret4() -> S4;
    fn c_ret5() -> S5;
    fn c_ret6() -> S6;
    fn c_ret7() -> S7;
    fn c_ret8() -> S8;
    fn c_ret8d() -> S8d;
    fn c_ret8f() -> S8f;
    fn c_ret4f() -> S4f;
    fn c_ret12() -> S12;
    fn c_arg3(x: u32, s: S3, y: u32) -> u32;
    fn c_arg8(x: u32, s: S8, y: u32) -> u32;
    fn c_arg12(x: u32, s: S12, y: u32) -> u32;
    fn c_calls_rust() -> u32;
}

#[no_mangle] pub extern "C" fn rust_ret1() -> S1 { S1 { a: 0xA1 } }
#[no_mangle] pub extern "C" fn rust_ret3() -> S3 { S3 { a: 0xA1, b: 0xA2, c: 0xA3 } }
#[no_mangle] pub extern "C" fn rust_ret5() -> S5 { S5 { a: [0xB1, 0xB2, 0xB3, 0xB4, 0xB5] } }
#[no_mangle] pub extern "C" fn rust_ret7() -> S7 { S7 { a: [0xC1, 0xC2, 0xC3, 0xC4, 0xC5, 0xC6, 0xC7] } }
#[no_mangle] pub extern "C" fn rust_ret8() -> S8 { S8 { a: 0xDEADBEEF, b: 0x01020304 } }
#[no_mangle] pub extern "C" fn rust_ret8d() -> S8d { S8d { d: 2.5 } }
#[no_mangle] pub extern "C" fn rust_ret12() -> S12 { S12 { a: 7, b: 8, c: 9 } }
#[no_mangle] pub extern "C" fn rust_arg8(x: u32, s: S8, y: u32) -> u32 { x + s.a + s.b + y }

fn check<T: std::fmt::Debug + PartialEq>(failed: &mut u32, name: &str, got: T, want: T) {
    if got == want {
        println!("ok    {name}");
    } else {
        *failed += 1;
        println!("WRONG {name}: got {got:x?}, expected {want:x?}");
    }
}

fn main() {
    let mut failed = 0;
    let f = &mut failed;
    // SAFETY: the functions are defined in abi.c with these signatures.
    unsafe {
        check(f, "C returns 1 byte", c_ret1(), S1 { a: 0x11 });
        check(f, "C returns 2 bytes", c_ret2(), S2 { a: 0x1122 });
        check(f, "C returns 3 bytes", c_ret3(), S3 { a: 0x11, b: 0x22, c: 0x33 });
        check(f, "C returns 4 bytes", c_ret4(), S4 { a: 0x11223344 });
        check(f, "C returns 5 bytes", c_ret5(), S5 { a: [0x11, 0x22, 0x33, 0x44, 0x55] });
        check(f, "C returns 6 bytes", c_ret6(), S6 { a: 0x1122, b: 0x3344, c: 0x5566 });
        check(f, "C returns 7 bytes", c_ret7(), S7 { a: [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77] });
        check(f, "C returns 8 bytes", c_ret8(), S8 { a: 0x11223344, b: 0x55667788 });
        check(f, "C returns a double in a struct", c_ret8d(), S8d { d: 1.5 });
        check(f, "C returns two floats in a struct", c_ret8f(), S8f { a: 1.5, b: -2.25 });
        check(f, "C returns a float in a struct", c_ret4f(), S4f { a: 3.75 });
        check(f, "C returns 12 bytes", c_ret12(), S12 { a: 1, b: 2, c: 3 });
        check(f, "C takes 3 bytes", c_arg3(1000, S3 { a: 1, b: 2, c: 3 }, 50), 1056);
        check(f, "C takes 8 bytes", c_arg8(1000, S8 { a: 100, b: 20 }, 3), 1123);
        check(f, "C takes 12 bytes", c_arg12(1000, S12 { a: 100, b: 20, c: 3 }, 4000), 5123);
        check(f, "C calls Rust (bit set per failure)", c_calls_rust(), 0);
    }
    println!("{failed} failed");
    std::process::exit(if failed == 0 { 0 } else { 5 });
}
