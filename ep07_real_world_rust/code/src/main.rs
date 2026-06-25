use serde::Deserialize;

// =============================================================================
// Traits
// =============================================================================

trait Describable {
    fn describe(&self) -> String;

    // Default implementation — types can override
    fn describe_verbose(&self) -> String {
        format!("[{}]", self.describe())
    }
}

// =============================================================================
// Data types
// =============================================================================

#[derive(Debug, Deserialize)]
struct Article {
    id:     u32,
    title:  String,
    author: String,
    tags:   Vec<String>,
}

#[derive(Debug)]
struct User {
    name:  String,
    email: String,
    admin: bool,
}

// =============================================================================
// Trait implementations
// =============================================================================

impl Describable for Article {
    fn describe(&self) -> String {
        format!("Article #{}: '{}' by {} [{}]", self.id, self.title, self.author, self.tags.join(", "))
    }
}

impl Describable for User {
    fn describe(&self) -> String {
        let role = if self.admin { "admin" } else { "user" };
        format!("User: {} <{}> ({})", self.name, self.email, role)
    }

    fn describe_verbose(&self) -> String {
        format!(">>> {} <<<", self.describe())
    }
}

// =============================================================================
// Generic function — works on any slice of Describable items
// =============================================================================

fn print_all<T: Describable>(items: &[T]) {
    for item in items {
        println!("  {}", item.describe());
    }
}

fn print_all_verbose<T: Describable>(items: &[T]) {
    for item in items {
        println!("  {}", item.describe_verbose());
    }
}

// Generic function with multiple bounds
fn describe_and_debug<T>(item: &T)
where
    T: Describable + std::fmt::Debug,
{
    println!("describe : {}", item.describe());
    println!("debug    : {:?}", item);
}

// =============================================================================
// Async functions
// =============================================================================

async fn parse_articles(json: &str) -> Result<Vec<Article>, serde_json::Error> {
    // serde_json::from_str is synchronous, but this function is async
    // to demonstrate the async fn syntax and .await at the call site.
    let articles: Vec<Article> = serde_json::from_str(json)?;
    Ok(articles)
}

async fn fetch_users() -> Vec<User> {
    // Simulated async fetch — in a real app this would be a reqwest call
    vec![
        User { name: "Alice".into(), email: "alice@example.com".into(), admin: true  },
        User { name: "Bob".into(),   email: "bob@example.com".into(),   admin: false },
        User { name: "Carol".into(), email: "carol@example.com".into(), admin: false },
    ]
}

// =============================================================================
// Main
// =============================================================================

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // --- Traits & generics ---
    println!("=== Traits: Users ===");
    let (users, articles_raw) = tokio::join!(
        fetch_users(),
        parse_articles(ARTICLES_JSON),
    );

    print_all(&users);

    let articles = articles_raw?;

    println!("\n=== Traits: Articles ===");
    print_all(&articles);

    println!("\n=== Verbose describe (default + override) ===");
    print_all_verbose(&users);

    println!("\n=== describe_and_debug (multiple bounds) ===");
    for article in &articles {
        describe_and_debug(article);
    }

    // --- Generic largest ---
    println!("\n=== Generic largest ===");
    let scores = vec![88u32, 95, 72, 100, 60];
    println!("largest score: {}", largest(&scores));

    let names = vec!["Carol", "Alice", "Bob"];
    println!("largest name: {}", largest(&names));

    // --- serde_json: serialise back ---
    println!("\n=== serde_json: serialise ===");
    for a in &articles {
        let json = serde_json::to_string(a)?;
        println!("  {}", json);
    }

    // --- Untyped Value access ---
    println!("\n=== serde_json: Value (untyped) ===");
    let v: serde_json::Value = serde_json::from_str(ARTICLES_JSON)?;
    if let Some(arr) = v.as_array() {
        for item in arr {
            println!("  title = {}", item["title"]);
        }
    }

    // --- tokio::spawn (background task) ---
    println!("\n=== tokio::spawn ===");
    let handle = tokio::spawn(async {
        // Work that could run on a separate thread
        let sum: u32 = (1..=100).sum();
        sum
    });
    let total = handle.await?;
    println!("sum 1..=100 = {}", total);

    Ok(())
}

// =============================================================================
// Generic helper
// =============================================================================

fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// =============================================================================
// Hard-coded JSON (no network required)
// =============================================================================

const ARTICLES_JSON: &str = r#"[
    {
        "id": 1,
        "title": "Understanding Ownership",
        "author": "Alice",
        "tags": ["rust", "memory", "ownership"]
    },
    {
        "id": 2,
        "title": "Async Rust in Practice",
        "author": "Bob",
        "tags": ["rust", "async", "tokio"]
    },
    {
        "id": 3,
        "title": "Zero-Cost Abstractions",
        "author": "Carol",
        "tags": ["rust", "performance", "generics"]
    }
]"#;
