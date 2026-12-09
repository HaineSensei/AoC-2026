use std::ops::{Add, Div, Mul, Sub};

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
    let distance_maps = corners
        .iter()
        .map(
            |&corner|{
                let mut distance = 0;
                let mut sphere = HashSet::from([corner]);
                let mut ball = HashMap::from([(corner,0usize)]);
                while (distance as usize) < grid_width*2 - 2 {
                    distance += 1;
                    let mut next_sphere = HashSet::new();
                    for point in &sphere {
                        for other_point in &map[point] {
                            if ! ball.contains_key(other_point) {
                                ball.insert(*other_point,distance);
                                next_sphere.insert(*other_point);
                            }
                        }
                    }
                    sphere = next_sphere;
                }
                #[cfg(test)]
                for corner in &corners {
                    assert!([0,grid_width-1, grid_width*2-2].contains(&ball[corner]));
                }
                ball
            }
        )
        .collect::<Vec<_>>();
    
    let four_distances = |vertex| from_fn::<_,4,_>(|idx|distance_maps[idx][&vertex]);

    let four_distances_corner0 = four_distances(corners[0]);
    let corner0_opposite_index = if let Some(x) = four_distances_corner0.iter().position(|&x|x == grid_width*2 - 2) {
        x
    } else {
        unreachable!("should be unreachable. Very annoying to prove formally, but should be.")
    };
    let opposite_corners = [
        [0,corner0_opposite_index],
        corners
        .iter()
        .copied()
        .filter(
            |x| 
            ! [corners[0],corners[corner0_opposite_index]]
                .contains(x)
        )
        .map(|x|corners.iter().position(|&y| x == y).unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
    ];

    let [[a,b],[c,d]] = opposite_corners;
    #[cfg(test)]
    let ordered_corners = [corners[a],corners[c],corners[d],corners[b]];

    let ordered_corner_idxs = [a,c,d,b];
    #[cfg(test)]
    {
        // c1 c2
        // c3 c4
        let dist = |i: usize, j: usize| distance_maps[ordered_corner_idxs[i]][&ordered_corners[j]];
        assert_eq!(dist(0,1), grid_width - 1);   // c1-c2 adjacent
        assert_eq!(dist(0,2), grid_width - 1);   // c1-c3 adjacent
        assert_eq!(dist(0,3), 2*grid_width - 2); // c1-c4 opposite
        assert_eq!(dist(1,2), 2*grid_width - 2); // c2-c3 opposite
    }
    let ordered_distances_to_corners = |vertex: usize| ordered_corner_idxs.map(|corner_idx| distance_maps[corner_idx][&vertex]);

    let ordered_distances_into_corner_based_2d_coords = |[d1,d2,d3,_d4]: [usize;4]| {
        // c1       c2
        // 
        // c3       c4

        let y = (d1 + d2 - (grid_width - 1)) /2;
        let x = (d1 + d3 - (grid_width - 1)) /2;
        #[cfg(test)]
        {
            let d4 = _d4;
            assert_eq!(y, (grid_width - 1) - (d3 + d4 - (grid_width - 1))/2);
            assert_eq!(x, (grid_width - 1) - (d2 + d4 - (grid_width - 1))/2);
        }
        (x,y)
    };
    let three_points = PART2_POSITIONINGS[S::SLOT];

    let three_points_distances_to_corners = three_points
        .map(
            |Positioning { vertex, pos: _ }|
            ordered_distances_to_corners(vertex)
        );
    
    let three_points_corner_based_2d_coords = three_points_distances_to_corners.map(ordered_distances_into_corner_based_2d_coords);
    
    // M(cbc) = oc
    // M is an affine linear transformation:
    // v + wx*x(cbc) + wy*y(cbc);
    // make (1,0) from triple 

    let [p1, p2, p3] = three_points_corner_based_2d_coords.map(|(x, y)| [x as i64, y as i64]);
    let [q1, q2, q3] = three_points.map(|Positioning { vertex: _, pos }| pos);

    // columns of A = [p2 - p1 | p3 - p1], in cbc
    let [a11, a21] = [p2[0] - p1[0], p2[1] - p1[1]];
    let [a12, a22] = [p3[0] - p1[0], p3[1] - p1[1]];
    // integer up to here, so det is exact; the only division is the final one, in f64
    let det = a11 * a22 - a12 * a21;
    #[cfg(test)]
    assert_ne!(det, 0, "the three points are collinear in cbc");
    let det = det as f64;

    // A^-1 = [[a22, -a12], [-a21, a11]] / det, so
    // (1,0) = ( a22*(p2 - p1) - a21*(p3 - p1)) / det
    // (0,1) = (-a12*(p2 - p1) + a11*(p3 - p1)) / det
    // and M(p) - M(p1) is linear in p - p1, so apply the same combinations to q2 - q1, q3 - q1
    let wx = ((q2 - q1) * a22 as f64 - (q3 - q1) * a21 as f64) / det;
    let wy = ((q3 - q1) * a11 as f64 - (q2 - q1) * a12 as f64) / det;
    let v = q1 - wx * p1[0] as f64 - wy * p1[1] as f64;

    let m = |(x, y): (usize, usize)| v + wx * x as f64 + wy * y as f64;
    #[cfg(test)]
    for ([x, y], q) in [p1, p2, p3].into_iter().zip([q1, q2, q3]) {
        let m = m((x as usize,y as usize));
        // only exact when wx, wy come out integral; this checks the algebra, not that
        assert!((m.0 - q.0).abs() < 1e-9 && (m.1 - q.1).abs() < 1e-9, "M(p) = {:?}, q = {:?}", [m.0, m.1], [q.0, q.1]);
    }

    let out_vertex = PART2_OUTPUT_VERTEX[S::SLOT];
    let out_vertex_distances = ordered_distances_to_corners(out_vertex);
    let out_vertex_corner_based_coords = ordered_distances_into_corner_based_2d_coords(out_vertex_distances);
    let out_position = m(out_vertex_corner_based_coords);
    if S::EXAMPLE {
        assert!(
            (out_position.0 - 12.).abs() < 1e-9 && (out_position.1 - 22.).abs() < 1e-9,
            "position: {},{}", out_position.0, out_position.1
        );
    } else {
        println!("position: {},{}",out_position.0, out_position.1);
    }
}

// time to figure out how to convert from the [usize; 4] coords to Position coords given 3 points...
//
// I believe we should only need the first 3 of the 4 usizes, but i'm not confident on this. We can use the 4th as an over-qualified assertion.
//
// if c{i} has coords c{i}.x, c{i}.y for each of the 4 corners c1, c2, c3, c4,
// AAAHHH, having all 4 does help: we can identify the pairs (c1, c4), (c2, c3) for example which satisfy d(c1,c4) = maximum.
//
// thoughts complete as approach shown in solve().

const PART2_INPUT: [&str;2] = [
    include_str!("input.part2.txt"),
    include_str!("input.part2.eg.0.txt")
];

#[derive(Clone, Copy)]
struct Position(pub f64, pub f64);

const impl Add for Position {
    type Output = Position;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0+rhs.0,self.1+rhs.1)
    }
}

const impl Sub for Position {
    type Output = Position;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0-rhs.0,self.1-rhs.1)
    }
}

const impl Mul<f64> for Position {
    type Output = Position;

    fn mul(self, rhs: f64) -> Self::Output {
        Self(self.0*rhs,self.1*rhs)
    }
}

const impl Div<f64> for Position {
    type Output = Position;

    fn div(self, rhs: f64) -> Self::Output {
        Self(self.0/rhs,self.1/rhs)
    }
}

#[derive(Clone, Copy)]
struct Positioning {
    pub vertex: usize,
    pub pos: Position
}

const impl FromStr for Positioning {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let vertex_str = split_on::<2>(b':', s);
        // since we only have to parse this for 1,2,3, I won't bother with full generality
        let vertex = parse_as_usize(vertex_str[0])?;
        let [x,y] = split_on::<2>(b',',vertex_str[1]).map(parse_as_usize);
        let pos = Position(x? as f64, y? as f64);
        Ok(Self { vertex, pos })
    }
}

const PART2_INPUT_LINES: [[&str;4];2] = PART2_INPUT.map(const |x| split_on(b'\n',x));

const PART2_POSITIONINGS: [[Positioning;3];2] = PART2_INPUT_LINES
    .map(
        const |[a,b,c,_]|
        [a,b,c]
        .map(Positioning::from_str)
        .map(
            const |x|
            unsafe {
                x.
                unwrap_unchecked()
            }
        )
    );

const PART2_OUTPUT_VERTEX: [usize;2] = PART2_INPUT_LINES.map(const |[_,_,_,s]| unsafe {parse_as_usize(s).unwrap_unchecked()});

#[cfg(test)]
mod example_tests {
    use super::*;
    use crate::shared::Example;

    #[test]
    fn eg_0() {
        solve::<Example<0>>()
    }
}