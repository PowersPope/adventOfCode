use clap::Parser;
use anyhow::Result;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashSet;

/// Read in the microwave instructions for the elves and return a total
#[derive(Parser, Debug)]
pub struct Args {
    /// Inpute file containing the instructions for the microwave
    #[arg(value_name="FILE", default_value="-")]
    pub file: String,

    /// This is a placeholder to do some sort of switch
    #[arg(short, long)]
    pub switch: bool,
}

pub fn open(file: &str) -> Result<Box<dyn BufRead>> {
    match file {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(file)?))),
    }
}

pub fn backspace(num: &i64) -> String {
    let mut s: String = num.to_string();
    s.pop();
    if s.is_empty() {
        s = String::from("0");
    }
    s
}

pub fn read_in_contents(file_input: &str) -> Result<i64> {
    let mut total: i64 = 0;
    let contents = open(file_input)?;
    let operons: HashSet<char> = HashSet::from(['o', 'b']);

    for line in contents.lines() {
        let line = line?;
        let items: Vec<&str> = line
            .split(['[', ']'])
            .filter(|s| !s.is_empty())
            .collect();

        for item in &items {
            let mut chars = item.chars();
            match chars.next() {
                Some('/') => {
                    let num: i64 = chars.as_str().parse().unwrap();
                    total /= num;
                    println!("divide: {total}");
                }
                Some('*') => {
                    let num: i64 = chars.as_str().parse().unwrap();
                    total *= num;
                    println!("multiply: {total}");
                }
                Some(c) if c.is_ascii_digit() && chars.count() != 0 => {
                    let num_change: Vec<&str> = item.split("->").collect();
                    total = total.to_string().replace(&num_change[0], &num_change[1]).parse().unwrap();
                    println!("Convert digit1 -> digit2: {total}");
                }
                Some(c) if c.is_ascii_digit() => {
                    if total == 0 {
                        total = c.to_digit(10).map(i64::from).expect("Not a digit between 0..9");
                    } else {
                        let mut test: String = total.to_string();
                        test.push(c);
                        total = test.parse().unwrap();
                    }
                    println!("Append or change: {total}");
                }
                Some(c) if operons.contains(&c) => {
                    let out: String = match c {
                        'o' => format!("{:o}", total),
                        'b' => backspace(&total),
                        _ => panic!("Unexepected operator: {c}"),
                    };
                    total = out.parse().unwrap();
                    println!("Oct or Backspace: {total}");
                }
                _ => {}
            }
        }
    }
    Ok(total)
}
