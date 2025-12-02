use std::{
    fs::File,
    io::{BufRead, BufReader},
};

struct Password {
    position: usize,
    clicks_end_rotation: usize,
    clicks_during_rotation: usize,
}

impl std::default::Default for Password {
    fn default() -> Self {
        Password {
            position: 50,
            clicks_end_rotation: 0,
            clicks_during_rotation: 0,
        }
    }
}

impl Password {
    fn rotation(mut self, instruction: &str) -> Self {
        // Parse instruction
        let (direction, amount) = instruction.split_at(1);
        let amount: usize = amount.parse().expect("Invalid number in instruction");


        let normalized_amount = amount % 100;
        let mut clicks_during_rotation = amount / 100;
        let new_position: usize;

        match direction {
            "R" => {
                new_position = (self.position + normalized_amount) % 100;
                if new_position != 0 && self.position != 0 && new_position < self.position {
                    clicks_during_rotation += 1;
                }
            }
            "L" => {
                if self.position < normalized_amount {
                    new_position = 100 + self.position - normalized_amount;
                } else {
                    new_position = self.position - normalized_amount;
                }
                if new_position != 0 && self.position != 0 && new_position > self.position {
                    clicks_during_rotation += 1;
                }
            }
            _ => unreachable!("Invalid instruction"),
        }
        println!(
            "Prev position: {:>3}, Direction: {}, Amount: {:>3}, New position: {:>3}, Clicks during rotation: {}",
            self.position, direction, amount, new_position, clicks_during_rotation 
        );

        self.position = new_position;
        if self.position == 0 {
            self.clicks_end_rotation += 1;
        }
        self.clicks_during_rotation += clicks_during_rotation;
        self
    }
}

fn main() -> std::io::Result<()> {
    // Read the input file
    let file = File::open("day1/input")?;
    let reader = BufReader::new(file);

    // Process each instruction
    let mut password = Password::default();
    for line in reader.lines() {
        let instruction = line?;
        password = password.rotation(&instruction);
    }

    println!(
        "Number of clicks at end of rotation: {}",
        password.clicks_end_rotation
    );
    println!(
        "Number of clicks during rotation: {}",
        password.clicks_during_rotation
    );
    println!(
        "Total number of clicks: {}",
        password.clicks_end_rotation + password.clicks_during_rotation
    );

    Ok(())
}
