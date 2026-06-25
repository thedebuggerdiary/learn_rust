use std::collections::{HashMap, HashSet};

#[derive(Debug)]
struct Employee {
    name:   String,
    dept:   String,
    salary: u32,
}

impl Employee {
    fn new(name: &str, dept: &str, salary: u32) -> Self {
        Employee {
            name:   name.to_string(),
            dept:   dept.to_string(),
            salary,
        }
    }
}

fn main() {
    // --- Vec basics ---
    println!("=== Vec<T> ===");
    let mut scores = vec![90, 55, 72, 88, 45, 95];
    scores.push(100);
    println!("scores: {:?}", scores);
    println!("len: {}", scores.len());

    // Safe vs panicking index
    println!("get(1): {:?}", scores.get(1));    // Some(55)
    println!("get(99): {:?}", scores.get(99));  // None

    // iter_mut — double every score
    for s in scores.iter_mut() {
        *s = (*s).min(100);
    }

    // --- Vec iteration flavours ---
    println!("\n=== Iteration ===");
    let words = vec!["alpha", "beta", "gamma"];
    for w in words.iter() {
        print!("{} ", w);  // borrows &str
    }
    println!();

    let nums = vec![1, 2, 3, 4, 5];
    let doubled: Vec<i32> = nums.iter().map(|&x| x * 2).collect();
    println!("doubled: {:?}", doubled);

    // --- HashMap ---
    println!("\n=== HashMap ===");
    let mut word_count: HashMap<&str, u32> = HashMap::new();
    let text = "the quick brown fox jumps over the lazy dog the fox";
    for word in text.split_whitespace() {
        *word_count.entry(word).or_insert(0) += 1;
    }
    let mut pairs: Vec<(&&str, &u32)> = word_count.iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (word, count) in pairs.iter().take(5) {
        println!("  {:10} : {}", word, count);
    }

    // --- HashSet ---
    println!("\n=== HashSet ===");
    let a: HashSet<i32> = [1, 2, 3, 4].iter().cloned().collect();
    let b: HashSet<i32> = [3, 4, 5, 6].iter().cloned().collect();
    let mut inter: Vec<i32> = a.intersection(&b).cloned().collect();
    inter.sort();
    println!("intersection: {:?}", inter);
    let mut uni: Vec<i32> = a.union(&b).cloned().collect();
    uni.sort();
    println!("union: {:?}", uni);

    // --- Employee pipeline ---
    println!("\n=== Employee Pipeline ===");
    let employees = vec![
        Employee::new("Alice", "Engineering", 95_000),
        Employee::new("Bob",   "Marketing",   72_000),
        Employee::new("Carol", "Engineering", 105_000),
        Employee::new("Dan",   "Marketing",   68_000),
        Employee::new("Eve",   "Engineering", 88_000),
        Employee::new("Frank", "Design",      79_000),
    ];

    // Filter to Engineering, collect names
    let eng_names: Vec<&str> = employees.iter()
        .filter(|e| e.dept == "Engineering")
        .map(|e| e.name.as_str())
        .collect();
    println!("Engineering team: {:?}", eng_names);

    // Total payroll via sum
    let total: u32 = employees.iter().map(|e| e.salary).sum();
    println!("Total payroll: ${}", total);

    // Highest salary via fold
    let top_salary = employees.iter()
        .map(|e| e.salary)
        .fold(0u32, |acc, s| acc.max(s));
    println!("Top salary: ${}", top_salary);

    // Average salary for each dept via HashMap
    let mut dept_salaries: HashMap<&str, Vec<u32>> = HashMap::new();
    for e in &employees {
        dept_salaries.entry(&e.dept).or_insert_with(Vec::new).push(e.salary);
    }
    let mut dept_avgs: Vec<(&str, u32)> = dept_salaries.iter()
        .map(|(dept, salaries)| {
            let avg = salaries.iter().sum::<u32>() / salaries.len() as u32;
            (*dept, avg)
        })
        .collect();
    dept_avgs.sort_by(|a, b| b.1.cmp(&a.1));
    println!("\nAvg salary by dept:");
    for (dept, avg) in &dept_avgs {
        println!("  {:15} ${}", dept, avg);
    }

    // Unique departments
    let depts: HashSet<&str> = employees.iter().map(|e| e.dept.as_str()).collect();
    println!("\nDepartments: {:?}", depts);

    // flat_map demo — all unique first letters of names
    let mut first_letters: Vec<char> = employees.iter()
        .flat_map(|e| e.name.chars().next())
        .collect();
    first_letters.sort();
    println!("First letters: {:?}", first_letters);

    // collect into HashMap: name -> salary
    let salary_map: HashMap<&str, u32> = employees.iter()
        .map(|e| (e.name.as_str(), e.salary))
        .collect();
    println!("\nAlice's salary: ${}", salary_map["Alice"]);
}
