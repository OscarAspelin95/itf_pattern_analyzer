use crate::measurement::Measurement;

pub trait Stance<'a> {
    fn length(&self) -> f64;
    fn width(&self) -> f64;
}

// Gunnun sogi
pub struct GunnunSogi<'a> {
    measurement: &'a Measurement,
}

impl<'a> Stance<'a> for GunnunSogi<'a> {
    fn length(&self) -> f64 {
        1.5 * &self.measurement.shoulder_width.inner()
    }

    fn width(&self) -> f64 {
        1.0 * &self.measurement.shoulder_width.inner()
    }
}

#[cfg(test)]
pub mod test {
    use super::*;
    use crate::measurement::*;

    #[test]
    fn test_gunnun_sogi() {
        let measurement = Measurement {
            shoulder_width: ShoulderWidth(50.0),
            foot_length: FootLength(30.0),
            foot_width: FootWidth(10.0),
        };

        let gunnun_sogi = GunnunSogi {
            measurement: &measurement,
        };

        assert_eq!(gunnun_sogi.length(), 75.0);
        assert_eq!(gunnun_sogi.width(), 50.0);
    }
}
