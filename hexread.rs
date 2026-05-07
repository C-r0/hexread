use std::env;
use std::fs::File;
use std::io::{self, Read};
use once_cell::sync::OnceCell;

static filename: OnceCell<String> = OnceCell::new();


fn start() -> io::Result<()> {
	let name: &str = filename.get().expect("Already initialized filename").as_str();
	
    println!("File: {}", name);
    
    let mut file = File::open(name)?;
    let mut bytes = Vec::new();
    
    file.read_to_end(&mut bytes)?;
    
    let header = {
		let mut h = [0u8; 4];
		let n = bytes.len().min(4);
		h[..n].copy_from_slice(&bytes[..n]);
		h
	};
    
    let mut headername = match header {
		[0x25, 0x50, 0x44, 0x46] => "PDF",
		[0x7F, 0x45, 0x4C, 0x46] => "ELF",
		_ => "UNKNOWN",
	};
    
	println!("Header: {}", headername);
	
	for (i, chunk) in bytes.chunks(16).enumerate() {
		let addr = i * 16;
		let hex = chunk.iter()
			.map(|b| format!("{:02x}", b))
			.collect::<Vec<_>>()
			.join(" ");
		let ascii = chunk.iter()
			.map(|&b| if b.is_ascii_graphic() || b == b' ' { b as char } else { '.' })
			.collect::<String>();
		println!("{:08x}: {:47}  {}", addr, hex, ascii);
	}
	
	Ok(())
}

fn main() {
	let args: Vec<String> = env::args().collect();

    if args.len() == 2 {
		filename.set(args[1].clone());
		start();
	} else {
		println!("Invalid Arguments | hexread file");
	}
}
