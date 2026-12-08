use assert_cmd::cargo_bin_cmd;
use day3::{store_tree_locations, count_squares, count_rotated_squares};
use std::collections::HashMap;
use ndarray::{array, Array};

#[cfg(test)]
mod tests {
     use super::*;

    #[test]
    fn runs_without_failure() {
        cargo_bin_cmd!("day3")
            .arg("-")
            .assert()
            .success();
    }

    #[test]
    fn test_hashmap() {
        let map: HashMap<u64, Vec<u64>> = HashMap::from([
            (0, vec![0, 4]),
            (4, vec![0, 4]),
        ]);

        let read_map = store_tree_locations("tests/inputs/map1.1.txt".to_string())
            .expect("store_tree_locations should succeed on valid test input map1.1.txt");

        assert_eq!(read_map, map);
    }

    #[test]
    fn test_map1_4() {
        let expected = 1;
        let read_map = store_tree_locations("tests/inputs/map1.4.txt".to_string())
            .expect("Map 1.4 failed to read");
        let output = count_squares(&read_map);

        assert_eq!(output, expected);
    }

    #[test]
    fn test_map1_1() {
        let expected = 1;
        let read_map = store_tree_locations("tests/inputs/map1.1.txt".to_string())
            .expect("Map 1.1 failed to read");
        let output = count_squares(&read_map);
        assert_eq!(output, expected);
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
}

#[test]
fn rotation_maps_1square() {
    let maps: Vec<String> = vec![
        "tests/inputs/rotation_map_1.txt".to_string(),
        "tests/inputs/rotation_map_2.txt".to_string(),
        "tests/inputs/rotation_map_3.txt".to_string(),
        "tests/inputs/rotation_map_4.txt".to_string(),
    ];
    
    for map in maps {
        cargo_bin_cmd!("day3")
            .args(&[map, "-r".to_string()])
            .assert()
            .success()
            .stdout("1\n");
    }
}
