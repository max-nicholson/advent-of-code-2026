use std::collections::HashMap;

pub fn solve(input: String) -> anyhow::Result<()> {
    let container_ids = input
        .lines()
        .map(|line| line.parse::<u16>())
        .collect::<Result<Vec<u16>, _>>()?;

    let count_by_container_id: HashMap<u16, u32> =
        container_ids.iter().fold(HashMap::new(), |mut acc, &curr| {
            *acc.entry(curr).or_default() += 1;

            acc
        });

    let mut sorted_count_by_container_id: Vec<_> = count_by_container_id.into_iter().collect();

    sorted_count_by_container_id.sort_by_key(|a| a.1);

    println!(
        "part 1: {}",
        sorted_count_by_container_id
            .iter()
            .rev()
            .take(3)
            .fold(1usize, |acc, (container_id, _)| acc
                * *container_id as usize)
    );

    println!(
        "part 2: {}",
        sorted_count_by_container_id
            .iter()
            .take(3)
            .fold(1usize, |acc, (container_id, _)| acc
                * *container_id as usize)
    );

    Ok(())
}
