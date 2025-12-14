use std::time::Instant;
use rand::Rng;

struct Record {
    id: u32,
    val1: i32,
    val2: i16,
    dummy1: i16,
    dummy2: i16,
    dummy3: i32,
    dummy4: i32,
    dummy5: i32,
    dummy6: i32,
    dummy7: i32,
    dummy8: i64,
    dummy9: i64,
    dummy10: i64,
}

fn create_row_data() -> Vec<Record> {
    let mut random_generator = rand::rng();
    let mut records = vec![];
    for i in 0..10000000 {
        let record = Record {
            id: i+100,
            val1: random_generator.random_range(-10000..=10000),
            val2: random_generator.random_range(-1000..=1000),
            dummy1: random_generator.random_range(-1000..=1000),
            dummy2: random_generator.random_range(-1000..=1000),
            dummy3: random_generator.random_range(-1000..=1000),
            dummy4: random_generator.random_range(-1000..=1000),
            dummy5: random_generator.random_range(-1000..=1000),
            dummy6: random_generator.random_range(-1000..=1000),
            dummy7: random_generator.random_range(-1000..=1000),
            dummy8: random_generator.random_range(-1000..=1000),
            dummy9: random_generator.random_range(-1000..=1000),
            dummy10: random_generator.random_range(-1000..=1000),
        };
        records.push(record);
    }

    return records
}

fn create_col_data() -> (Vec<i32>, Vec<i16>) {
    let mut random_generator = rand::rng();
    let mut val1s: Vec<i32> = vec![];
    let mut val2s: Vec<i16> = vec![];
    for i in 0..10000000 {
        val1s.push(random_generator.random_range(-10000..=10000));
        val2s.push(random_generator.random_range(-1000..=1000));
    }

    return (val1s, val2s);
}

fn scan_row_data(records: Vec<Record>, look_for: i32) -> u32 {
    let mut count: u32 = 0;
    for record in records {
        if record.val1 > look_for {
            count += 1;
        }
    }

    return count
}

fn scan_borrowed_row_data(records: &Vec<Record>, look_for: i32) -> u32 {
    let mut count: u32 = 0;
    for record in records {
        if record.val1 > look_for {
            count += 1;
        }
    }
    count
}

fn scan_col_data(vals: Vec<i32>, look_for: i32) -> u32 {
    let mut count: u32 = 0;
    for val in vals {
        if val > look_for {
            count += 1;
        }
    }
    count
}

fn scan_borrowed_col_data(vals: &Vec<i32>, look_for: i32) -> u32 {
    let mut count: u32 = 0;
    for val in vals {
        if *val > look_for {
            count += 1;
        }
    }
    count
}

pub fn run() {
    let mut total_time_elapsed = 0;
    let row_data = &create_row_data();
    for index in 0..10 {
        let start = Instant::now();
        scan_borrowed_row_data(row_data, 0);
        let time_elapsed = start.elapsed().as_millis();
        println!("Time taken for row scan: {}", time_elapsed);
        total_time_elapsed += time_elapsed
    }
    println!("Total time taken for row scan: {}", total_time_elapsed);
    println!("Average taken for row scan: {}", total_time_elapsed / 10);

    total_time_elapsed = 0;
    let col_data = &create_col_data();
    for index in 0..10 {
        let start = Instant::now();
        scan_borrowed_col_data(&col_data.0, 0);
        let time_elapsed = start.elapsed().as_millis();
        println!("Time taken for column scan: {}", time_elapsed);
        total_time_elapsed += time_elapsed
    }
    println!("Total time taken for column scan: {}", total_time_elapsed);
    println!("Average taken for column scan: {}", total_time_elapsed / 10);
}