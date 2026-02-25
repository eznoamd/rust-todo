use serde::{ Serialize, Deserialize };
use std::fmt;

#[derive(Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub name: String,
    pub status: bool
}
impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.status { "✓" } else { " " };

        write!(f, "[{}] {} - {}", status, self.id, self.name)
    }
}