mod rust_upcast_smartptr;

use rust_upcast_smartptr::*;

fn check(actual: i32, expected: i32, what: &str) {
    if actual != expected {
        panic!("{}: expected {}, got {}", what, expected, actual);
    }
}

fn main() {
    {
        let mut derived = SharedDerived::new();
        check(derived.as_SharedHolderInt().get_held(), 4, "template base");
        check(derived.as_SharedSecond().get_second(), 2, "second base");
        derived.as_SharedSecond_mut().with_mut(|second| second.set_second(20));
        check(shared_read(&derived.as_SharedSecond()), 20, "second base as shared pointer argument");

        let shared_virtual = SharedVirtual::new();
        check(shared_virtual.as_SharedTop().get_top(), 3, "virtual base");
        check(shared_virtual.as_SharedSecond().get_second(), 2, "base next to virtual base");

        let plain_base = SharedPlainBase::new();
        check(plain_base.as_SharedFirst().get_first(), 1, "base without a smart pointer");
        check(plain_base.as_SharedSecond().get_second(), 2, "base with a smart pointer");

        let plain = PlainDerived::new();
        check(plain.as_SharedFirst().get_first(), 1, "base of a class without a smart pointer");
        check(plain.as_SharedSecond(), 2, "no upcast to a smart pointer base");
        check(shared_alive_count(), 4, "objects alive");
    }
    // PlainDerived has no destructor
    check(shared_alive_count(), 1, "objects alive after drop");
}
