use std::f64::consts::PI;

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn origin() -> Point {
        Point { x: 0.0, y: 0.0 }
    }

    fn new(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    fn translate(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }
}

// --- Enums with data ---

#[derive(Debug, Clone)]
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r)       => PI * r * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle(b, h)  => 0.5 * b * h,
        }
    }

    fn perimeter(&self) -> f64 {
        match self {
            Shape::Circle(r)       => 2.0 * PI * r,
            Shape::Rectangle(w, h) => 2.0 * (w + h),
            Shape::Triangle(b, h)  => {
                let hypotenuse = (b * b + h * h).sqrt();
                b + h + hypotenuse
            }
        }
    }
}

fn describe(shape: &Shape) {
    match shape {
        Shape::Circle(r)       => println!("Circle  | radius={:.2}  | area={:.2} | perimeter={:.2}", r, shape.area(), shape.perimeter()),
        Shape::Rectangle(w, h) => println!("Rect    | {}x{}         | area={:.2} | perimeter={:.2}", w, h, shape.area(), shape.perimeter()),
        Shape::Triangle(b, h)  => println!("Triangle| base={} h={}  | area={:.2} | perimeter={:.2}", b, h, shape.area(), shape.perimeter()),
    }
}

fn main() {
    // --- Structs ---
    println!("=== Structs ===");
    let origin = Point::origin();
    let mut p = Point::new(3.0, 4.0);
    println!("{:?}", origin);
    println!("distance from origin: {:.2}", p.distance_from_origin());
    p.translate(1.0, 1.0);
    println!("after translate: {:?}", p);

    // Clone and PartialEq
    let p2 = p.clone();
    println!("p == p2: {}", p == p2);

    // Struct update syntax
    let p3 = Point { x: 100.0, ..p.clone() };
    println!("p3 (updated x): {:?}", p3);

    // --- Enums and match ---
    println!("\n=== Shapes ===");
    let shapes: Vec<Shape> = vec![
        Shape::Circle(5.0),
        Shape::Rectangle(4.0, 6.0),
        Shape::Triangle(3.0, 4.0),
    ];

    for shape in &shapes {
        describe(shape);
    }

    // --- Option<T> ---
    println!("\n=== Option<T> ===");
    let maybe_shape: Option<Shape> = Some(Shape::Circle(2.0));
    let no_shape: Option<Shape> = None;

    // if let — single variant
    if let Some(ref s) = maybe_shape {
        println!("found a shape: {:?}, area={:.2}", s, s.area());
    }

    println!("no_shape is_none: {}", no_shape.is_none());

    // unwrap_or — provide a fallback
    let fallback = no_shape.unwrap_or(Shape::Rectangle(1.0, 1.0));
    println!("fallback shape: {:?}", fallback);

    // map — transform the inner value
    let area: Option<f64> = maybe_shape.as_ref().map(|s| s.area());
    println!("area via map: {:?}", area);

    // --- while let ---
    println!("\n=== while let (drain a stack) ===");
    let mut stack = vec![
        Shape::Circle(1.0),
        Shape::Rectangle(2.0, 3.0),
        Shape::Triangle(5.0, 6.0),
    ];

    while let Some(top) = stack.pop() {
        println!("popped: {:?}", top);
    }

    // --- Destructuring ---
    println!("\n=== Destructuring ===");
    let point = Point::new(7.0, 8.0);
    let Point { x, y } = point;
    println!("destructured: x={}, y={}", x, y);

    let pair = (42, "hello");
    let (num, word) = pair;
    println!("tuple destructure: {} {}", num, word);

    let pairs = vec![(1, 'a'), (2, 'b'), (3, 'c')];
    for (n, c) in &pairs {
        println!("  {} -> {}", n, c);
    }
}
