
use rand::Rng;

#[derive(Debug, Clone, Copy)]
pub struct Star {
    pub x: f32,
    pub y: f32,
    pub brightness: f32,
}

pub struct Starfield {
    pub stars: Vec<Star>,
}

impl Starfield {
    pub fn new(num_stars: usize) -> Self {
        let mut rng = rand::thread_rng();
        let stars = (0..num_stars)
            .map(|_| Star {
                x: rng.gen(),
                y: rng.gen(),
                brightness: rng.gen(),
            })
            .collect();

        Self { stars }
    }

    pub fn render(&self) {
        for star in &self.stars {
            println!("Star at ({}, {}) with brightness {}", star.x, star.y, star.brightness);
        }
    }
}
