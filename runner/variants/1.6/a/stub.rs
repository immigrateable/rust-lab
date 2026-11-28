//! Prove 1.6 (variant a)
//!
//! Wanted public API: `variant::Clip` (with `Clip::new` and `Clip::volume`) and
//! `variant::mix::duck`. The modules `dsp` and `model` must stay private.

pub mod dsp {
    pub fn gain(volume: u8, factor_percent: u8) -> u8 {
        (u16::from(volume) * u16::from(factor_percent) / 100) as u8
    }
}

mod model {
    pub struct Clip {
        volume: u8,
    }

    impl Clip {
        pub fn new(volume: u8) -> Clip {
            Clip { volume }
        }

        pub fn volume(&self) -> u8 {
            self.volume
        }
    }
}

mod mix {
    use crate::model::Clip;

    /// Lowers a clip to 30% while someone speaks.
    pub fn duck(clip: &Clip) -> Clip {
        Clip::new(crate::dsp::gain(clip.volume(), 30))
    }
}
