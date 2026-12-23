mod rust_constants;

use rust_constants::*;

fn check_flag(flag: Flags, value: i32) {
    if flag.value() != value || flag_value(flag) != value {
        panic!("{:?}: expected {}, got {} and {}", flag, value, flag.value(), flag_value(flag));
    }
    if Flags::from_i32(value) != Some(flag) {
        panic!("{:?} is not found by its value", flag);
    }
}

fn main() {
    assert_eq!(PLAIN_STRING, "plain");
    assert_eq!(QUOTED_STRING, "a \"quoted\"\\\n");
    assert_eq!(OCTAL, 8);
    assert_eq!(UNSIGNED_LITERAL, 4000000000);
    assert_eq!(FLOAT_LITERAL, 1.5);
    assert_eq!(LEADING_POINT, 0.25);
    assert_eq!(LETTER as u8, b'x');
    assert_eq!(SHIFTED, 16);
    assert!(LESS);
    assert_eq!(Limits::LIMIT, 7);

    check_flag(Flags::None, 0);
    check_flag(Flags::First, 1);
    check_flag(Flags::Second, 2);
    check_flag(Flags::Both, 3);
    check_flag(Flags::Third, 4);
    check_flag(Flags::Next, 5);
    check_flag(Flags::Alias, 2);
    check_flag(Flags::Inverted, -2);
    check_flag(Flags::Letter, 120);
    check_flag(Flags::AfterSkipped, 201);
    assert_eq!(second_flag(), Flags::Second);
    assert_eq!(Flags::from_i32(200), None);

    assert_eq!(UnnamedFirst, 0);
    assert_eq!(UnnamedSecond, 1);
    assert_eq!(UnnamedShifted, 32);
    assert_eq!(UnnamedLast, 33);

    let error = try_throw_int().unwrap_err();
    assert!(error.to_string().contains("value: 7"), "{}", error);
    let error = try_throw_text().unwrap_err();
    assert!(error.to_string().contains("text"), "{}", error);
    assert!(try_throw_object().is_err());
}
