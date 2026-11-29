use std::f64;
use std::f64::consts::PI;
use std::ops::Add;

/// Assume a 2d coordinate system where the angle:
/// * increases counter-clockwise
/// * decreases clockwise
///
///                     90°
///                     ^
///                     |
///                     |
///                     |
///    180° <-----------|----------> 0°
///                     |
///                     |
///                     |
///                     v
///                     270°
///
///
/// inner value must be in degrees
#[derive(Debug, PartialEq)]
pub struct Angle(pub f64);

impl Angle {
    fn normalize(degrees: f64) -> f64 {
        ((degrees % 360.0) + 360.0) % 360.0
    }
}

impl Add for &Angle {
    type Output = Angle;

    fn add(self, rhs: Self) -> Self::Output {
        let normalized = Self::Output::normalize(rhs.0);

        Angle(Self::Output::normalize(self.0 + normalized))
    }
}

impl Angle {
    pub fn new(degrees: f64) -> Self {
        Self(Self::normalize(degrees))
    }

    pub fn default() -> Self {
        Self(90.0)
    }

    fn to_radians(&self) -> f64 {
        2.0 * PI * (self.0 / 360.0)
    }

    /// direction is decided by sign:
    ///     * Angle(-90.0) means turning clockwise.
    ///     * Angle(90.0) means turning couter-clockwise.
    pub fn turn(&mut self, offset: &Angle) {
        self.0 = self.add(offset).0
    }

    pub fn y<T: Into<f64>>(&self, length: T) -> f64 {
        length.into() * self.to_radians().sin()
    }

    pub fn x<T: Into<f64>>(&self, length: T) -> f64 {
        length.into() * self.to_radians().cos()
    }

    /// Calculate absolute length in y-direction given an offset angle from current angle.
    ///
    /// ```
    /// let length: f64 = 100.0;
    /// let a: Angle = Angle::new(90.0);
    ///
    /// assert_eq!(a.y(length), 100.0);
    /// assert_eq!(a.y_with_offset(&Angle::new(180.0), length), -100.0);
    /// assert_eq!(a.y_with_offset(&Angle::new(-180.0), length), -100.0);
    /// assert!(a.y_with_offset(&Angle::new(90.0), length) < 1e-10);
    /// assert!(a.y_with_offset(&Angle::new(-90.0), length) < 1e-10);
    /// ```
    pub fn y_with_offset<T: Into<f64>>(&self, offset: &Angle, length: T) -> f64 {
        length.into() * (self + offset).to_radians().sin()
    }

    /// Calculate absolute length in y-direction given an offset angle from current angle.
    ///
    /// ```
    /// let length: f64 = 100.0;
    /// let a: Angle = Angle::new(90.0);
    ///
    /// assert!(a.x(length) < 1e-10);
    /// assert_eq!(a.x_with_offset(&Angle::new(90.0), length), -100.0);
    /// assert_eq!(a.x_with_offset(&Angle::new(-90.0), length), 100.0);
    /// ```
    pub fn x_with_offset<T: Into<f64>>(&self, offset: &Angle, length: T) -> f64 {
        length.into() * (self + offset).to_radians().cos()
    }
}

#[cfg(test)]
pub mod test {
    use super::*;
    use crate::angle::r#const::*;
    use rstest::*;

    #[rstest]
    #[case(90.0, Angle(90.0))]
    #[case(360.0, Angle(0.0))]
    #[case(-180.0, Angle(180.0))]
    #[case(-90.0, Angle(270.0))]
    #[case(-10.0 * 360.0, Angle(0.0))]
    #[case((-5.0 * 360.0) - 180.0, Angle(180.0))]
    fn test_construct(#[case] degrees: f64, #[case] expected: Angle) {
        assert_eq!(Angle::new(degrees), expected);
    }

    #[rstest]
    #[case(&Angle(90.0), &Angle(90.0), Angle(180.0))]
    #[case(&Angle(90.0), &Angle(0.0), Angle(90.0))]
    #[case(&Angle(0.0), &Angle(0.0), Angle(0.0))]
    #[case(&Angle(90.0), &Angle(180.0), Angle(270.0))]
    #[case(&Angle(90.0), &Angle(360.0), Angle(90.0))]
    #[case(&Angle(90.0), &Angle(10.0 * 360.0), Angle(90.0))]
    #[case(&Angle(360.0), &Angle(1.0), Angle(1.0))]
    #[case(&Angle(90.0), &Angle(-90.0), Angle(0.0))]
    #[case(&Angle(90.0), &Angle(-180.0), Angle(270.0))]
    #[case(&Angle(90.0), &Angle(-360.0), Angle(90.0))]
    #[case(&Angle(90.0), &Angle(-10.0 * 360.0), Angle(90.0))]
    #[case(&Angle(0.0), &Angle(-1.0), Angle(359.0))]
    fn test_add(#[case] a: &Angle, #[case] b: &Angle, #[case] expected: Angle) {
        assert_eq!(a + b, expected);
    }

    #[test]
    fn test_turning() {
        let length = 100.0;

        // ^
        // |
        let mut angle = Angle::new(90.0);

        // <--
        angle.turn(&ANGLE_P90);
        assert_eq!(angle, ANGLE_P180);
        assert!(angle.y(length) < 1e-10);
        assert_eq!(angle.x(length), -length);

        // |
        // v
        angle.turn(&ANGLE_P90);
        assert_eq!(angle, ANGLE_P270);
        assert_eq!(angle.y(length), -length);
        assert!(angle.x(length) < 1e-10);

        // |
        // v
        angle.turn(&ANGLE_P360);
        assert_eq!(angle, ANGLE_P270);
        assert_eq!(angle.y(length), -length);
        assert!(angle.x(length) < 1e-10);

        // |
        // v
        angle.turn(&ANGLE_N360);
        assert_eq!(angle, ANGLE_P270);
        assert_eq!(angle.y(length), -length);
        assert!(angle.x(length) < 1e-10);

        // -->
        angle.turn(&ANGLE_N270);
        assert_eq!(angle, ANGLE_0);

        // almost -->
        angle.turn(&Angle(-1.0));
        assert_eq!(angle, Angle(359.0));

        //
        angle.turn(&Angle(-100.0));
        assert_eq!(angle, Angle(259.0));

        //
        angle.turn(&Angle(-300.0));
        assert_eq!(angle, Angle(319.0));
    }

    #[test]
    fn test_xy_with_offset() {
        let length = 100.0;

        // ^
        // |
        let angle = Angle::new(90.0);

        //    ^
        //    |
        // <--|-->
        assert_eq!(angle.x_with_offset(&ANGLE_P90, length), -100.0);
        assert_eq!(angle.x_with_offset(&ANGLE_N90, length), 100.0);

        //    ^
        //    |
        //  --|--
        //    |
        //    v
        assert_eq!(angle.y_with_offset(&ANGLE_0, length), 100.0);
        assert_eq!(angle.y_with_offset(&ANGLE_P360, length), 100.0);
        assert_eq!(angle.y_with_offset(&ANGLE_N360, length), 100.0);
        assert_eq!(angle.y_with_offset(&ANGLE_P180, length), -100.0);
        assert_eq!(angle.y_with_offset(&ANGLE_N180, length), -100.0);
        assert_eq!(
            angle.y_with_offset(&(&ANGLE_P180 + &ANGLE_N360), length),
            -100.0
        );
        assert_eq!(
            angle.y_with_offset(&(&ANGLE_P180 + &ANGLE_P360), length),
            -100.0
        );
    }
}
