#![no_std]
pub struct Owned<const N: usize>([u8; N]);
#[repr(C)]
pub struct Wire<const N: usize>([u8; N]);
impl<const N: usize> Owned<N> {
    pub fn new(bytes: [u8; N]) -> Self {
        assert!((1..=256).contains(&N));
        Self(bytes)
    }
    pub fn share(&self) -> &[u8] {
        &self.0
    }
    pub fn copy_bytes(&self) -> Self {
        Self(self.0)
    }
    pub fn edit(&mut self) -> &mut [u8] {
        &mut self.0
    }
    pub fn transfer(self) -> Wire<N> {
        Wire(self.0)
    }
}
