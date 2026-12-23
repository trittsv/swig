mod rust_numinputs;

use rust_numinputs::*;

fn check(actual: i32, expected: i32, what: &str) {
    if actual != expected {
        panic!("{}: expected {}, got {}", what, expected, actual);
    }
}

fn main() {
    check(ignored_function(1, 2), 172, "function");
    let ignoring = Ignoring::new(3);
    check(ignoring.value(), 10, "constructor");
    check(ignoring.method(1, 2), 172, "method");
    check(ignoring.only(), 7, "method without inputs");
    check(ignoring.two(), 75, "method with two ignored parameters");
    check(ignoring.pair(3, 4), 34, "multi-argument typemap");
    check(Ignoring::static_method(3), 53, "static method");
}
