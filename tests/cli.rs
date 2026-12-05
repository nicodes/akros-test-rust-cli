use std::process::Command;

#[test]
fn prints_a_decimal_value() {
    let output = Command::new(env!("CARGO_BIN_EXE_akros-fixture"))
        .arg("72")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(output.stdout, b"72\n");
}

#[test]
fn refuses_an_invalid_value() {
    let output = Command::new(env!("CARGO_BIN_EXE_akros-fixture"))
        .arg("example")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(64));
}
