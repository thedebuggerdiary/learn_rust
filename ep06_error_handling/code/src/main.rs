use thiserror::Error;

// --- Custom error type via thiserror ---

#[derive(Debug, Error)]
enum ParseError {
    #[error("input is empty")]
    EmptyInput,

    #[error("missing required field: {0}")]
    MissingField(String),

    #[error("field '{field}' contains invalid number '{value}'")]
    InvalidNumber { field: String, value: String },

    #[error("wrong number of fields: expected {expected}, got {got}")]
    WrongFieldCount { expected: usize, got: usize },
}

// --- Data model ---

#[derive(Debug)]
struct Record {
    id:     u32,
    name:   String,
    score:  f64,
}

// --- Parsing functions ---

fn parse_record(line: &str) -> Result<Record, ParseError> {
    if line.trim().is_empty() {
        return Err(ParseError::EmptyInput);
    }

    let fields: Vec<&str> = line.split(',').map(str::trim).collect();

    if fields.len() != 3 {
        return Err(ParseError::WrongFieldCount {
            expected: 3,
            got: fields.len(),
        });
    }

    let id = fields[0].parse::<u32>().map_err(|_| ParseError::InvalidNumber {
        field: "id".to_string(),
        value: fields[0].to_string(),
    })?;

    let name = fields[1].to_string();
    if name.is_empty() {
        return Err(ParseError::MissingField("name".to_string()));
    }

    let score = fields[2].parse::<f64>().map_err(|_| ParseError::InvalidNumber {
        field: "score".to_string(),
        value: fields[2].to_string(),
    })?;

    Ok(Record { id, name, score })
}

fn load_records(data: &str) -> Result<Vec<Record>, ParseError> {
    let mut records = Vec::new();

    for line in data.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let record = parse_record(line)?;  // ? propagates ParseError up
        records.push(record);
    }

    Ok(records)
}

// --- Demo of Result combinators ---

fn find_top_scorer(records: &[Record]) -> Option<&Record> {
    records.iter().max_by(|a, b| a.score.partial_cmp(&b.score).unwrap())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Valid Data ===");
    let good_data = "
# id, name, score
1, Alice,   92.5
2, Bob,     87.0
3, Carol,   95.0
4, Dan,     78.5
";

    let records = load_records(good_data)?;
    for r in &records {
        println!("  [{:02}] {:10} score={:.1}", r.id, r.name, r.score);
    }

    if let Some(top) = find_top_scorer(&records) {
        println!("Top scorer: {} ({:.1})", top.name, top.score);
    }

    // map / map_err demo
    let avg: f64 = records.iter().map(|r| r.score).sum::<f64>() / records.len() as f64;
    println!("Average score: {:.2}", avg);

    // --- Error cases ---
    println!("\n=== Error Cases ===");

    let bad_lines = vec![
        ("empty line",          ""),
        ("wrong field count",   "1, Alice"),
        ("bad id",              "abc, Alice, 90.0"),
        ("bad score",           "1, Alice, notanumber"),
        ("missing name",        "1, , 90.0"),
    ];

    for (label, input) in &bad_lines {
        match parse_record(input) {
            Ok(r)  => println!("  {}: unexpectedly ok — {:?}", label, r),
            Err(e) => println!("  {}: {}", label, e),
        }
    }

    // --- Partial load with first error ---
    println!("\n=== Mixed Data (stops at first error) ===");
    let mixed_data = "
1, Alice, 88.0
2, Bob,   bad_score
3, Carol, 91.0
";
    match load_records(mixed_data) {
        Ok(recs)  => println!("loaded {} records", recs.len()),
        Err(e)    => println!("load failed: {}", e),
    }

    // --- unwrap_or / unwrap_or_else ---
    println!("\n=== unwrap_or / unwrap_or_else ===");
    let maybe_score: Result<f64, ParseError> =
        parse_record("1, Alice, 92.5").map(|r| r.score);
    println!("score or 0.0: {}", maybe_score.unwrap_or(0.0));

    let bad: Result<f64, ParseError> =
        parse_record("not valid at all").map(|r| r.score);
    println!("bad or default: {}", bad.unwrap_or_else(|e| {
        println!("  (recovered from: {})", e);
        -1.0
    }));

    Ok(())
}
