use assert_cmd::cargo_bin_cmd;

#[test]
fn test1() {
    let inputfile = "tests/test1.txt";
    let mut cmd = cargo_bin_cmd!("day2");
    cmd.arg(inputfile).assert().success().stdout("11\n");
}

#[test]
fn test2() {
    let inputfile = "tests/test2.txt";
    let mut cmd = cargo_bin_cmd!("day2");
    cmd.arg(inputfile).assert().success().stdout("30\n");
}

#[test]
fn test3() {
    let inputfile = "tests/test3.txt";
    let mut cmd = cargo_bin_cmd!("day2");
    cmd.arg(inputfile).assert().success().stdout("35\n");
}


#[test]
fn test1r() {
    let inputfile = "tests/test1.r.txt";
    let mut cmd = cargo_bin_cmd!("day2");
    cmd.args(&[inputfile, "-r"]).assert().success().stdout("33\n");
}

#[test]
fn test2r() {
    let inputfile = "tests/test2.r.txt";
    let mut cmd = cargo_bin_cmd!("day2");
    cmd.args(&[inputfile, "-r"]).assert().success().stdout("55\n");
}

#[test]
fn test3r() {
    let inputfile = "tests/test3.r.txt";
    let mut cmd = cargo_bin_cmd!("day2");
    cmd.args(&[inputfile, "-r"]).assert().success().stdout("103\n");
}
