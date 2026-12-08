use std::collections::{HashMap, HashSet};

use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let mut unused_locators = F64_LOCATORS[S::SLOT].to_vec();
    let mut location_map: HashMap<&'static str, Position<f64>> = HashMap::new();
    let mut previous_len = 1;
    while location_map.len() != previous_len {
        previous_len = location_map.len();
        let mut used_locator_idxs = Vec::new();
        for (idx,Locator { id, location }) in unused_locators.iter().enumerate() {
            match location {
                Location::Specific(position) => {
                    location_map.insert(*id, *position);
                    used_locator_idxs.push(idx);
                },
                Location::Relative { displacement, relative_id } => {
                    if let Some(other_position) = location_map.get(relative_id) {
                        location_map.insert(*id,other_position + displacement);
                        used_locator_idxs.push(idx);
                    } else if let Some(this_position) = location_map.get(id) {
                        location_map.insert(*relative_id, this_position - displacement);
                        used_locator_idxs.push(idx);
                    }
                },
                Location::Between { first_id, second_id } => {
                    if let (Some(position_a), Some(position_b)) = (location_map.get(first_id), location_map.get(second_id)) {
                        let midpoint = Position((position_a.0 + position_b.0)/2.,(position_a.1 + position_b.1)/2.);
                        location_map.insert(*id, midpoint);
                        used_locator_idxs.push(idx);
                    } else {
                        let this_pos;
                        let other_known_pos;
                        let other_unknown_id;
                        match (location_map.get(id), location_map.get(first_id), location_map.get(second_id)) {
                            (Some(x), None, Some(z)) => {
                                this_pos = *x;
                                other_known_pos = *z;
                                other_unknown_id = *first_id;
                            },
                            (Some(x), Some(y), None) => {
                                this_pos = *x;
                                other_known_pos = *y;
                                other_unknown_id = *second_id;
                            },
                            _ => {continue;}
                        }
                        location_map.insert(other_unknown_id,this_pos + this_pos - other_known_pos);
                        used_locator_idxs.push(idx);
                    }
                },
            }
        }
        for locator_idx in used_locator_idxs.iter().rev() {
            unused_locators.remove(*locator_idx);
        }
        println!("{}",unused_locators.len());
    }
    
    if let Some(Position(a,b)) = location_map.get("X") {
        if !S::EXAMPLE {
            println!("X is at: {a},{b}");
        }
    } else {
        // need to implement gaussian elimination ;(
        todo!()
    }
}