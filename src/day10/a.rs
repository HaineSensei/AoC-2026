use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource + 'static>() {
    let product = REGIONS::<S>
    .into_iter()
    .map(RegionTrait::basic_distance_from_shelters)
    .fold(1,|acc,val|acc*val);
    if S::EXAMPLE 
        && S::SLOT == 1 {
            assert_eq!(product, 48384);
    } else {
        println!("product: {product}");
    }
}

#[cfg(test)]
mod example_tests {
    use super::solve;
    use crate::shared::Example;

    #[test]
    fn eg_0() {
        solve::<Example<0>>();
    }
}
