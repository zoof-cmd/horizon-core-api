//! Bounded, game-free Minecraft packet primitives.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error { EndOfInput, VarIntTooLong, Length, Utf8, TrailingBytes, InvalidData }

#[derive(Default, Debug, Clone)]
pub struct FriendlyByteBuf { data: Vec<u8>, cursor: usize, limit: Option<usize>, overflow: bool }
impl FriendlyByteBuf {
    pub fn new() -> Self { Self::default() }
    pub fn from_bytes(data: Vec<u8>) -> Self { Self { data, ..Self::default() } }
    pub fn bounded(limit: usize) -> Self { Self { limit: Some(limit), ..Self::default() } }
    pub fn finish(self) -> Result<Vec<u8>, Error> {
        if self.overflow { Err(Error::Length) } else { Ok(self.data) }
    }
    pub fn into_bytes(self) -> Vec<u8> { self.data }
    pub fn remaining(&self) -> usize { self.data.len() - self.cursor }
    pub fn unread(&self) -> &[u8] { &self.data[self.cursor..] }
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        if self.limit.is_some_and(|max| bytes.len() > max - self.data.len()) {
            self.overflow = true;
        } else if !self.overflow { self.data.extend_from_slice(bytes); }
    }
    pub fn read_bytes(&mut self, len: usize) -> Result<&[u8], Error> {
        let end = self.cursor.checked_add(len).ok_or(Error::Length)?;
        let result = self.data.get(self.cursor..end).ok_or(Error::EndOfInput)?;
        self.cursor = end;
        Ok(result)
    }
    pub fn write_var_int(&mut self, value: i32) {
        let mut n = value as u32;
        while n & !0x7f != 0 { self.write_bytes(&[(n as u8 & 0x7f) | 0x80]); n >>= 7; }
        self.write_bytes(&[n as u8]);
    }
    pub fn read_var_int(&mut self) -> Result<i32, Error> {
        let mut n = 0u32;
        for shift in (0..35).step_by(7) {
            let b = self.read_bytes(1)?[0];
            if shift == 28 && b > 15 { return Err(Error::VarIntTooLong); }
            n |= ((b & 0x7f) as u32) << shift;
            if b & 0x80 == 0 { return Ok(n as i32); }
        }
        Err(Error::VarIntTooLong)
    }
    pub fn write_utf(&mut self, value: &str, max_chars: usize) -> Result<(), Error> {
        if value.encode_utf16().count() > max_chars || value.len() > max_chars.saturating_mul(3) || value.len() > i32::MAX as usize { return Err(Error::Length); }
        self.write_var_int(value.len() as i32);
        self.write_bytes(value.as_bytes());
        Ok(())
    }
    pub fn read_utf(&mut self, max_chars: usize) -> Result<String, Error> {
        let n = self.read_var_int()?;
        if n < 0 || n as usize > max_chars.saturating_mul(3) { return Err(Error::Length); }
        let s = std::str::from_utf8(self.read_bytes(n as usize)?).map_err(|_| Error::Utf8)?;
        if s.encode_utf16().count() > max_chars { return Err(Error::Length); }
        Ok(s.to_owned())
    }
    pub fn write_block_pos(&mut self, [x,y,z]: [i32;3]) {
        let n = (((x as u64) & 0x3ffffff) << 38) | (((z as u64) & 0x3ffffff) << 12) | ((y as u64) & 0xfff);
        self.write_bytes(&n.to_be_bytes());
    }
    pub fn read_block_pos(&mut self) -> Result<[i32;3], Error> {
        let n = i64::from_be_bytes(self.read_bytes(8)?.try_into().unwrap());
        Ok([(n >> 38) as i32, (n << 52 >> 52) as i32, (n << 26 >> 38) as i32])
    }
}
