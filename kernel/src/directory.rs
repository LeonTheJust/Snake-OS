pub struct Directory{
    pub name : [u8;16],
    pub name_len : usize,
    pub parent : Option<usize>,
}

impl Directory{
    pub fn new(name_str : &str, parent : Option<usize>) -> Directory{
        let mut name : [u8;16] = [0;16];
        let name_len = name_str.len();
        name[..name_len].copy_from_slice(name_str.as_bytes());
        Directory{name, name_len, parent}
    }

    pub fn name(&self) -> &str{
        core::str::from_utf8(&self.name[..self.name_len]).unwrap()
    }
}
