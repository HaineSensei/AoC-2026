use super::FREQUENCIES;

pub fn solve() {
    let mut values_without_repeats = {
        FREQUENCIES
        .keys()
        .cloned()
        .collect::<Vec<_>>()
    };
    values_without_repeats.sort_by_key(|key| -(FREQUENCIES[key] as i64));
    let [a,b,c] = values_without_repeats.into_iter().take(3).collect::<Vec<_>>().try_into().unwrap();
    println!("top 3: {a}, {b}, {c}");
    println!("product: {}", a*b*c);
}