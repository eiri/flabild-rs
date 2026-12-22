#![cfg(feature = "cli")]

use std::process::Command;

#[test]
fn json_output() {
    for (flag, count) in [("-j", 0), ("--json", 1), ("-j", 3)] {
        let output = Command::new(env!("CARGO_BIN_EXE_flabild"))
            .args([flag, "-n", &count.to_string()])
            .output()
            .unwrap();

        assert!(output.status.success());
        let words: Vec<String> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(words.len(), count);
    }
}
