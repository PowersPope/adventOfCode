use assert_cmd::cargo_bin_cmd;

#[test]
fn runs_without_failure() {
    cargo_bin_cmd!("day3")
        .arg("-")
        .assert()
        .success();
}

#[test]
fn test_all_map1() {
    let maps: Vec<String> = vec![
        "tests/inputs/map1.1.txt".to_string(),
        "tests/inputs/map1.2.txt".to_string(),
        "tests/inputs/map1.3.txt".to_string(),
        "tests/inputs/map1.4.txt".to_string(),
    ];

    for m in maps {
        cargo_bin_cmd!("day3")
            .arg(m)
            .assert()
            .success()
            .stdout("1\n");
    }
}

#[test]
fn test_all_map2() {
    let maps: Vec<String> = vec![
        "tests/inputs/map2.1.txt".to_string(),
        "tests/inputs/map2.2.txt".to_string(),
        "tests/inputs/map2.3.txt".to_string(),
        "tests/inputs/map2.4.txt".to_string(),
    ];

    for m in maps {
        cargo_bin_cmd!("day3")
            .arg(m)
            .assert()
            .success()
            .stdout("2\n");
    }
}

#[test]
fn test_map3() {
    let map = "tests/inputs/map3.txt".to_string();

    cargo_bin_cmd!("day3")
        .arg(map)
        .assert()
        .success()
        .stdout("5\n");
}

#[test]
fn test_map4() {
    let map = "tests/inputs/map4.txt".to_string();

    cargo_bin_cmd!("day3")
        .arg(map)
        .assert()
        .success()
        .stdout("30\n");
}
