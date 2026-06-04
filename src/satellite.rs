#[derive(Debug, Clone)]
pub struct Satellite {
    pub name: String,
    pub norad_id: u32,
}

impl Satellite {
    pub fn new(name: String, norad_id: u32) -> Self {
        Self {
            name,
            norad_id,
        }
    }
}