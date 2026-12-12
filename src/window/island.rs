#[derive(Debug, Default)]
pub struct IslandState {
    pub index: usize,
    pub expanded: bool,
    pub pinned: bool,
}

impl IslandState {
    pub fn next(&mut self, count: usize) {
        if count > 0 {
            self.index = (self.index + 1) % count;
        }
    }
    pub fn prev(&mut self, count: usize) {
        if count > 0 {
            self.index = (self.index + count - 1) % count;
        }
    }
    pub fn current(&self, count: usize) -> usize {
        if count == 0 {
            0
        } else {
            self.index % count
        }
    }
}