/// Distance must be in cm.
pub struct ShoulderWidth(pub f64);

impl ShoulderWidth {
    pub fn inner(&self) -> f64 {
        self.0
    }
}

/// Distance must be in cm.
pub struct FootLength(pub f64);

impl FootLength {
    pub fn inner(&self) -> f64 {
        self.0
    }
}
/// Distance must be in cm.
pub struct FootWidth(pub f64);

impl FootWidth {
    pub fn inner(&self) -> f64 {
        self.0
    }
}

///
pub struct Measurement {
    pub shoulder_width: ShoulderWidth,
    pub foot_length: FootLength,
    pub foot_width: FootWidth,
}

///
pub const MEASUREMENT_PERSONAL: Measurement = Measurement {
    shoulder_width: ShoulderWidth(50.0),
    foot_length: FootLength(27.0),
    foot_width: FootWidth(10.0),
};
