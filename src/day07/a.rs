use std::collections::{HashMap, HashSet};

use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let mut unused_locators = LOCATORS[S::SLOT].iter().collect::<HashSet<_>>();
    let mut location_map: HashMap<&'static str, Position<isize>> = HashMap::new();
    while ! location_map.contains_key("SHOVEL") {
        let mut used_locators = Vec::new();
        for Locator { id, location } in unused_locators.iter() {
            match location {
                Location::Specific(position) => {
                    location_map.insert(*id, *position);
                    used_locators.push(Locator { id: *id, location: *location });
                },
                Location::Relative { displacement, relative_id } => {
                    if let Some(other_position) = location_map.get(relative_id) {
                        let position = 
                        location_map.insert(*id,other_position + displacement);
                        used_locators.push(Locator { id: *id, location: *location });
                    }
                },
                Location::Between { first_id, second_id } => {
                    if let (Some(position_a), Some(position_b)) = (location_map.get(first_id), location_map.get(second_id)) {
                        assert_eq!((position_a.0 + position_b.0) % 2, 0);
                        assert_eq!((position_a.1 + position_b.1) % 2, 0);
                        let midpoint = Position((position_a.0 + position_b.0)/2,(position_a.1 + position_b.1)/2);
                        location_map.insert(*id, midpoint);
                        used_locators.push(Locator { id: *id, location: *location });
                    }
                },
            }
        }
        for locator in used_locators {
            unused_locators.remove(&locator);
        }
    }
    if S::EXAMPLE {
        if S::SLOT == 1 {
            assert_eq!(location_map["B"],Position(10623,13546));
            assert_eq!(location_map["D"],Position(10501,13717));
            assert_eq!(location_map["C"],Position(10410,13777));
            assert_eq!(location_map["SHOVEL"],Position(10185,13797));
        }
    }
    let Position(a,b) = location_map["SHOVEL"];
    if !S::EXAMPLE {
        println!("Shovel is at: {a},{b}");
    }
    
}

#[cfg(test)]
mod example_tests {
    use super::solve;
    use crate::shared::Example;

    #[test]
    fn eg_0() {
        solve::<Example<0>>()
    }
}