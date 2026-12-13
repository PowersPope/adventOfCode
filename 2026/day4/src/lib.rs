use clap::Parser;
use anyhow::Result;
use std::io::{self, BufRead, BufReader};
use std::fs::{File};
use std::collections::HashSet;
use itertools::Itertools;


#[derive(Parser, Debug)]
/// A helpful script for Elfs to determine the set of barcodes that are present in their list
pub struct Args {
    /// Barcode input file
    #[arg(value_name="FILE", default_value="-")]
    pub file: String,
}


// Read in a pass or piped file contents
// return Box becuase we dont know what the total memeber will be of BufRead
pub fn open(filename: &str) -> Result<Box<dyn BufRead>> {
    match filename {
        "-" => Ok(Box::new(BufReader::new(io::stdin()))),
        _ => Ok(Box::new(BufReader::new(File::open(filename)?))),
    }
}

// Generate a contiguous barcode
pub fn read_barcode_oneline(file: String) -> Result<String> {
    let mut barcode = String::new();
    let file_contents = open(&file)?;

    for line in file_contents.lines() {
        let line = line?;
        barcode.push_str(line.trim());
    }
    Ok(barcode)
}

// iterate through the file and determine the smallest possible sequence needed to complete that
// order
pub fn scan_barcodes(file: String) -> Result<i64> {
    let mut total: i64 = 0;
    let file_contents = open(&file)?;

    for line_result in file_contents.lines() {
        let line = line_result?;
        let barcode = line.trim_end_matches(&['\n', '\r']);
        let uniq_chars = unique_chars(&barcode)?;
        if uniq_chars.is_empty() {
            total += 1;
            continue;
        }

        let mut valid: bool = false;
        let mut k: usize = uniq_chars.len();

        let max_k = barcode.len();
        while !valid && k <= max_k {
            let small_sets = build_strings_for_testing(barcode.len(), k.clone(), &uniq_chars).unwrap();
            for seq in small_sets {
                    if determine_valid_combination(&barcode, &seq)? {
                        valid = true;
                        break;
                    }
            }

            if !valid {
             k += 1;
            }
       }
        total += k as i64;
    }

    Ok(total)
}

// Determine the set of unique chars within the string
pub fn unique_chars(barcode: &str) -> Result<HashSet<char>> {
    let unique_characters: HashSet<char> = barcode
        .chars()
        .filter(|&c| c != '?')
        .collect();
    Ok(unique_characters)
}

pub fn build_strings_for_testing(barcode_size: usize, k: usize, char_set: &HashSet<char>) -> Result<Vec<String>, &'static str> {
    if k == 0 || char_set.is_empty() {
        println!("K: {}", k);
        println!("char_set: {}", char_set.is_empty());
        return Err("k must be >= 1 and/or char_set should not be empty");
    }

    let mut chars: Vec<char> = char_set.iter().copied().collect();
    chars.sort_unstable(); // Makes the order deterministic across different runs
    
    let barcodes = std::iter::repeat_n(chars.iter().copied(), k)
        .multi_cartesian_product()
        .map(|perm| perm.into_iter().cycle().take(barcode_size).collect::<String>())
        .collect();

    Ok(barcodes)
}

// look through our outputted combinations and see if there are any redundant or repeating elements
// within them
pub fn determine_repeating_elements(input_barcode: &str) -> Result<i64> {
    let bytes = input_barcode.as_bytes();
    let len = bytes.len();

    for k in 1..=len {
        let mut slots: Vec<Option<u8>> = vec![None; k];
        let mut conflicts = false;

        for (i, &ch) in bytes.iter().enumerate() {
            if ch == b'?' {
                continue;
            }

            let slot = &mut slots[i % k];
            match *slot {
               None => *slot = Some(ch),
               Some(existing) if existing != ch => {
                conflicts = true;
                break;
               }
               Some(_) => {}
            }
        }
        if !conflicts {
            return Ok(k as i64)
        }
    }
    Ok(0)
}

// Compare the barcode vs the sequence and return true if it all matches besides '?'
pub fn determine_valid_combination(barcode: &str, seq: &str) -> Result<bool> {
    if barcode.len() != seq.len() {
        return Ok(false)
    }

    for (bc, sc) in barcode.chars().zip(seq.chars()) {
        if bc == sc || bc == '?' {
            continue;
        } else {
            return Ok(false)
        }
    }
    Ok(true)
}



#[cfg(test)]
mod tests {
   use super::*; 

   #[test]
   fn test_determine_valid_combination() -> Result<()> {
       let barcode1 = String::from("o??v???y");
       let seq1 = String::from("ovyvoovy");
       let barcode2 = String::from("??bg?v??");
       let seq2 = String::from("bvbgbvbg");
       let barcode3 = String::from("??b?????");
       let seq3 = String::from("bbbbbbbb");
       let barcode4 = String::from("???");
       let seq4 = String::from("rrr");

       let valid1 = determine_valid_combination(&barcode1, &seq1);
       let valid2 = determine_valid_combination(&barcode2, &seq2);
       let valid3 = determine_valid_combination(&barcode3, &seq3);
       let valid4 = determine_valid_combination(&barcode4, &seq4);
       assert!(valid1?, "Determine_valid_combination did not agree");
       assert!(valid2?, "Determine_valid_combination did not agree");
       assert!(valid3?, "Determine_valid_combination did not agree");
       assert!(valid4?, "Determine_valid_combination did not agree");
       Ok(())
   }

   #[test]
   fn test_barcodes() -> Result<()> {
       let barcode1 = String::from("o??v???y");
       let uniq_chars1 = unique_chars(&barcode1)?;
       let _match_seq1 = String::from("ovyvoovy");
       let mut valid1: bool = false;
       let mut k1: usize = uniq_chars1.len();

       let max_k = barcode1.len();
       while !valid1 && k1 <= max_k {
           let small_sets1 = build_strings_for_testing(barcode1.len(), k1.clone(), &uniq_chars1).unwrap();
           for seq in small_sets1 {
                   if determine_valid_combination(&barcode1, &seq)? {
                       valid1 = true;
                       break;
                   }
           }

           if !valid1 {
            k1 += 1;
           }
       }

       assert!(valid1, "Determine_valid_combination did not agree");
       Ok(())
   }
}
    
