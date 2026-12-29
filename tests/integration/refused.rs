//! Calls that do not compile, each with what the compiler says about it.

#[test]
fn a_refused_call_states_its_reason() {
    trybuild::TestCases::new().compile_fail("tests/integration/refused/*.rs");
}
