mod imports_a;
mod imports_b;

use imports_a::{A_MemberEnum, GlobalEnum};
use imports_b::B;

fn main() {
    let mut b = B::new();
    b.as_A_Intermediate_mut().with_mut(|a| a.as_A_mut().with_mut(|a| a.hello()));
    b.bye();

    if b.member_virtual_test(A_MemberEnum::memberenum1) != A_MemberEnum::memberenum2 {
        panic!("Test 1 failed");
    }
    if b.global_virtual_test(GlobalEnum::globalenum1) != GlobalEnum::globalenum2 {
        panic!("Test 2 failed");
    }

    imports_b::global_test_1(A_MemberEnum::memberenum1);
}
