pub fn joaat(s: &str) -> u32 {
    let mut h = 0u32;
    for c in s.bytes() {
        h = h.wrapping_add(c.to_ascii_lowercase() as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

#[derive(Clone)]
pub enum Val {
    Bool(bool),
    Float(f32),
    Int(i32),
    Vec3([f32; 3]),
    Name(String),
}

pub struct SentParam {
    pub hash: u32,
    pub label: String,
    pub val: Val,
}

pub struct SentMessage {
    pub hash: u32,
    pub label: String,
    pub params: Vec<SentParam>,
    pub task_side: bool,
    pub force: bool,
    pub reset: bool,
    pub other: Vec<String>,
    pub items: usize,
}

