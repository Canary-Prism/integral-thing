

fn f(x: f64) -> f64 {
    f64::powi(x, 3) + 1.0
}

fn riemann_sum(function: fn(f64) -> f64, start: f64, end: f64, n: i32) -> f64 {
    let mut total = 0.0;
    let step = (end - start) / n as f64;
    for i in 0..n {
        let x = start + step * i as f64;
        total += function(x) * step;
    }

    total
}

const A: f64 = 6.0;

fn main() {

    println!("=== Lₙ 收斂至 A = 6 ===");
    println!("{:<10}{:<16}{}", "n", "Lₙ", "|A - Lₙ|");
    test(1);
    test(2);
    test(4);
    test(10);
    test(100);
    test(1000);

    println!("=== 搜尋最小 n 使 |A - Lₙ| < 0.01 ===");
    for n in 1.. {
        let difference = (riemann_sum(f, 0.0, 2.0, n) - A).abs();

        if difference < 0.01 {
            println!("最小n = {}", n);
            println!("|A - Lₙ| = {:.10}", difference);
            break
        }
    }
}

fn test(n: i32) {
    let s = riemann_sum(f, 0.0, 2.0, n);
    println!("{:<10}{:<16.8}{:.8}", n, s, (s - A).abs());
}