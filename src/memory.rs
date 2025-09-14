pub const MAX_MEMORY: usize = 1 << 16;
pub const REG_LOCATIONS: u16 = 10;
use std::{io::ErrorKind, panic::Location};

pub struct Memory {
    locations: [u16; MAX_MEMORY as usize],
}
#[derive(Debug)]
pub struct Register {
    pub locations: [u16; REG_LOCATIONS as usize],
}

pub enum Registers {
    R0 = 0,
    R1,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
    PC,
    COND,
    COUNT,
}

pub trait MemoryTrait {
    fn new() -> Self;
    fn mem_read(&self, address: u16) -> u16;
    fn mem_write(&mut self, address: u16, value: u16);
}

pub trait RegisterTrait {
    fn new() -> Self;
    fn reg_read(&self, reg_location: Registers) -> Option<u16>;
    fn reg_store(&mut self, instr: u16, reg_location: Registers) -> Result<(), ErrorKind>;
}

impl MemoryTrait for Memory {
    fn new() -> Self {
        Memory {
            locations: [0u16; MAX_MEMORY as usize],
        }
    }

    fn mem_read(&self, address: u16) -> u16 {
        self.locations[address as usize]
    }

    fn mem_write(&mut self, address: u16, value: u16) {
        self.locations[address as usize] = value;
    }
}


impl  RegisterTrait for Register {
    fn new() -> Self {
        Register { locations: [0u16; REG_LOCATIONS as usize] }
    }

    fn reg_read(&self, reg_location: Registers) -> Option<u16> {
        Some(self.locations[reg_location as usize])
    }

    fn reg_store(&mut self, instr: u16, reg_location: Registers) -> Result<(), ErrorKind> {
        self.locations[reg_location as usize]= instr;
        Ok(())
    }
}