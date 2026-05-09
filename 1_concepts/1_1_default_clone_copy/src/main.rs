#[derive(Default, Debug, Clone, Copy, PartialEq)]
struct Point {
    x: f32,
    y: f32,
}

#[derive(Debug, Clone, PartialEq)]
struct Polyline {
    points: Vec<Point>
}

impl Polyline {
    fn new(points: Vec<Point>) -> Self {
        assert!(!points.is_empty(), "Polyline cannot be empty");

        Self { points }
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_default() {
        let p = Point::default();

        assert_eq!(p, Point {x : 0.0, y: 0.0});
    }

    #[test]
    fn point_copy() {
        let p1 = Point { x: 8.0, y: 9.0 };
        let p2 = p1;

        assert_eq!(p1, p2);
    }

    #[test]
    fn polyline_clone_check() {
        let p1 = Polyline::new(vec![
            Point {x: 0.8, y: 8.9},
            Point {x: 9.0, y: 8.2},
        ]);

        let p3 = Polyline {points: vec![]};

        let p2 = p1.clone();

        assert_eq!(p1, p2);
    }
}