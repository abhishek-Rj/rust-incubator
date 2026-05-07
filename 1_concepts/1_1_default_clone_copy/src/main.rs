#[derive(Default, Debug, Clone, Copy)]
struct Point {
    x: f32,
    y: f32,
}

#[derive(Debug, Clone)]
struct Polyline {
    points: Vec<Point>
}

//Understanding Default Trait

// #[derive(Debug)]
// struct PointSecondType {
//     x: i32,
//     y: i32
// }

// impl Default for PointSecondType {
//     fn default() -> Self {
//         PointSecondType { x: 100, y: -100 }
//     }
// }

fn main() {

    // let x = i32::default();

    //Default implementation
    let p1 = Point::default();

    //Copy implementaton a shallow copy of p1 to p2
    let p2 = p1;
    println!(" {:?}, {:?}", p1, p2);

    //A non empty polyline with set of point that has unknown size
    let poly = Polyline {points: vec![Point::default(), Point {x: 8.9, y: 7.8}]};
    println!("{:?}", poly);


    //Clone
    let poly2 = poly.clone();
    //A deep copy or clone of poly for poly2
    println!("{:?}", poly2);
}
