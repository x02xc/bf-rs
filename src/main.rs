mod bf_main;
use bf_main::main_bf::BrainFrick;
fn main() {
    let mut args = std::env::args();
    // Find **FIRST** match of file, we dont care if theres another one
    let file = args.find(|f| matches!(f.to_lowercase().as_str(), "--file"));
    if let Some(x) = args.next() {
        let mut bf = BrainFrick::new();
        let reader = std::fs::read_to_string(x);
        match reader {
            Ok(cnt) => {
                let c = BrainFrick::compile(&cnt).unwrap();
                bf.run(&c);
            }
            Err(z) => {
                println!("Failed to execute! {z}")
            }
        }
    } else {
        println!("Ensure you have given a --file path/to/file!!!!");
    }
}
