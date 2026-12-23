mod rust_constructor_rename;

use rust_constructor_rename::*;

fn check(actual: i32, expected: i32, what: &str) {
    if actual != expected {
        panic!("{}: expected {}, got {}", what, expected, actual);
    }
}

fn main() {
    let text = std::ffi::CString::new("text").unwrap();
    check(Renamed::new().value(), 1, "constructor without a new name");
    check(Renamed::from_int(2).value(), 2, "renamed constructor");
    unsafe {
        check(Renamed::from_text(text.as_ptr() as *mut _).value(), 3, "renamed overloaded constructor");
        check(Renamed::from_text_1(text.as_ptr() as *mut _, 4).value(), 4, "second renamed overloaded constructor");
    }
    check(WrappedInt::new(6).value(), 6, "constructor of a template class");
}
