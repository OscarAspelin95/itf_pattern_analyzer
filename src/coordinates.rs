use crate::angle::{Angle, r#const::*};

#[derive(Debug)]
pub struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn new() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
}

#[derive(Debug)]
pub struct Coordinates {
    angle: Angle,
    left_foot: Point,
    right_foot: Point,
}

impl Coordinates {
    fn new() -> Self {
        Self {
            angle: Angle::default(),
            left_foot: Point::new(),
            right_foot: Point::new(),
        }
    }

    //
    fn turn(&mut self, offset: &Angle) {
        self.angle.turn(offset);
    }

    // Take a step in x-direction with the left foot, either in the direction
    // of the current angle, or with an offset from the current angle.
    fn move_left_x(&mut self, length: f64, offset: Option<&Angle>) {
        self.left_foot.x += self.angle.x_with_offset(offset.unwrap_or(&ANGLE_0), length);
    }

    // Take a step in y-direction with the left foot, either in the direction
    // of the current angle, or with an offset from the current angle.
    fn move_left_y(&mut self, length: f64, offset: Option<&Angle>) {
        self.left_foot.y += self.angle.y_with_offset(offset.unwrap_or(&ANGLE_0), length);
    }

    // Take a step in x-direction with the right foot, either in the direction
    // of the current angle, or with an offset from the current angle.
    fn move_right_x(&mut self, length: f64, offset: Option<&Angle>) {
        self.right_foot.x += self.angle.x_with_offset(offset.unwrap_or(&ANGLE_0), length);
    }

    // Take a step in y-direction with the right foot, either in the direction
    // of the current angle, or with an offset from the current angle.
    fn move_right_y(&mut self, length: f64, offset: Option<&Angle>) {
        self.right_foot.y += self.angle.y_with_offset(offset.unwrap_or(&ANGLE_0), length);
    }
}

#[cfg(test)]
pub mod test {
    use super::*;

    #[test]
    fn test_steps() {
        let length_y = 100.0;
        let length_x = 10.0;

        // ^
        // |
        // .-----
        let mut coordinates = Coordinates::new();
        assert_eq!(coordinates.angle, ANGLE_P90);
        assert_eq!(coordinates.left_foot.y, 0.0);
        assert_eq!(coordinates.left_foot.x, 0.0);
        assert_eq!(coordinates.right_foot.y, 0.0);
        assert_eq!(coordinates.right_foot.x, 0.0);

        //   ^
        // . |
        //   .----
        coordinates.move_left_y(length_y, None);
        coordinates.move_left_x(length_x, Some(&ANGLE_P90));

        assert_eq!(coordinates.left_foot.y, 100.0);
        assert_eq!(coordinates.left_foot.x, -10.0);

        //   ^ .
        // . |
        //   |----
        coordinates.move_right_y(2.0 * length_y, None);
        coordinates.move_right_x(length_x, Some(&ANGLE_N90));

        assert_eq!(coordinates.right_foot.y, 200.0);
        assert_eq!(coordinates.right_foot.x, 10.0);

        assert_eq!(coordinates.left_foot.y, 100.0);
        assert_eq!(coordinates.left_foot.x, -10.0);

        //   | .
        // . |
        //   v---->
        coordinates.angle.turn(&ANGLE_P180);
        assert_eq!(coordinates.angle, ANGLE_P270);

        //   | .
        //   |
        // . v---->
        coordinates.move_left_y(length_y, None);
        assert_eq!(coordinates.left_foot.y, 0.0);
        assert_eq!(coordinates.left_foot.x, -10.0);

        assert_eq!(coordinates.right_foot.y, 200.0);
        assert_eq!(coordinates.right_foot.x, 10.0);

        //   |
        //   |
        // . v-.-->
        coordinates.move_right_y(2.0 * length_y, None);

        assert_eq!(coordinates.right_foot.y, 0.0);
        assert_eq!(coordinates.right_foot.x, 10.0);

        assert_eq!(coordinates.left_foot.y, 0.0);
        assert_eq!(coordinates.left_foot.x, -10.0);

        //   |
        //   |
        //   .---->
        coordinates.move_left_x(length_x, Some(&ANGLE_P90));
        coordinates.move_right_x(length_x, Some(&ANGLE_N90));

        assert_eq!(coordinates.left_foot.y, 0.0);
        assert_eq!(coordinates.left_foot.x, 0.0);
        assert_eq!(coordinates.right_foot.y, 0.0);
        assert_eq!(coordinates.right_foot.x, 0.0);
    }
}
