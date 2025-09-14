use::lc3::memory;

fn main() {
    let mut register= memory::Register{
        locations: [0; 10]
    };

    register.locations[memory::Registers::R2 as usize]=23;
    println!("Hello, world!, {}", memory::MAX_MEMORY);
     println!("Hello, world!, {:?}", register);
}
