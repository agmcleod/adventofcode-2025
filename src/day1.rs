fn solver(direction: char, dial: &mut i32, amount: i32) -> (i32, bool) {
    let mut zero_count = 0;
    let amount = amount % 100;

    if direction == 'L' {
        *dial -= amount;
    } else if direction == 'R' {
        *dial += amount;
    } else {
        panic!("Could not understand direction: {}", direction);
    }

    let mut wrapped_around = false;
    if *dial < 0 {
        *dial += 100;
        wrapped_around = true;
    }

    if *dial > 99 {
        *dial -= 100;
        wrapped_around = true;
    }

    if *dial == 0 {
        zero_count += 1;
    }

    (zero_count, wrapped_around)
}

pub fn solve_p1(input: &str) {
    let mut dial = 50;

    let mut zero_count = 0;
    for line in input.lines() {
        let direction = line.chars().next().unwrap();
        let amount: i32 = line
            .get(1..)
            .unwrap()
            .parse()
            .expect("Could not parse to number");

        let (zero_counts, _) = solver(direction, &mut dial, amount);
        zero_count += zero_counts;
    }

    println!("Sol: {}", zero_count);
}

pub fn solve_p2(input: &str) {
    let mut dial = 50;

    let mut zero_count = 0;
    for line in input.lines() {
        let direction = line.chars().next().unwrap();
        let amount: i32 = line
            .get(1..)
            .unwrap()
            .parse()
            .expect("Could not parse to number");

        zero_count += amount / 100;
        let current_dial = dial;
        let (counts, wrapped_around) = solver(direction, &mut dial, amount);
        zero_count += counts;
        if wrapped_around && dial != 0 && current_dial != 0 {
            zero_count += 1;
        }
    }

    println!("Sol: {}", zero_count);
}
