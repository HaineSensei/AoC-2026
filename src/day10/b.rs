use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource + 'static>() {
    let product = REGIONS::<S>
    .into_iter()
    .map(RegionTrait::broadcast_distance_from_shelters)
    .fold(1,|acc,val|acc*val);
    if S::EXAMPLE 
        && S::SLOT == 1 {
            assert_eq!(product, 21*16*34);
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
