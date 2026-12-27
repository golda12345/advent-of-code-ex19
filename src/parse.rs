use crate::workflow::{self, Rule};
use scan_fmt::scan_fmt;
use std::fs;
use std::io::{BufRead, BufReader};
use std::str::FromStr;
use std::{collections::HashMap, fs::File};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DataError {
    #[error("parsed data is invalid")]
    InvalidData,
    #[error("cant read the file")]
    Io(#[from] std::io::Error),
    #[error("parse error")]
    ParseError(#[from] std::num::ParseIntError),
    #[error("scan error")]
    ScanError(#[from] scan_fmt::parse::ScanError),
    #[error("workflow data error")]
    WorkflowError(#[from] workflow::DataError),
}

pub fn get_workflows(file_path: &str) -> Result<HashMap<String, Vec<workflow::Rule>>, DataError> {
    let reader = BufReader::new(File::open(file_path)?);
    let mut workflows: HashMap<String, Vec<workflow::Rule>> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        if line.trim().is_empty() {
            break;
        }

        let (workflow_name, rules_str) = scan_fmt!(&line, "{}{{{}}}", String, String)?;
        let (conditional_rules_str, final_rule) =
            rules_str.rsplit_once(',').ok_or(DataError::InvalidData)?;

        let mut rules_vec = conditional_rules_str
            .split(",")
            .map(|rule_str| {
                let (rating_name, condition, value, dest) = scan_fmt!(
                    &rule_str,
                    "{[a-z]}{/[<>]/}{d}:{}",
                    String,
                    String,
                    u32,
                    String
                )?;
                Ok(Rule::new(
                    Some(workflow::RatingName::from_str(&rating_name)?),
                    Some(workflow::Condition::from_str(&condition)?),
                    Some(value),
                    dest,
                ))
            })
            .collect::<Result<Vec<workflow::Rule>, DataError>>()?;

        // Final rule that is the "else" clause
        rules_vec.push(Rule::new(None, None, None, String::from(final_rule)));

        workflows
            .entry(workflow_name)
            .or_default()
            .extend(rules_vec);
    }

    Ok(workflows)
}

pub fn get_ratings_list(
    file_path: &str,
) -> Result<Vec<HashMap<workflow::RatingName, u32>>, DataError> {
    let file_data = fs::read_to_string(file_path)?;

    let (_, all_ratings_str) = file_data.split_once("\n\n").ok_or(DataError::InvalidData)?;

    let mut ratings_list = Vec::new();
    for ratings_str in all_ratings_str.lines() {
        let ratings_str = scan_fmt!(&ratings_str, "{{{}}}", String)?;

        let mut ratings_and_values: HashMap<workflow::RatingName, u32> = HashMap::new();
        for one_rating_str in ratings_str.split(",") {
            let (rating_name, value) = scan_fmt!(&one_rating_str, "{}={}", String, u32)?;
            ratings_and_values.insert(workflow::RatingName::from_str(&rating_name)?, value);
        }
        ratings_list.push(ratings_and_values);
    }

    Ok(ratings_list)
}
