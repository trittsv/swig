mod rust_upcast;

use rust_upcast::*;

fn check(actual: i32, expected: i32, what: &str) {
    if actual != expected {
        panic!("{}: expected {}, got {}", what, expected, actual);
    }
}

fn main() {
    let mut multiple = Multiple::new();
    check(multiple.as_First().get_first(), 1, "first base");
    check(multiple.as_Second().get_second(), 2, "second base");
    check(read_second(&multiple.as_Second()), 2, "second base as argument");
    multiple.as_Second_mut().with_mut(|second| second.set_second(20));
    check(multiple.as_Second().second(), 20, "write through second base");
    check(multiple.as_First().first(), 1, "first base after write");
    check(multiple.multiple(), 3, "derived member after write");

    let more = MoreDerived::new();
    check(more.as_Multiple().multiple(), 3, "non-polymorphic multiple base");
    check(more.as_Multiple().as_Second().get_second(), 2, "base of base");

    let polymorphic = Polymorphic::new();
    check(polymorphic.as_NonPolymorphic().get_plain(), 4, "non-polymorphic base");
    check(polymorphic.get_virtual(), 5, "virtual method");

    let mut bottom = Bottom::new();
    check(bottom.as_Left().get_left(), 7, "left base");
    check(bottom.as_Right().get_right(), 8, "right base");
    check(bottom.as_Left().as_Top().get_top(), 6, "virtual base through left");
    bottom.as_Right_mut().with_mut(|right| right.as_Top_mut().with_mut(|top| top.set_top(60)));
    check(bottom.as_Left().as_Top().get_top(), 60, "virtual base is shared");

    let derived = TemplateDerived::new();
    check(derived.as_HolderInt().get_held(), 10, "template base");
    check(derived.as_First().get_first(), 1, "first base next to template base");

    check(SameDerived::new().as_one_Same().get_same(), 11, "base in another namespace");
}
