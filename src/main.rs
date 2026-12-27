mod parse;
mod workflow;

fn main() -> anyhow::Result<()> {
    let workflows = parse::get_workflows("input.txt")?;
    let ratings_list: Vec<std::collections::HashMap<workflow::RatingName, u32>> =
        parse::get_ratings_list("input.txt")?;

    let mut result_sum = 0;
    for rating_map in ratings_list.iter() {
        let mut next_dest = String::from("in"); // Starting workflow
        while next_dest != "A" && next_dest != "R" {
            for rule in &workflows[&next_dest] {
                if rule.should_jump_to_dest(rating_map) {
                    next_dest = rule.dest.clone();
                    break;
                }
            }
        }

        if next_dest == "A" {
            result_sum += rating_map.values().sum::<u32>();
        }
    }

    dbg!(result_sum);

    Ok(())
}
