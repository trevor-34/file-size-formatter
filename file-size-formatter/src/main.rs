enum FileSize {
    Bytes(u64),
    Kilobytes(u64),
    Megabytes(u64),
    Gigabytes(u64),
    Terabytes(u64)
}



fn format_size(size: u64) -> String {
    let filesize = match size {
        0..=999 => FileSize::Bytes(size),
        1000..=999_999 => FileSize::Kilobytes(size / 1000),
        1_000_000..=999_999_999 => FileSize::Megabytes(size / 1_000_000),
        1_000_000_000..=999_999_999_999 => FileSize::Gigabytes(size / 1_000_000_000),
        _=> FileSize::Terabytes(size / 1_000_000_000_000)
    };
    
    match filesize {
        FileSize::Bytes(bytes) => format!("{} bytes", bytes),
        FileSize::Kilobytes(kb) => format!("{:.2} KB", kb),
        FileSize::Megabytes(mb) => format!("{:.2} MB", mb),
        FileSize::Gigabytes(gb) => format!("{:.2} GB", gb),
        FileSize::Terabytes(tb) => format!("{:.2} TB", tb)
    }
}

impl FileSize {

    fn to_bytes(&self) -> u64 {
        match self {
            FileSize::Bytes(b) => *b,
            FileSize::Kilobytes(kb) => kb * 1_000,
            FileSize::Megabytes(mb) => mb * 1_000_000,
            FileSize::Gigabytes(gb) => gb * 1_000_000_000,
            FileSize::Terabytes(tb) => tb * 1_000_000_000_000,
        }
    }

    fn from_string(input: &str) -> Result<FileSize, String> {
        let parts: Vec<&str> = input.split_whitespace().collect();
        
        if parts.len() != 2 {
            return Err("Invalid format. Use: <number> <unit>".to_string());
        }

        let num = parts[0].parse::<u64>().map_err(|_| format!("Invalid number: {}", parts[0]))?;

        match parts[1].to_lowercase().as_str() {
            "b" | "bytes" => Ok(FileSize::Bytes(num)),
            "kb" | "kilobyes" => Ok(FileSize::Kilobytes(num)),
            "mb" | "megabytes" => Ok(FileSize::Megabytes(num)),
            "gb" | "gigabytes" => Ok(FileSize::Gigabytes(num)),
            "tb" | "terabytes" => Ok(FileSize::Terabytes(num)),
            _ => Err(format!("Invalid unit: {}", parts[1]))
        }
    }
}

fn main() {
    use std::env;

    let args: Vec<String> = env::args().collect();
    let input = &args[1];

    match FileSize::from_string(input) {
        Ok(filesize) => {
            let bytes = filesize.to_bytes(); // Total bytes: 24000000
            let kb = bytes / 1000;           // 24000
            let mb = bytes / 1_000_000;      // 24
            let gb = bytes/ 1_000_000_000;
            let tb = bytes / 1_000_000_000_000;
            println!(
                "Sizes {{ bytes: \"{} bytes\", kilobytes: \"{} kilobytes\", megabytes: \"{} megabytes\", gigabytes: \"{} gigabyes\", terabytes: \"{} terabytes\"}}",
                bytes, kb, mb, gb, tb
            );
        }
        Err(e) => println!("error:  {}", e)
    }



    
    // let result = format_size(29038420984);
    // println!("{}", result)
}
