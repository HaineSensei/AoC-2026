use crate::shared::InputSource;
use super::*;

pub fn solve<S: InputSource>() {
    let map = vertex_map(LINES[S::SLOT]);
    let vertex_count = map.iter().count();
    let grid_width = vertex_count.isqrt();
    let corners = map
        .iter()
        .filter_map(
            |(vertex,adjacents)| if adjacents.len() == 2 {
                Some(vertex)
            } else {
                None
            }
        )
        .copied()
        .collect::<Vec<_>>();
    let mut spheres = corners
        .iter()
        .map(
            |vertex|
            sphere(&map, *vertex, grid_width-1)
        );
    let centre_set = spheres.reduce(|mut acc, sphere|{
        #[cfg(test)]
        assert_eq!(sphere.len(),grid_width);
        acc.retain(|x| sphere.contains(x));
        acc
    });
    #[cfg(test)]
    assert!(centre_set.is_some());
    let centre = if let Some(centre_set) = centre_set {
        #[cfg(test)]
        assert_eq!(centre_set.len(),1);
        centre_set.into_iter().next().unwrap()
    } else {
        unreachable!()
    };
    if S::EXAMPLE {
        if S::SLOT == 1 {
            assert_eq!(centre,6);
        }
    } else {
        println!("centre: {centre}");
    }
}

fn sphere(map: &HashMap<usize, HashSet<usize>>, vertex: usize, distance: usize) -> HashSet<usize> {
    let mut curr_distance = 0;
    let mut curr_sphere = HashSet::from([vertex]);
    let mut ball = HashSet::from([vertex]);
    while curr_distance != distance {
        let mut next_sphere = HashSet::new();
        for sphere_point in &curr_sphere {
            for next_point in &map[sphere_point] {
                if ! ball.contains(next_point) {
                    next_sphere.insert(*next_point);
                    ball.insert(*next_point);
                }
            }
        }
        curr_sphere = next_sphere;
        curr_distance += 1;
    }
    curr_sphere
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

#[cfg(test)]
#[test]
fn assertion_test() {
    use crate::shared::Real;

    solve::<Real>();
}