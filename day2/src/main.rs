fn main() -> std::io::Result<()> {
    // Read the input file
    let contents = std::fs::read_to_string("day2/input")?;

    // Parse the input into ranges and calculate the sum of invalid IDs
    // Brute force approach :/
    let (part1, part2) = contents
        .split(',')
        .map(|content| content.split_once('-').unwrap())
        .map(|(start, end)| {
            let mut part1: u64 = 0;
            let mut part2: u64 = 0;
            for num in start.trim().parse::<u64>().unwrap()..=end.trim().parse::<u64>().unwrap() {
                let num_str: String = num.to_string();
                for i in 2..=(num_str.len() + 1) {
                    // Detect invalid IDs by checking if the number is made up of repeated sequences
                    if num_str.len() % i == 0 && num_str[..(num_str.len() / i)].repeat(i) == num_str
                    {
                        // Sequence is repeated twice
                        if i == 2 {
                            part1 += num
                        };
                        // Sequence is repeated N times
                        part2 += num;
                        break;
                    }
                }
            }
            (part1, part2)
        })
        .fold((0u64, 0u64), |(acc1, acc2), (p1, p2)| {
            (acc1 + p1, acc2 + p2)
        });
    println!("Part 1: {:?}", part1);
    println!("Part 2: {:?}", part2);

    Ok(())
}
